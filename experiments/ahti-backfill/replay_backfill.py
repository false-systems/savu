"""Audit the scheduling decisions before measuring their outcomes."""
import gzip
import json
from pathlib import Path
import sys
from unittest.mock import patch

from backfill import (AMOUNTS, ARMS, CEILING, FRESH, HERE, LOAD, MIB, RUNWAY,
                      SECOND, SIZES, SQL, WORKER, plan)
import replay_allowance as base
from replay_writer import check, distribution, load, samples, summarize
from sustained import CLIENTS

original_replay = load.replay


def windows(row):
    ready = {}
    for i, fill in enumerate(row["moves"][::2]):
        opened = fill["opened"]
        if opened is not None:
            check(fill["done"] <= opened <= row["moves"][2*i+1][2], "publication clock")
            ready[i] = (opened, fill["deadline"])
    return ready


def opportunities(row):
    """Independently reconstruct every yield, including the end of the drain."""
    ready = windows(row)
    events = row["events"]
    count = [CLIENTS, 1]
    live = set()
    preferred = SQL
    candidates = {}
    attempts = {}
    for index, (at, end, amount, reply) in enumerate(events):
        kind, side = reply[:2]
        if side not in (SQL, WORKER):
            continue
        if kind == "released":
            check(side in live, "unowned queue release")
            live.remove(side)
            if end < row["start"]+LOAD:
                count[side] += 1
            continue
        check(count[side] and side not in live and amount == AMOUNTS[side]
              and at < row["start"]+LOAD+load.DRAIN, "invalid queue request")
        defer = not live and all(count) and side != preferred
        if defer and side == WORKER and index:
            begin, stop, _, last = events[index-1]
            if (last[:3] == ["wait", SQL, 0] and last[3] >= AMOUNTS[WORKER]
                    and 0 <= at-stop <= FRESH):
                for i, (opened, deadline) in ready.items():
                    if not opened <= begin <= at < deadline or i in attempts:
                        continue
                    candidates.setdefault(i, index)
                    timed = begin >= deadline-2*SECOND and at <= deadline-RUNWAY
                    if row["arm"] == "once" or (row["arm"] == "timed" and timed):
                        attempts[i] = index
                        defer = False
        check((kind == "yield") == defer, "wrong turn or missed exception")
        if kind == "admit":
            preferred = 1-side
            live.add(side)
            count[side] -= 1
    check(row["attempts"] == list(attempts.values()), "exception log")
    return candidates, attempts


def fifo(row):
    # Turn legality has been checked on the full interleaved event stream.
    # Preserve all actual guard calls for the existing FIFO and job checks.
    actual = [e for e in row["events"] if e[3][0] != "yield"]
    return original_replay(dict(row, policy="retry", events=actual))


def outcome(row, index, release):
    events = row["events"]
    at, end, _, reply = events[index]
    _, previous_end, _, refusal = events[index-1]
    admitted = reply[0] == "admit"
    grants = [(r[1], b) for _, b, _, r in events[index+1:] if r[0] == "admit" and r[1] < 2]
    next_sql = next((b for side, b in grants if side == SQL), None)
    peak = free = None
    if admitted:
        send, free = next((a, b) for a, b, _, r in events[index+1:] if r[:2] == ["released", WORKER])
        check(not grants or grants[0][0] == SQL, "unbounded exception")
        values = [v for a, b, v, _ in samples(row) if end <= a and b < send]
        check(values, "no samples during exception")
        peak = max(values)/MIB
    return dict(attempt=index, available_mib=refusal[3]/MIB, age_ms=(at-previous_end)/1000,
                admitted=admitted, remaining_ms=(release-at)/1000,
                live_peak_mib=peak,
                duration_ms=(free-end)/1000 if admitted else None,
                finish_before_truncate_ms=(release-free)/1000 if admitted else None,
                sql_delay_ms=(next_sql-previous_end)/1000 if next_sql is not None else None,
                sql_during_mapping=admitted and next_sql is not None and next_sql < free)


def room(events, opened, deadline, target):
    # Among actual SQL refusals with zero pending, can the smaller job fit?
    # Only strictly positive availability identifies the observed charge.
    if opened is None:
        return None
    waits = [(end, reply[3]) for at, end, _, reply in events
             if opened <= at and end < deadline and reply[:3] == ["wait", SQL, 0]]
    best = max((v for _, v in waits), default=None)
    fits = [end for end, v in waits if v >= AMOUNTS[WORKER]]
    return dict(waits=len(waits), fits=len(fits),
                best_mib=best/MIB if best is not None else None,
                min_other_mib=(CEILING-MIB-best-target)/MIB if best else None,
                first_fit_remaining_ms=(deadline-fits[0])/1000 if fits else None)


