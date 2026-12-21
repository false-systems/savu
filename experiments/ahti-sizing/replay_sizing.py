"""Reconstruct variable-size requests, live balances, jobs and achieved file charge."""
import json
from pathlib import Path
from statistics import median
import sys
from unittest.mock import patch

from sizing import (AMOUNTS, ARMS, BACKGROUNDS, CEILING, FRESH, HERE, LOAD, MIB,
                    RUNWAY, SECOND, SIZES, SQL, WORKER, plan)
import replay_backfill as previous
from replay_writer import check, distribution, load, permits, split_events
from sustained import CLIENTS, DRAIN
from stable_plan import PLAN, STABLE, shift

base = previous.base
latency = previous.latency


def schedule(row):
    """Independently predict the next decision from the unprojected call history."""
    windows = previous.windows(row)
    start, jobs, events = row["start"], row["jobs"], row["events"]
    arm = row["sizing"]
    arrivals = [[start]*CLIENTS, [start]]
    heads = [0, 0]
    preferred = SQL
    live, attempts = {}, {}
    for index, (at, end, amount, reply) in enumerate(events):
        op, side = reply[:2]
        if side > WORKER:
            continue  # split_events checks the full guard balance
        i = heads[side]
        check(i < len(arrivals[side]), "queue exhausted")
        if op == "released":
            check(side in live and i < len(jobs[side]), "unowned job")
            grant, size = live.pop(side)
            job = jobs[side][i]
            check(job[0] == arrivals[side][i] and job[-1] == end, "FIFO release")
            with patch.object(load, "CHUNK", size):
                load.job_clock(side, job, grant, at)
            heads[side] += 1
            if end < start+LOAD:
                arrivals[side].append(end)
            continue
        check(side not in live and at < start+LOAD+DRAIN, "late or duplicate request")
        opposing = 1-side
        defer = not live and heads[opposing] < len(arrivals[opposing]) and side != preferred
        expected = AMOUNTS[SQL] if side == SQL else (64 if arm == "small_all" else 128)*MIB
        if index and side == WORKER and defer:
            a, b, _, prior = events[index-1]
            if prior[:3] == ["wait", SQL, 0] and 0 <= at-b <= FRESH:
                for pulse, (opened, deadline) in windows.items():
                    if pulse in attempts or a < opened or a < deadline-2*SECOND or at > deadline-RUNWAY:
                        continue
                    allowed = {"large": (128,), "small_extra": (64,),
                               "adaptive": (128, 64), "small_all": (64,)}[arm]
                    fits = [n*MIB for n in allowed if n*MIB <= prior[3]]
                    if fits:
                        expected = max(fits)
                        attempts[pulse] = index
                        defer = False
        check(amount == expected and (op == "yield") == defer, "wrong mapping size or turn")
        if op == "admit":
            live[side] = (end, amount)
            preferred = opposing
    check(row["attempts"] == list(attempts.values()), "exception log")
    check(not live and heads == list(map(len, jobs)), "uncovered job")
    pending = [a[n:] for a, n in zip(arrivals, heads)]
    check(not any(pending) or row["drained"] >= start+LOAD+DRAIN, "premature stop")
    return pending, attempts


def cache_state(row, target, fixed=False):
    c = row["cache"]
    before, after = c["before"], c["after"]
    amount, start, end, loaded = c["added"]
    drop, remove, empty, final = c["removed"]
    expected = target if fixed else max(0, target-round((before[3]-before[4])/MIB))
    check(c["target"] == target and amount == expected and 0 <= amount <= 256
          and drop == -1 and before[4] == after[4] == 0, "cache plan")
    check(before[0] <= start <= end <= row["idle"][0] and
          row["after"]["at"] <= remove <= empty <= after[0], "cache clock")
    # Clean pages may be reclaimed even before mincore returns. Keep these
    # trials in the assigned group and expose both residency measurements.
    check(all(0 <= v <= amount*MIB and v % 4096 == 0 for v in (loaded, final)), "cache residency")
    if fixed:
        check(loaded == final == amount*MIB == c["full"][4] == row["idle"][4]
              and end <= c["full"][0] <= row["idle"][0], "fixed background")
    return dict(start=before[0], end=after[0], target=target, added_mib=amount,
                resident_start_mib=loaded/MIB, resident_end_mib=final/MIB,
                baseline_mib=before[3]/MIB, after_mib=after[3]/MIB)


