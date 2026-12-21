"""Reconstruct scheduling and measure progress on each side of the guard."""
import gzip
import hashlib
import json
from pathlib import Path
from statistics import median
import sys
from unittest.mock import patch

from fairness import ARMS, HERE, POLICIES, schedule
from cooperation import CLIENTS, JOBS, MAPPING, MIB, QUERY, TIMEOUT, WORKER
import replay_chunks as previous
from replay_chunks import ERROR, FIXED, HZ, MASKS, SUCCESS, check, count, percentile, reconcile


def turns(row):
    """Independently reconstruct both queue heads from ordered grant events."""
    delay, n = ARMS[row["arm"]]
    policy = row["arm"].split("_")[-1]
    sql, parts = [], []
    last = row["start"]
    latest = None
    live = set()
    yields = [0,0]
    passed = [0,0]
    longest = [0,0]
    guard_events = []
    for event in row["events"]:
        at,end,amount,reply = event
        kind,i,*args = reply
        check(last <= at <= end <= row["finish"], "turn clock")
        last = end
        side = int(i == WORKER)
        if kind == "released":
            check(side in live, "unowned release")
            live.remove(side)
            (parts if side else sql).append(end)
            guard_events.append(event)
            continue
        ready = parts[-1] if parts else row["start"]+delay
        check(side not in live and at < row["start"]+TIMEOUT, "ineligible attempt")
        if side:
            check(at >= ready and len(parts) < n and amount == MAPPING//n, "worker eligibility")
        else:
            check(i == len(sql) < JOBS and amount == QUERY, "SQL eligibility")
        competing = not live and len(parts)<n and len(sql)<JOBS and ready<=at
        preferred = None
        if competing and policy == "alternate":
            preferred = 0 if latest is None else 1-latest
        if competing and policy == "oldest":
            arrival = row["start"] if len(sql)<CLIENTS else sql[-CLIENTS]
            preferred = 0 if arrival <= ready else 1
        if preferred is not None and side != preferred:
            check(kind == "yield" and not args, "priority bypass")
            yields[side] += 1
            continue
        check(kind in ("admit","wait"), "unjustified yield")
        if kind == "admit":
            if competing:
                passed[1-side] += 1
                longest[1-side] = max(longest[1-side],passed[1-side])
            passed[side] = 0
            latest = side
            live.add(side)
        guard_events.append(event)
    check(not live, "leaked turn")
    return guard_events, dict(sql_yields=yields[0],worker_yields=yields[1],
                              max_sql_bypasses=longest[0],max_worker_bypasses=longest[1])


def trial(row):
    events, metrics = turns(row)
    # Verify actual guard commands without treating a host yield as a refusal.
    with patch.dict(previous.ARMS, ARMS):
        t = previous.trial(dict(row,events=events))
    arrival,size,policy = row["arm"].split("_")
    jobs = row["jobs"]
    sql_waits = [(j["dispatch"]-j["queued"])/1000 for j in jobs]
    latency = [(j["reply"][1]-j["queued"])/1000 for j in jobs]
    worker_waits = t["grant_delays_ms"]
    # Censored waits matter if either queue runs out of time.
    stop = row["start"] + TIMEOUT
    if len(jobs) < JOBS:
        arrival_us = row["start"] if len(jobs)<CLIENTS else jobs[-CLIENTS]["done"]
        sql_waits.append(max(0,stop-arrival_us)/1000)
    if not t["worker_done"]:
        ready = max((end for _,end,_,reply in events if reply[:2]==["released",WORKER]),
                    default=row["start"]+ARMS[row["arm"]][0])
        worker_waits = [*worker_waits,max(0,stop-ready)/1000]
    return dict(t, **metrics, policy=policy, arrival=arrival, chunk_mib=int(size),
                sql_latency_ms=latency, sql_max_ms=max(sql_waits),
                worker_max_ms=max(worker_waits), worst_ms=max(sql_waits+worker_waits),
                peak_mib=max(t["growth_mib"],t["probe_growth_mib"]),
                timed_out=bool(t["unstarted"] or not t["worker_done"]))


def summarize(rows):
    latency = [ms for t in rows for ms in t["sql_latency_ms"]]
    total = sum(t["seconds"] for t in rows)
    stats = {k:sum(t[k] for t in rows) for k in
             ("correct","unstarted","errors","worker_done","both_done","crossed","timed_out",
              "correct_5s","worker_done_5s","worker_yields","sql_yields","worker_refusals","sql_refusals")}
    for k in ("seconds","sql_max_ms","worker_max_ms","worst_ms","worker_elapsed_ms","worker_grant_wait_ms"):
        values = [t[k] for t in rows if t[k] is not None]
        stats["median_"+k] = median(values) if values else None
    for k in ("max_worker_bypasses","max_sql_bypasses","peak_mib","worst_ms"):
        stats[k] = max(t[k] for t in rows)
    return dict(stats, bursts=len(rows), sql_latency_p95_ms=percentile(latency,95),
                joint_sql_per_s=stats["correct"]/total,
                overlap_bursts=sum(bool(t["mapping_collect_samples"]) for t in rows))


def compare(results):
    groups = {}
    for t in results:
        key = (t["block"],t["arrival"],t["chunk_mib"])
        groups.setdefault(key,{})[t["policy"]] = t
    comparisons = {}
    for policy in POLICIES[1:]:
        pairs = [(g[policy],g["retry"]) for g in groups.values()]
        comparisons[policy] = {k:dict(lower=sum(a[k]<b[k] for a,b in pairs),
                                      higher=sum(a[k]>b[k] for a,b in pairs),
                                      median_delta=median(a[k]-b[k] for a,b in pairs))
                               for k in ("worst_ms","sql_max_ms","worker_max_ms","seconds")}
    return comparisons


def report(folder):
    build = json.loads((folder/"build.json").read_text())
    reference = json.loads((folder.parent/"ahti-chunks/build.json").read_text())
    check(all(build[k] == reference[k] for k in ("revision","server","guard","client","limit","swap"))
          and build["worker"] == hashlib.sha256((HERE/"worker.py").read_bytes()).hexdigest()
          and build["masks"] == list(map(list,MASKS)) and build["hz"]==HZ, "build or CPU layout")
    with gzip.open(folder/"trials.jsonl.gz","rt") as f:
        rows = list(map(json.loads,f))
    final = rows.pop()
    check(final["ready"] and final["count"]==1_000_000, "final health")
    check([(r["block"],r["arm"]) for r in rows] == list(schedule()), "schedule")
    fixed = {k:count(rows[0]["before"],k) for k in FIXED}
    previous = None
    results = []
    for r in rows:
        pre = r["preflight"]
        check(0 <= pre["cpu_some"] <= 100 and 0 <= pre["memory_full"] <= 3
              and pre["available_kib"] >= 4*1024*1024 and pre["wait_us"] >= 0,
              "host preflight")
        if previous:
            check(r["before"]["at"]-previous["at"] >= 15_000_000, "rest interval")
            reconcile(previous, r["before"], [])
        else:
            check(count(r["before"],SUCCESS)==3 and count(r["before"],ERROR)==0, "warmup")
        for snap in (r["before"],r["after"]):
            check(all(count(snap,k)==v for k,v in fixed.items()), "storage drift")
        results.append(trial(r))
        previous = r["after"]
    reconcile(previous,final["final"],[200])
    return dict(build=build, fixed=fixed, trials=results, comparisons=compare(results),
                overall={p:summarize([t for t in results if t["policy"]==p]) for p in POLICIES},
                policies={arm:summarize([r for r in results if r["arm"] == arm]) for arm in ARMS})


if __name__ == "__main__":
    print(json.dumps(report(Path(sys.argv[1])), indent=2, sort_keys=True))