def control(row, fill):
    """Replay possible request times without changing a strict trace."""
    deadline = fill["deadline"]
    start = max(fill["opened"], deadline-2*SECOND)
    events = [(a, b, r) for a, b, _, r in row["events"] if start <= a and b < deadline]
    waits = [(a, b, r[3]) for a, b, r in events if r[:3] == ["wait", SQL, 0]]
    left = [(deadline-c)/1000 for (_, b, r), (c, _, nxt) in zip(events, events[1:])
            if r[:3] == ["wait", SQL, 0] and r[3] >= AMOUNTS[WORKER]
            and nxt == ["yield", WORKER] and c-b <= FRESH]
    result = dict(first_ms=max(left, default=None), drift=None)
    if len(waits) < 2:
        return result
    _, first, available = waits[0]
    last, _, final = waits[-1]
    if any(first <= a <= last and r[0] == "admit" for a, _, r in events):
        return result
    samples = [s for s in row["trace"] if first <= s[0] < last]
    if len(samples) >= 2 and all(s[4] == fill["target"] for s in samples):
        a, b = samples[0], samples[-1]
        result["drift"] = dict(span_ms=(b[0]-a[0])/1000, initial_mib=available/MIB,
                               final_mib=final/MIB, current_mib=(b[1]-a[1])/MIB,
                               anon_mib=(b[2]-a[2])/MIB, file_mib=(b[3]-a[3])/MIB)
        mark = deadline-SECOND
        nearby = [s for s in samples if mark-25_000 <= s[0] <= mark]
        if nearby:
            at, current, anon, files, shmem = nearby[-1]
            result["one_second"] = dict(age_ms=(mark-at)/1000, other_mib=(current-shmem)/MIB,
                                        anon_mib=anon/MIB, other_file_mib=(files-shmem)/MIB,
                                        residual_mib=(current-anon-files)/MIB)
    return result


def controls(pulses):
    published = [p["control"] for p in pulses if p["control"] is not None]
    left = [p["first_ms"] for p in published if p["first_ms"] is not None]
    spans = [p["drift"] for p in published if p["drift"]]
    points = [p["one_second"] for p in published if "one_second" in p]
    return dict(n=len(pulses), published=len(published), first_ms=distribution(left),
                eligible={ms: sum(v >= ms for v in left) for ms in range(0, 1501, 250)},
                one_second={k: distribution(p[k] for p in points) for k in
                            ("age_ms", "other_mib", "anon_mib", "other_file_mib", "residual_mib")},
                drift={k: distribution(s[k] for s in spans)
                       for k in ("span_ms", "initial_mib", "final_mib", "current_mib",
                                 "anon_mib", "file_mib")})


def trial(row, policy, condition, cooperative=True):
    sizes, arm = condition
    check(row["arm"] == arm and arm in ARMS, "arm order")
    candidates, attempts = opportunities(row)
    with patch.object(load, "replay", fifo):
        t = base.trial(row, policy, (sizes, 1), cooperative)
    for i, p in enumerate(t["pulses"]):
        fill, drop = row["moves"][2*i:2*i+2]
        release = drop[2]
        check((fill["opened"] is not None) ==
              (p["complete"] and not p["missing_confirmation"]), "incomplete publication")
        p["opportunity"] = i in candidates
        p["writer_ms"] = (min(fill["done"], fill["deadline"])-fill["at"])/1000
        p["room"] = room(row["events"], fill["opened"], fill["deadline"], fill["target"])
        if arm == "strict":
            p["control"] = control(row, fill) if fill["opened"] is not None else None
        p["exception"] = outcome(row, attempts[i], release) if i in attempts else None
        p["quiet"] = not (p["sql"]["late_completions"] or p["worker"]["late_completions"])
        stop = row["moves"][2*i+2]["at"] if i < 3 else row["start"]+LOAD
        p["sql_finish_ms"] = next(((job[-1]-release)/1000 for job in row["jobs"][SQL]
                                   if release <= job[-1] < stop), None)
        p["sql_grant_ms"] = p["sql"]["next_grant_ms"]
        p["sql_done"] = p["sql"]["completions"]
        p["worker_done"] = p["worker"]["completions"]
        p["late_worker"] = p["worker"]["late_completions"]
        del p["changes"]
    sql = row["jobs"][SQL]
    t["response_ms"] = [(done-a)/1000 for a, _, _, done in sql]
    return dict(arm=arm, **t)


