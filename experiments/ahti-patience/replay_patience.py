"""Audit each decision from raw events and compare complete matched trial blocks."""
import gzip
import json
from math import fsum
from pathlib import Path
import sys
from unittest.mock import patch

from patience import (CEILING, FALLBACK, FRESH, HERE, LEVELS, MIB, RUNWAY, SECOND,
                      SIZES, SQL, WAITS, WORKER, candidates, plan)
import replay_sizing as sizing
from replay_writer import check, distribution, load
from sustained import AMOUNTS, DRAIN, Queues

OLD = HERE.parents[1] / "docs/evidence/ahti-sizing"


def choice(first, at, deadline, room, wait):
    """Eligible observations only. Never infer that a later grant would succeed."""
    if room >= 128*MIB:
        return 128
    if at-first >= wait*1000 or deadline-at <= FALLBACK:
        return 64
    return 0


def historical():
    stalls = []
    for store in (1, 2, 3):
        with gzip.open(OLD / f"store{store}/trials.jsonl.gz", "rt") as f:
            next(f)
            for i, line in enumerate(f, 1):
                row = json.loads(line)
                if row.get("sizing") != "large":
                    continue
                for j, fill in enumerate(row["moves"][::2], 1):
                    seq = candidates(row, fill)
                    if not seq:
                        continue
                    first = seq[0][0]
                    large = next((t for t, v in seq if v >= 128*MIB), None)
                    stalls.append(dict(store=store, trial=i, refill=j,
                        first_mib=seq[0][1]/MIB,
                        upgrade_ms=(large-first)/1000 if large is not None else None,
                        choices={w: next((s for t, v in seq
                            if (s := choice(first, t, fill["deadline"], v, w))), 0)
                            for w in (*WAITS, 1250)}))
    return dict(stalls=stalls, initially_small=sum(p["first_mib"] < 128 for p in stalls),
                upgrade_ms=distribution(p["upgrade_ms"] for p in stalls if p["first_mib"] < 128),
                large={w: sum(p["choices"][w] == 128 for p in stalls) for w in (*WAITS, 1250)})


def audit(row, signals):
    """Rebuild the queues and predict the sole permitted change to alternation."""
    intervals = sizing.previous.windows(row)
    events = row["events"]
    q = Queues("alternate", row["start"])
    q.end = row["start"]+sizing.LOAD
    live, attempts = {}, {}
    next_job = [0, 0]
    epoch = 0
    for i, (at, end, amount, reply) in enumerate(events):
        op, side = reply[:2]
        if side > WORKER:
            continue  # sizing's split_events checks every raw balance
        ordinal = next_job[side]
        if op == "released":
            check(side in live and ordinal < len(row["jobs"][side]), "unowned job")
            arrival, grant, size = live.pop(side)
            job = row["jobs"][side][ordinal]
            check(job[0] == arrival and job[-1] == end, "FIFO release")
            with patch.object(load, "CHUNK", size):
                load.job_clock(side, job, grant, at)
            q.finish(side, end)
            next_job[side] += 1
            continue
        check(q.waiting[side] and side not in live and at < q.end+DRAIN, "invalid queue request")
        expected, defer = AMOUNTS[side], q.defer(side)
        if i and side == WORKER and defer:
            a, b, _, prior = events[i-1]
            if (prior[:3] == ["wait", SQL, 0] and prior[3] >= 64*MIB
                    and 0 <= at-b <= FRESH):
                for j, (opened, deadline) in intervals.items():
                    if j in attempts or a < max(opened, deadline-2*SECOND) or at > deadline-RUNWAY:
                        continue
                    signals.setdefault(j, (epoch, at, prior[3]))
                    generation, first, _ = signals[j]
                    if generation != epoch:
                        continue
                    request = choice(first, at, deadline, prior[3], row["wait_ms"])
                    if request:
                        expected, defer = request*MIB, False
                        attempts[j] = i
        check(expected == amount and defer == (op == "yield"), "wrong wait, turn or size")
        if op == "admit":
            live[side] = (q.grant(side), end, amount)
            epoch += 1
    check(row["attempts"] == list(attempts.values()), "attempt indices")
    check(not live and next_job == list(map(len, row["jobs"])), "uncovered job")
    check(not any(q.waiting) or row["drained"] >= q.end+DRAIN, "premature stop")
    return q.waiting, attempts


def during_wait(row, first, at):
    """Keep probes only if their full clock interval lies inside the wait."""
    data = {}
    points = [s for s in row["trace"] if first <= s[0] < at]
    if len(points) >= 2:
        data.update(anon_change_mib=(points[-1][2]-points[0][2])/MIB,
                    file_change_mib=(points[-1][3]-points[0][3])/MIB)
    low = min(wall-b for a, wall, b in row["clocks"])
    high = max(wall-a for a, wall, b in row["clocks"])
    probes = [p for p in row["probes"] if first*1000+high <= p[0] and p[1] < at*1000+low]
    data["probes"] = len(probes)
    if len(probes) >= 2:
        data.update(held_change_mib=(probes[-1][3]-probes[0][3])/MIB,
                    max_reserved_mib=max(p[4] for p in probes)/MIB,
                    max_slots=max(p[5] for p in probes))
    return data