def trial(row, policy, condition, cooperative=True, fixed=False):
    sizes, target, arm = condition
    check(row["arm"] == "timed" and row["sizing"] == arm, "policy order")
    state = cache_state(row, target, fixed)
    if fixed:
        from copy import deepcopy
        row = dict(row, **{k: deepcopy(row[k]) for k in ("idle", "trace", "moves")})
        shift(row, -target*MIB)
    grants, _, shared = permits(split_events(row)[0])
    pending, attempts = schedule(row)
    # Retain the original charge, clock, file, balance and storage checks.
    # The variable-size FIFO audit above replaces only the fixed-size queue model.
    with patch.object(load, "replay", lambda _: (pending, {})):
        t = base.trial(row, policy, (sizes, 1), cooperative)
    start = row["start"]
    jobs = row["jobs"][WORKER]

    def occupied(intervals):
        return 100*sum(max(0, min(b, start+LOAD)-a) for a, b in intervals)/LOAD

    def work(a, b):
        return sum(result[0][0] for _, _, result, end in jobs if a <= end < b)

    for i, p in enumerate(t["pulses"]):
        fill, drop = row["moves"][2*i:2*i+2]
        check((fill["opened"] is not None) == (p["complete"] and not p["missing_confirmation"]),
              "incomplete publication")
        stop = drop[2]
        p["extra"] = None
        if i in attempts:
            idx = attempts[i]
            p["extra"] = dict(mib=row["events"][idx][2]//MIB, **previous.outcome(row, idx, stop))
        p["work_mib"] = work(fill["at"], stop)
        p["late_mib"] = work(stop-2*SECOND, stop)
        p["quiet"] = not (p["sql"]["late_completions"] or p["worker"]["late_completions"])
        background = [(s[3]-s[4])/MIB for s in row["trace"] if fill["at"] <= s[0] < stop]
        p["cache_mib"] = median(background)
        p["cache_range"] = [min(background), max(background)]
        p["cache_error_mib"] = None if fixed else p["cache_mib"]-target
        # The inherited turns diagnostic assumes a fixed 128 MiB request.
        del p["turns"], p["changes"]
    sql = row["jobs"][SQL]
    return dict(arm=arm, cache=state, work_mib=work(start, start+LOAD),
                shared_pct=occupied(shared), sql_pct=occupied(grants[SQL]),
                worker_pct=occupied(grants[WORKER]),
                response_ms=[(end-a)/1000 for a, _, _, end in sql], **t)


def windows(ps):
    calls = [p["extra"] for p in ps if p["extra"]]
    grants = [c for c in calls if c["admitted"]]
    done = [c for c in grants if c["finish_before_truncate_ms"] > 0]
    return dict(n=len(ps), quiet=sum(p["quiet"] for p in ps),
                work_mib=sum(p["work_mib"] for p in ps),
                late_mib=sum(p["late_mib"] for p in ps),
                jobs=sum(p["worker"]["completions"] for p in ps),
                sql=sum(p["sql"]["completions"] for p in ps),
                sql_grant_ms=latency(p["sql"]["next_grant_ms"] for p in ps),
                synced_mib=sum(p["deadline_mib"] for p in ps),
                full=sum(p["by_deadline"] for p in ps),
                controlled=sum(p["controlled"] for p in ps),
                confirmed=sum(p["complete"] and not p["missing_confirmation"] for p in ps),
                cache_mib=distribution(p["cache_mib"] for p in ps),
                within_8=(sum(abs(p["cache_error_mib"]) <= 8 for p in ps)
                          if ps[0]["cache_error_mib"] is not None else None),
                attempts=len(calls), admitted=len(grants), over=len(grants)-len(done),
                small=sum(c["mib"] == 64 for c in grants),
                bonus_mib=sum(c["mib"] for c in done),
                mapping_ms=latency(c["duration_ms"] for c in grants),
                peak_mib=max(p["peak_mib"] for p in ps),
                above_working=sum(p["peak_mib"] > CEILING/MIB-1 for p in ps),
                extra_peak_mib=max(max(p["bracket_peak_mib"], p["confirmation_peak_mib"]) for p in ps),
                crossed=sum(p["crossed"] for p in ps))


def summary(rows, levels=BACKGROUNDS):
    ps = [p for t in rows for p in t["pulses"]]
    return dict(**{k: sum(t[k] for t in rows) for k in
                   ("work_mib", "chunks", "sql", "all_chunks", "correct", "left", "errors", "crossed")},
                response_ms=latency(v for t in rows for v in t["response_ms"]),
                occupancy={k: sum(t[k] for t in rows)/len(rows)
                           for k in ("shared_pct", "sql_pct", "worker_pct")},
                peak_mib=max(t["peak_mib"] for t in rows),
                refills=windows(ps),
                by_size={s: windows([p for p in ps if p["size_mib"] == s]) for s in SIZES},
                by_target={b: windows([p for t in rows if t["cache"]["target"] == b
                                      for p in t["pulses"]]) for b in levels})


def metrics(row):
    p = windows(row["pulses"])
    return dict(work_mib=row["work_mib"], sql=row["sql"], jobs=row["chunks"],
                refill_mib=p["work_mib"], late_mib=p["late_mib"], bonus_mib=p["bonus_mib"],
                quiet=p["quiet"], synced_mib=p["synced_mib"], full=p["full"],
                sql_p95_ms=load.percentile(row["response_ms"], 95), peak_mib=row["peak_mib"])


def compare(blocks, arm, reference):
    from itertools import product
    from math import fsum

    # Six strata (store x cache level), two matched blocks per stratum.
    # Enumerate both ordered draws with replacement in every stratum.
    strata = {}
    for store, target, block in blocks:
        a, b = metrics(block[arm]), metrics(block[reference])
        strata.setdefault((store, target), []).append({k: a[k]-b[k] for k in a})
    check(len(strata) == 6 and all(len(v) == 2 for v in strata.values()), "unbalanced pairs")
    estimates = {}
    for key in next(iter(strata.values()))[0]:
        pairs = [(u[key], v[key]) for u, v in strata.values()]
        choices = [(2*x, x+y, y+x, 2*y) for x, y in pairs]
        means = sorted(fsum(draw)/12 for draw in product(*choices))
        deltas = [v for pair in pairs for v in pair]
        estimates[key] = dict(mean=fsum(deltas)/12, lower=means[102],
                              upper=means[3993],
                              more=sum(v > 0 for v in deltas), equal=deltas.count(0),
                              less=sum(v < 0 for v in deltas))
    return estimates


def matched(blocks):
    """Keep or remove the entire four-policy comparison at each file size."""
    included = {a: [] for a in ARMS}
    complete = {a: [] for a in ARMS}
    for _, _, block in blocks:
        clean = True
        for i in range(4):
            ps = {a: t["pulses"][i] for a, t in block.items()}
            check(len({p["size_mib"] for p in ps.values()}) == 1, "size mismatch")
            if all(abs(p["cache_error_mib"]) <= 8 for p in ps.values()):
                for a, p in ps.items():
                    included[a].append(p)
            else:
                clean = False
        if clean:
            for a, t in block.items():
                complete[a].append(t)
    return dict(refills={a: windows(ps) if ps else None for a, ps in included.items()},
                blocks=len(complete["large"]),
                work_mib={a: sum(t["work_mib"] for t in ts) for a, ts in complete.items()})


def stable(folder, build):
    from functools import partial
    prior = base.previous.prior
    with patch.object(prior, "ORDER", PLAN), patch.object(prior, "trial", partial(trial, fixed=True)), \
            patch.object(prior, "SIZES", SIZES), patch.object(prior, "HERE", STABLE):
        study = prior.study(folder, True)
    check(all(build[k] == v for k, v in study["build"].items() if k not in ("start_utc", "worker")),
          "fixed store layout")
    rows = study["trials"]
    check(all(a["cache"]["end"] <= b["cache"]["start"] for a, b in zip(rows, rows[1:])),
          "overlapping backgrounds")
    return dict(build=study["build"], trials=rows, totals=study["totals"], ranges=study["ranges"],
                arms={a: summary([t for t in rows if t["arm"] == a], (64, 128, 192)) for a in ARMS})


def report(folder):
    prior = base.previous.prior
    stores, blocks, rows = [], [], []
    for store in (1, 2):
        with patch.object(prior, "ORDER", plan(store)), patch.object(prior, "trial", trial), \
                patch.object(prior, "SIZES", SIZES), patch.object(prior, "HERE", HERE):
            study = prior.study(folder / f"store{store}", True)
        if stores:
            check(all(stores[0]["build"][k] == v for k, v in study["build"].items()
                      if k != "start_utc"), "build mismatch")
            check(stores[0]["build"]["start_utc"] < study["build"]["start_utc"], "store order")
        ts = study["trials"]
        for a, b in zip(ts, ts[1:]):
            check(a["cache"]["end"] <= b["cache"]["start"], "overlapping backgrounds")
        for i in range(0, len(ts), 4):
            block = {t["arm"]: t for t in ts[i:i+4]}
            check(set(block) == set(ARMS), "incomplete block")
            blocks.append((store, ts[i]["cache"]["target"], block))
        rows.extend(ts)
        stores.append(dict(build=study["build"], trials=ts, totals=study["totals"],
                           ranges=study["ranges"], arms={a: metrics_by_store(ts, a) for a in ARMS}))
    return dict(ceiling_mib=CEILING/MIB, stores=stores, matched=matched(blocks),
                fixed=stable(folder / "store3", stores[0]["build"]),
                arms={a: summary([t for t in rows if t["arm"] == a]) for a in ARMS},
                cache={target: windows([p for t in rows if t["cache"]["target"] == target
                                        for p in t["pulses"]]) for target in BACKGROUNDS},
                paired={a+"_vs_"+b: compare(blocks, a, b)
                        for a, b in (("small_extra", "large"), ("adaptive", "large"),
                                     ("adaptive", "small_extra"), ("small_all", "large"))})


def metrics_by_store(rows, arm):
    trials = [t for t in rows if t["arm"] == arm]
    return dict(work_mib=sum(t["work_mib"] for t in trials),
                sql=sum(t["sql"] for t in trials), refills=windows([p for t in trials for p in t["pulses"]]))


if __name__ == "__main__":
    print(json.dumps(report(Path(sys.argv[1])), indent=2, sort_keys=True))