def latency(values):
    seq = [v for v in values if v is not None]
    return dict(**distribution(seq), p95=load.percentile(seq, 95))


def refills(pulses):
    calls = [p["exception"] for p in pulses if p["exception"]]
    grants = [c for c in calls if c["admitted"]]
    ready = [p["room"] for p in pulses if p["room"]]
    return dict(**summarize(pulses),
                ready=len(ready), observed=sum(r["waits"] > 0 for r in ready),
                fits=sum(r["fits"] > 0 for r in ready),
                min_other_mib=distribution(r["min_other_mib"] for r in ready),
                first_fit_remaining_ms=distribution(r["first_fit_remaining_ms"] for r in ready),
                deadline_mib=sum(p["deadline_mib"] for p in pulses),
                opportunities=sum(p["opportunity"] for p in pulses),
                attempts=len(calls), admitted=len(grants),
                above_working=sum(p["peak_mib"] > CEILING/MIB-1 for p in pulses),
                live_peak_mib=distribution(c["live_peak_mib"] for c in grants),
                live_above_working=sum(c["live_peak_mib"] > CEILING/MIB-1 for c in grants),
                completed_before_truncate=sum(c["finish_before_truncate_ms"] > 0 for c in grants),
                held_over=sum(c["finish_before_truncate_ms"] <= 0 for c in grants),
                mapping_ms=latency(c["duration_ms"] for c in grants),
                remaining_ms=latency(c["finish_before_truncate_ms"] for c in grants),
                age_ms=latency(c["age_ms"] for c in calls),
                blocked_sql_ms=latency(c["sql_delay_ms"] for c in grants),
                sql_during_mapping=sum(c["sql_during_mapping"] for c in grants),
                late_worker=sum(p["late_worker"] for p in pulses),
                late_sql=sum(p["sql"]["late_completions"] for p in pulses),
                sql_grant_ms=latency(p["sql_grant_ms"] for p in pulses),
                sql_finish_ms=latency(p["sql_finish_ms"] for p in pulses),
                extra_peak_mib=max(max(p["bracket_peak_mib"], p["confirmation_peak_mib"]) for p in pulses))


def summary(trials):
    pulses = [p for t in trials for p in t["pulses"]]
    return dict(overall=refills(pulses),
                by_size={s: refills([p for p in pulses if p["size_mib"] == s]) for s in SIZES},
                totals={k: sum(t[k] for t in trials) for k in
                        ("correct", "all_chunks", "sql", "chunks", "errors", "left", "crossed")},
                response_ms=latency(v for t in trials for v in t["response_ms"]),
                ranges={k: distribution(t[k] for t in trials) for k in
                        ("sql_gap_s", "worker_gap_s", "drain_s", "peak_mib", "competing_pct",
                         "max_gap_ms", "max_probe_gap_ms")})


def store_stats(rows):
    ps = [p for t in rows for p in t["pulses"]]
    return dict(quiet=sum(p["quiet"] for p in ps),
                attempts=sum(p["exception"] is not None for p in ps),
                held_over=sum(c["finish_before_truncate_ms"] <= 0 for p in ps
                              if (c := p["exception"]) and c["admitted"]),
                sql=sum(p["sql_done"] for p in ps), worker=sum(p["worker_done"] for p in ps),
                by_size={s: dict(quiet=sum(p["quiet"] for p in ps if p["size_mib"] == s),
                                 attempts=sum(p["exception"] is not None for p in ps if p["size_mib"] == s))
                         for s in SIZES})


def differences(a, b):
    check([p["size_mib"] for p in a["pulses"]] == [p["size_mib"] for p in b["pulses"]],
          "unmatched block")
    def delta(fn):
        return fn(a)-fn(b)
    def total(t, key):
        return sum(p[key] for p in t["pulses"])
    def at_576(t):
        return next(p for p in t["pulses"] if p["size_mib"] == 576)
    def mean_grant(t):
        values = [p["sql_grant_ms"] for p in t["pulses"]]
        return sum(values)/4 if None not in values else None
    return dict(**{k: delta(lambda t: total(t, k)) for k in
                   ("quiet", "worker_done", "sql_done", "late_worker", "deadline_mib", "by_deadline")},
                **{k: a[k]-b[k] for k in ("sql", "chunks", "sql_gap_s", "worker_gap_s", "peak_mib")},
                quiet_576=delta(lambda t: at_576(t)["quiet"]),
                worker_576=delta(lambda t: at_576(t)["worker_done"]),
                sql_grant_ms=delta(mean_grant) if None not in (mean_grant(a), mean_grant(b)) else None,
                response_p95_ms=delta(lambda t: load.percentile(t["response_ms"], 95)),
                first_writer_ms=delta(lambda t: t["pulses"][0]["writer_ms"]),
                first_deadline_mib=delta(lambda t: t["pulses"][0]["deadline_mib"]))