def trial(row, policy, condition, cooperative=True):
    sizes, target, wait = condition
    start, cache = row["calibration"], row["cache"]
    check(row["target_mib"] == target and row["wait_ms"] == wait, "trial order")
    amount = max(0, target-round(start[3]/MIB))
    check(start[0] <= cache["before"][0] and start[4] == 0 and cache["target"] == amount,
          "calibration mismatch")
    signals = {}
    with patch.object(sizing, "schedule", lambda r: audit(r, signals)):
        t = sizing.trial(row, policy, (sizes, amount, "adaptive"), cooperative, fixed=True)
    for j, p in enumerate(t["pulses"]):
        p["cache_error_mib"] = p["cache_mib"]-target
        p["signal"] = None
        if j not in signals:
            continue
        _, first, available = signals[j]
        extra = p["extra"]
        deadline = row["moves"][2*j]["deadline"]
        next_sql = next((b for a, b, _, r in row["events"] if a >= first and r[:2] == ["admit", SQL]), None)
        sig = dict(room_mib=available/MIB, remaining_ms=(deadline-first)/1000,
                   sql_grant_ms=(next_sql-first)/1000 if next_sql is not None else None)
        if extra:
            at = row["events"][extra["attempt"]][0]
            sig["delay_ms"] = (at-first)/1000
            sig["upgrade"] = available < 128*MIB and extra["mib"] == 128
            sig["gain_mib"] = extra["available_mib"]-available/MIB
            if first < at:
                sig.update(during_wait(row, first, at))
        p["signal"] = sig
    t["wait_ms"], t["target_mib"] = wait, target
    return t


def refills(ps):
    signals = [p["signal"] for p in ps if p["signal"]]
    upgrades = [s for s in signals if s.get("upgrade")]
    small = [p for p in ps if p["signal"] and p["signal"]["room_mib"] < 128]
    finished = [p["extra"] for p in small if p["extra"] and p["extra"]["admitted"]
                and p["extra"]["finish_before_truncate_ms"] > 0]
    return dict(**sizing.windows(ps),
                signals=len(signals),
                initially_small=len(small),
                finished_large=sum(c["mib"] == 128 for c in finished),
                finished_small=sum(c["mib"] == 64 for c in finished),
                unfinished=len(small)-len(finished),
                from_small_mib=sum(c["mib"] for c in finished),
                small_blocked_ms=sizing.latency(p["signal"]["sql_grant_ms"] for p in small),
                upgrades=len(upgrades),
                upgrade_delay_ms=distribution(s["delay_ms"] for s in upgrades),
                upgrade_anon_mib=distribution(s.get("anon_change_mib") for s in upgrades),
                upgrade_file_mib=distribution(s.get("file_change_mib") for s in upgrades),
                blocked_ms=sizing.latency(s["sql_grant_ms"] for s in signals),
                missed=sum(p["extra"] is None and p["signal"] is not None for p in ps))


def by_room(rows, full_wait=False):
    """Split only initially small signals, keeping unsuccessful waits in the denominator."""
    ps = [p for t in rows if t["wait_ms"] for p in t["pulses"] if p["signal"]
          and (not full_wait or p["signal"]["remaining_ms"] >= t["wait_ms"]+FALLBACK/1000)]
    buckets = {}
    for low, high in ((64, 96), (96, 128)):
        group = [p for p in ps if low <= p["signal"]["room_mib"] < high]
        done = [p for p in group if p["extra"] and p["extra"]["admitted"]
                and p["extra"]["finish_before_truncate_ms"] > 0]
        buckets[low] = dict(n=len(group), finished_large=sum(p["extra"]["mib"] == 128 for p in done),
                            finished_small=sum(p["extra"]["mib"] == 64 for p in done),
                            total_delay_ms=fsum(p["signal"]["delay_ms"] for p in group if p["extra"]),
                            remaining_ms=distribution(p["signal"]["remaining_ms"] for p in group),
                            delay_ms=distribution(p["signal"].get("delay_ms") for p in group))
    return buckets


def memory(rows):
    waits = [p["signal"] for t in rows for p in t["pulses"]
             if p["signal"] and p["signal"].get("delay_ms", 0) > 0]
    result = {}
    for label, large in (("upgrade", True), ("fallback", False)):
        group = [s for s in waits if s["upgrade"] == large]
        measured = [s for s in group if "held_change_mib" in s and "anon_change_mib" in s]
        result[label] = dict(n=len(group), measured=len(measured),
            idle=sum(s["max_reserved_mib"] == s["max_slots"] == 0 for s in measured),
            both_fell=sum(s["held_change_mib"] < 0 and s["anon_change_mib"] < 0 for s in measured),
            **{k: distribution(s[k] for s in measured) for k in
               ("gain_mib", "anon_change_mib", "file_change_mib", "held_change_mib", "delay_ms")})
    return result


