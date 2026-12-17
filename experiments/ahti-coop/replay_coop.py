"""Reconcile both users' guard commands with the worker, SQL and cgroup clocks."""
import gzip
import hashlib
import json
from pathlib import Path
from statistics import median
import sys

from cooperation import (ARMS, CLIENTS, HOLD, HORIZON, JOBS, MAPPING, MIB, PRESSURE,
                         QUERY, SWITCH, TIMEOUT, WORKER, schedule)

sys.path.insert(0, str(PRESSURE.parent/"ahti-size"))
sys.path.insert(0, str(PRESSURE.parent/"ahti-queue"))
from design import HZ, MASKS, background
from report import ERROR, FIXED, SUCCESS, WINDOW, check, count, percentile, reconcile


def allocation(r):
    moves = r["moves"]
    if not moves:
        check(r["arm"] != "independent" and r["finish"] >= r["start"]+TIMEOUT,
              "missing worker allocation")
        return
    load, free = moves
    check(load[0]*MIB == MAPPING and free[0] == 0, "mapping size")
    check(r["start"]+SWITCH <= load[1] <= load[2] <= free[1] <= free[2] <= r["finish"]
          and free[1] >= max(r["start"]+HORIZON, load[2]+HOLD), "worker clock or hold")
    for move, delta in [(load, MAPPING), (free, -MAPPING)]:
        check(min(move[3:]) > 0 and abs(move[4]-move[3]-delta) <= MIB, "worker anonymous bytes")
    check(abs(load[4]-free[3]) <= MIB, "worker lost pages")


def permits(r):
    start, jobs, arm = r["start"], r["jobs"], r["arm"]
    due = start+SWITCH
    live = {}
    head = yields = refused = blocked = 0
    worker_grant = None
    idle_refusals = []
    last_sql_release = None
    idle_before_grant = None
    last = start
    for at, end, amount, reply in r["events"]:
        kind, i, *args = reply
        check(last <= at <= end <= r["finish"], "guard clock")
        last = end
        worker = i == WORKER
        if worker:
            check(arm != "independent" and at >= due, "unscheduled worker permit")
        else:
            check(i == head < JOBS and (not i or jobs[i-1]["done"] <= at), "FIFO admission")
        if kind == "released":
            check(amount == 0 and i in live, "unowned release")
            if worker:
                check(r["moves"][1][2] <= at, "early worker release")
            else:
                check(jobs[i]["reply"][1] <= at and end <= jobs[i]["done"], "early SQL release")
                last_sql_release = end
                head += 1
            del live[i]
            check(args == [sum(live.values())], "release balance")
            continue
        check(at < start+TIMEOUT and i not in live and (not worker or worker_grant is None),
              "duplicate or late attempt")
        check(amount == (MAPPING if worker else QUERY), "wrong estimate")
        if arm == "priority" and not worker and at >= due and worker_grant is None:
            check(kind == "yield" and not args, "priority bypassed")
            yields += 1
        elif kind == "wait":
            check(len(args) == 2 and args[0] == sum(live.values()) and 0 <= args[1] < amount,
                  "unjustified refusal")
            if worker:
                refused += 1
                if not live:
                    idle_refusals.append(args[1])
            else:
                blocked += 1
        else:
            check(kind == "admit" and args == [sum(live.values())+amount], "bad grant")
            live[i] = amount
            if worker:
                check(r["moves"] and end <= r["moves"][0][1], "worker touched before grant")
                worker_grant = end
                if last_sql_release is not None and len(live) == 1:
                    idle_before_grant = (end-max(due,last_sql_release))/1000
            else:
                check(i < len(jobs) and end <= jobs[i]["dispatch"], "SQL before grant")
    check(head == len(jobs) and not live, "missing grant or release")
    if arm != "independent":
        check(bool(r["moves"]) == (worker_grant is not None) and (refused or worker_grant),
              "missing worker permit")
    return dict(worker_refusals=refused, sql_refusals=blocked, yields=yields,
                idle_refusals=len(idle_refusals), idle_before_grant_ms=idle_before_grant,
                first_idle_available_mib=idle_refusals[0]/MIB if idle_refusals else None,
                grant_ms=(worker_grant-due)/1000 if worker_grant else None)