def paired(blocks, arm, reference):
    from random import Random
    rng = Random(576640)
    # Resample matched blocks within each store, retaining the four sizes together.
    draws = [[offset+rng.randrange(6) for offset in (0, 6) for _ in range(6)]
             for _ in range(10000)]
    pairs = [differences(block[arm], block[reference]) for block in blocks]
    estimates = {}
    for key in pairs[0]:
        seq = [pair[key] for pair in pairs]
        if None in seq:
            estimates[key] = dict(missing=seq.count(None))
            continue
        means = sorted(sum(seq[i] for i in draw)/12 for draw in draws)
        estimates[key] = dict(mean=sum(seq)/12, lower=means[249], upper=means[9749],
                              lower_blocks=sum(v < 0 for v in seq), equal_blocks=seq.count(0),
                              higher_blocks=sum(v > 0 for v in seq),
                              stores=[sum(seq[:6])/6, sum(seq[6:])/6])
    return dict(blocks=pairs, estimates=estimates)


def earlier(build):
    """Reconstruct the motivating observations with the same timing filter."""
    folder = HERE.parents[1] / "docs/evidence/ahti-allowance"
    prior = base.previous.prior
    with patch.object(prior, "ORDER", base.PLAN), patch.object(prior, "trial", base.trial):
        study = prior.study(folder, True)
    check(all(build[k] == v for k, v in study["build"].items() if k != "start_utc"),
          "historical build mismatch")
    pulses = []
    with gzip.open(folder / "trials.jsonl.gz", "rt") as f:
        next(f)
        for i, t in enumerate(study["trials"], 1):
            row = json.loads(next(f))
            if t["policy"] != "alternate":
                continue
            for p, fill in zip(t["pulses"], row["moves"][::2], strict=True):
                if p["size_mib"] == 576:
                    check(p["complete"] and not p["missing_confirmation"], "historical file")
                    pulses.append(dict(trial=i, extra_mib=t["extra_mib"],
                                       control=control(row, dict(fill, opened=fill["done"]))))
    return dict(pulses=pulses, overall=controls(pulses),
                same_margin=controls([p for p in pulses if p["extra_mib"] == 1]))


def report(folder):
    prior = base.previous.prior
    stores, blocks = [], []
    for store in (1, 2):
        with patch.object(prior, "ORDER", plan(store)), patch.object(prior, "trial", trial), \
                patch.object(prior, "SIZES", SIZES):
            study = prior.study(folder / f"store{store}", True)
        if stores:
            check(all(stores[0]["build"][k] == v for k, v in study["build"].items()
                      if k != "start_utc"), "build mismatch")
            check(stores[0]["build"]["start_utc"] < study["build"]["start_utc"], "store order")
        rows = study["trials"]
        for i in range(0, len(rows), 3):
            block = {t["arm"]: t for t in rows[i:i+3]}
            check(set(block) == set(ARMS), "incomplete block")
            blocks.append(block)
        stores.append(dict(build=study["build"], trials=rows, totals=study["totals"],
                           control_576=controls([p for t in rows if t["arm"] == "strict"
                                                 for p in t["pulses"] if p["size_mib"] == 576]),
                           arms={a: store_stats([t for t in rows if t["arm"] == a]) for a in ARMS}))
    strict = [p for block in blocks for p in block["strict"]["pulses"]]
    return dict(ceiling_mib=CEILING/MIB, stores=stores, earlier=earlier(stores[0]["build"]),
                controls={s: controls([p for p in strict if p["size_mib"] == s]) for s in SIZES},
                arms={a: summary([b[a] for b in blocks]) for a in ARMS},
                paired={a+"_vs_"+b: paired(blocks, a, b) for a, b in
                        (("once", "strict"), ("timed", "strict"), ("timed", "once"))})


if __name__ == "__main__":
    print(json.dumps(report(Path(sys.argv[1])), indent=2, sort_keys=True))