def totals(rows):
    return dict(trials=len(rows), work_mib=sum(t["work_mib"] for t in rows),
                sql=sum(t["sql"] for t in rows), jobs=sum(t["chunks"] for t in rows),
                response_ms=sizing.latency(ms for t in rows for ms in t["response_ms"]),
                peak_mib=max(t["peak_mib"] for t in rows))


def summary(rows):
    ps = [p for t in rows for p in t["pulses"]]
    return dict(**totals(rows),
                overall=refills(ps), by_size={s: refills([p for p in ps if p["size_mib"] == s])
                                              for s in SIZES},
                by_target={b: refills([p for t in rows if t["target_mib"] == b for p in t["pulses"]])
                           for b in LEVELS})


def compare(blocks, wait, reference):
    from random import Random
    rng = Random(600900)
    strata = {}
    for store, target, block in blocks:
        def measures(t):
            r = sizing.metrics(t)
            p = refills(t["pulses"])
            r["other_refill_mib"] = r["refill_mib"] - r["bonus_mib"]
            r["outside_mib"] = r["work_mib"] - r["refill_mib"]
            r["large"] = p["admitted"]-p["small"]
            r["over"] = p["over"]
            r["cache_mib"] = p["cache_mib"]["median"]
            r["competing_pct"] = t["competing_pct"]
            r["sql_gap_s"] = t["sql_gap_s"]
            times = [p["sql"]["next_grant_ms"] for p in t["pulses"]]
            r["recovery_ms"] = fsum(times)/4 if None not in times else None
            return r
        a, b = measures(block[wait]), measures(block[reference])
        strata.setdefault((store, target), []).append(
            {k: a[k]-b[k] if None not in (a[k], b[k]) else None for k in a})
    check(len(strata) == 4 and all(len(v) == 3 for v in strata.values()), "unbalanced pairs")
    pairs = [p for group in strata.values() for p in group]
    draws = [[i+rng.randrange(3) for i in range(0, 12, 3) for _ in range(3)] for _ in range(10000)]
    estimates = {}
    for key in pairs[0]:
        seq = [d[key] for d in pairs]
        if None in seq:
            estimates[key] = dict(missing=seq.count(None))
            continue
        means = sorted(fsum(seq[i] for i in draw)/12 for draw in draws)
        estimates[key] = dict(mean=fsum(seq)/12, lower=means[249], upper=means[9749],
                              more=sum(x > 0 for x in seq), equal=seq.count(0),
                              less=sum(x < 0 for x in seq))
    return estimates


def report(folder):
    prior = sizing.base.previous.prior
    stores, blocks, rows = [], [], []
    for store in (1, 2):
        with patch.object(prior, "ORDER", plan(store)), patch.object(prior, "trial", trial), \
                patch.object(prior, "SIZES", SIZES), patch.object(prior, "HERE", sizing.STABLE):
            study = prior.study(folder / f"store{store}", True)
        if stores:
            check(all(stores[0]["build"][k] == v for k, v in study["build"].items()
                      if k != "start_utc"), "build mismatch")
            check(stores[0]["build"]["start_utc"] < study["build"]["start_utc"], "store order")
        ts = study["trials"]
        check(all(a["cache"]["end"] <= b["cache"]["start"] for a, b in zip(ts, ts[1:])),
              "overlapping backgrounds")
        for i in range(0, len(ts), 3):
            block = {t["wait_ms"]: t for t in ts[i:i+3]}
            check(set(block) == set(WAITS), "incomplete block")
            blocks.append((store, ts[i]["target_mib"], block))
        rows.extend(ts)
        stores.append(dict(build=study["build"], trials=ts, totals=study["totals"], by_room=by_room(ts),
                           full_wait_by_room=by_room(ts, full_wait=True),
                           ranges=study["ranges"],
                           arms={w: refills([p for t in ts if t["wait_ms"] == w for p in t["pulses"]])
                                 for w in WAITS}))
    matched = {w: [] for w in WAITS}
    complete = []
    for _, _, group in blocks:
        passed = 0
        for i in range(4):
            pulses = {w: t["pulses"][i] for w, t in group.items()}
            if all(abs(p["cache_error_mib"]) <= 8 for p in pulses.values()):
                passed += 1
                for w, p in pulses.items():
                    matched[w].append(p)
        if passed == 4:
            complete.append(group)
    return dict(stores=stores, earlier=historical(), ceiling_mib=CEILING/MIB, memory=memory(rows),
                arms={w: summary([t for t in rows if t["wait_ms"] == w]) for w in WAITS},
                matched={w: refills(ps) if ps else None for w, ps in matched.items()},
                matched_trials={w: totals([b[w] for b in complete]) if complete else None for w in WAITS},
                paired={f"{a}_vs_{b}": compare(blocks, a, b) for a, b in ((600, 0), (900, 0), (900, 600))})


if __name__ == "__main__":
    print(json.dumps(report(Path(sys.argv[1])), indent=2, sort_keys=True))