def trial(r):
    start, finish, jobs = r["start"], r["finish"], r["jobs"]
    before, after, trace = r["before"], r["after"], r["trace"]
    kind, initial, allowance = r["window"]
    check(kind == "begin" and 0 < initial <= 3<<30 and initial+allowance+WINDOW == 6<<30,
          "growth window")
    check(before["at"] <= trace[0][0] <= start < finish <= trace[-1][0] <= after["at"]
          and abs(trace[0][1]-initial) <= 16*MIB, "sample coverage")
    gaps = [b[0]-a[0] for a,b in zip(trace,trace[1:])]
    check(len(gaps)>1 and min(gaps)>0 and all(min(s[1:])>0 for s in trace), "sample clock")
    check(r["arm"] in ARMS and len(jobs) <= JOBS and
          (len(jobs) == JOBS or finish >= start+TIMEOUT), "incomplete SQL run")
    allocation(r)
    last = start
    for i,job in enumerate(jobs):
        arrival = start if i < CLIENTS else jobs[i-CLIENTS]["done"]
        a,b,code = job["reply"]
        check(job["queued"] == arrival <= last <= job["dispatch"] <= a < b <= job["done"] <= finish,
              "client FIFO or reply clock")
        last = job["done"]
    decisions = permits(r)
    codes = [j["reply"][2] for j in jobs]
    reconcile(before,after,codes)
    a,b = r["cpu"]
    check(a["at"] <= start < finish <= b["at"] and min(a["threads"],b["threads"])>=3,
          "CPU coverage")
    peak = max(s[1] for s in trace)-initial
    over = [s for s in trace if s[1] > initial+WINDOW]
    due = start+SWITCH
    moves = r["moves"]
    waits = [(j["dispatch"]-j["queued"])/1000 for j in jobs]
    return dict(block=r["block"], arm=r["arm"], seconds=(finish-start)/1e6,
                worker_done=bool(moves), correct=codes.count(200), errors=len(codes)-codes.count(200),
                unstarted=JOBS-len(jobs), both_done=bool(moves) and codes.count(200)==JOBS,
                started_5s=sum(j["dispatch"] < start+HORIZON for j in jobs),
                correct_5s=sum(j["reply"][1] <= start+HORIZON and j["reply"][2]==200 for j in jobs),
                in_flight_at_due=sum(j["reply"][0] <= due < j["reply"][1] for j in jobs),
                worker_delay_ms=(moves[0][1]-due)/1000 if moves else None,
                worker_loaded_5s=bool(moves and moves[0][2] <= start+HORIZON),
                sql_before_worker=sum(j["dispatch"] < moves[0][1] for j in jobs) if moves else None,
                sql_after_due_before_worker=sum(due <= j["dispatch"] < moves[0][1] for j in jobs) if moves else None,
                queue_p95_ms=percentile(waits,95) if waits else None, growth_mib=peak/MIB,
                crossed=bool(over), first_over_ms=(over[0][0]-start)/1000 if over else None,
                max_gap_ms=max(gaps)/1000, competing_pct=max(background(a,b)), **decisions)


def summarize(rows):
    totals = {k:sum(r[k] for r in rows) for k in
              ("correct", "errors", "unstarted", "both_done", "worker_done", "crossed",
               "correct_5s", "started_5s", "worker_loaded_5s", "sql_after_due_before_worker")
              if all(r[k] is not None for r in rows)}
    delays = [r["worker_delay_ms"] for r in rows if r["worker_done"]]
    return dict(**totals, median_worker_ms=median(delays) if delays else None,
                max_growth_mib=max(r["growth_mib"] for r in rows),
                median_seconds=median(r["seconds"] for r in rows))


def report(folder):
    build = json.loads((folder/"build.json").read_text())
    reference = json.loads((folder.parent/"ahti-pressure/build.json").read_text())
    check(all(build[k] == reference[k] for k in ("revision","server","guard","client","limit","swap","worker"))
          and build["worker"] == hashlib.sha256((PRESSURE/"worker.py").read_bytes()).hexdigest()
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
    return dict(build=build, fixed=fixed, trials=results,
                policies={arm:summarize([r for r in results if r["arm"] == arm]) for arm in ARMS})


if __name__ == "__main__":
    print(json.dumps(report(Path(sys.argv[1])), indent=2, sort_keys=True))
