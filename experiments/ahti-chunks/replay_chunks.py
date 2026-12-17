"""Reconcile repeated worker grants and measure SQL/worker overlap."""
import gzip
import hashlib
import json
from pathlib import Path
from statistics import median
import sys

from chunks import ARMS, COOP, schedule
from cooperation import CLIENTS, HOLD, HORIZON, JOBS, MAPPING, MIB, PRESSURE, QUERY, TIMEOUT, WORKER

sys.path.insert(0, str(COOP.parent/"ahti-size"))
sys.path.insert(0, str(COOP.parent/"ahti-reuse"))
from design import HZ, MASKS, background
from evaluate import ERROR, FIXED, SUCCESS, WINDOW, check, count, percentile, reconcile, validate_probe


def mappings(row, due, pieces):
    moves = row["moves"]
    check(len(moves) % 2 == 0 and len(moves) <= pieces*2, "incomplete mapping")
    pairs = list(zip(moves[::2], moves[1::2]))
    check(len(pairs) == pieces or row["finish"] >= row["start"]+TIMEOUT, "missing mapping")
    last = due
    for i,(load, free) in enumerate(pairs):
        amount = MAPPING//pieces
        hold = (i+1)*HOLD//pieces - i*HOLD//pieces
        check(load[0]*MIB == amount and free[0] == 0, "mapping size")
        check(last <= load[1] < load[2] and load[2]+hold <= free[1] <= free[2] <= row["finish"],
              "worker order or hold")
        for move,delta in ((load,amount), (free,-amount)):
            check(min(move[3:]) > 0 and abs(move[4]-move[3]-delta) <= MIB, "worker charge")
        check(abs(load[4]-free[3]) <= MIB, "worker lost pages")
        last = free[2]
    return pairs


def permits(row, due, pieces, pairs):
    jobs = row["jobs"]
    head = part = sql_waits = worker_waits = simultaneous = 0
    ready = due
    delays = []
    first_worker_reply = None
    first_worker_grant_pending = None
    last = row["start"]
    live = {}
    for at,end,amount,reply in row["events"]:
        kind, i, *args = reply
        check(last <= at <= end <= row["finish"], "guard clock")
        last = end
        worker = i == WORKER
        if worker:
            check(at >= ready and part < pieces, "unexpected worker attempt")
        else:
            check(i == head < JOBS and (not i or jobs[i-1]["done"] <= at), "SQL order")
        if kind == "released":
            check(amount == 0 and i in live, "unowned release")
            if worker:
                check(pairs[part][1][2] <= at, "release before unmap")
                part += 1
                ready = end
            else:
                check(jobs[i]["reply"][1] <= at and end <= jobs[i]["done"], "early SQL release")
                head += 1
            del live[i]
            check(args == [sum(live.values())], "release balance")
            continue
        check(i not in live and at < row["start"]+TIMEOUT, "duplicate or late reservation")
        check(amount == (MAPPING//pieces if worker else QUERY), "wrong estimate")
        if worker and first_worker_reply is None:
            first_worker_reply = reply
        if kind == "wait":
            check(len(args) == 2 and args[0] == sum(live.values()) and 0 <= args[1] < amount,
                  "unjustified refusal")
            worker_waits += worker
            sql_waits += not worker
        else:
            check(kind == "admit" and args == [sum(live.values())+amount], "bad grant")
            simultaneous += bool(live)
            live[i] = amount
            if worker:
                check(part < len(pairs) and end <= pairs[part][0][1], "mapping before grant")
                if part == 0:
                    first_worker_grant_pending = args[0]
                delays.append((end-ready)/1000)
            else:
                check(i < len(jobs) and end <= jobs[i]["dispatch"], "SQL before grant")
    check(not live and part == len(pairs) and head == len(jobs), "missing grant or release")
    return dict(first_worker_reply=first_worker_reply, first_worker_grant_pending=first_worker_grant_pending,
                grant_delays_ms=delays, worker_refusals=worker_waits, sql_refusals=sql_waits,
                concurrent_grants=simultaneous)


def overlap(row, pairs):
    # Bound server wall-time timestamps using clock pairs on both sides of
    # this trial. Leave an extra millisecond at each edge of the interval.
    first,last = row["clocks"]
    check(first[2] <= row["start"]*1000 < row["finish"]*1000 <= last[0]
          and first[0] <= first[2] and last[0] <= last[2], "clock coverage")
    low = min(wall-b for a,wall,b in row["clocks"])
    high = max(wall-a for a,wall,b in row["clocks"])
    check(high-low < 1_000_000, "clock uncertainty")
    probes = row["probes"]
    check(len(probes)>1 and probes[0][0] <= row["start"]*1000+high+100_000_000
          and probes[-1][0] >= last[1], "probe coverage")
    for p in probes:
        validate_probe(p)
    check(all(a[1] <= b[0] for a,b in zip(probes,probes[1:])), "probe order")
    calls = [(j["reply"][0], j["reply"][1]) for j in row["jobs"]]
    active = [p for p in probes if p[3] > 0]

    def concurrent(a,b):
        intervals = [(max(a,x),min(b,y)) for x,y in calls if max(a,x)<min(b,y)]
        elapsed = sum(y-x for x,y in intervals)
        hits = sum(any(x*1000+high+1_000_000 <= p[0] and p[1] <= y*1000+low-1_000_000
                       for x,y in intervals) for p in active)
        return elapsed/1000, hits

    details = []
    for load,free in pairs:
        ms, hits = concurrent(load[1],load[2])
        held_ms, held_hits = concurrent(load[2],free[1])
        details.append(dict(mapping_http_ms=ms, mapping_collect_samples=hits,
                            held_http_ms=held_ms, held_collect_samples=held_hits))
    peak = max(p[12] for p in probes if p[0] >= row["start"]*1000+high
               and p[1] <= row["finish"]*1000+low)
    return dict(probe_growth_mib=(peak-row["window"][1])/MIB, parts=details, mapping_http_ms=sum(p["mapping_http_ms"] for p in details),
                mapping_collect_samples=sum(p["mapping_collect_samples"] for p in details),
                held_collect_samples=sum(p["held_collect_samples"] for p in details),
                clock_span_us=(high-low)/1000, collect_samples=len(active),
                max_probe_gap_ms=max(b[0]-a[0] for a,b in zip(probes,probes[1:]))/1e6)


def trial(row):
    start, finish, jobs = row["start"], row["finish"], row["jobs"]
    before, after, trace = row["before"], row["after"], row["trace"]
    delay,pieces = ARMS[row["arm"]]
    due = start+delay
    kind, initial, allowance = row["window"]
    check(kind == "begin" and 0 < initial <= 3<<30 and initial+allowance+WINDOW == 6<<30,
          "growth window")
    check(before["at"] <= trace[0][0] <= start < finish <= trace[-1][0] <= after["at"]
          and abs(trace[0][1]-initial) <= 16*MIB, "sample coverage")
    gaps = [b[0]-a[0] for a,b in zip(trace,trace[1:])]
    check(len(gaps)>1 and min(gaps)>0 and all(min(s[1:])>0 for s in trace), "sample clock")
    check(len(jobs) <= JOBS and (len(jobs) == JOBS or finish >= start+TIMEOUT), "missing SQL")
    last = start
    for i,job in enumerate(jobs):
        arrival = start if i < CLIENTS else jobs[i-CLIENTS]["done"]
        a,b,code = job["reply"]
        check(job["queued"] == arrival <= last <= job["dispatch"] <= a < b <= job["done"] <= finish,
              "client FIFO or reply clock")
        last = job["done"]
    pairs = mappings(row, due, pieces)
    decisions = permits(row, due, pieces, pairs)
    activity = overlap(row, pairs)
    codes = [j["reply"][2] for j in jobs]
    reconcile(before,after,codes)
    a,b = row["cpu"]
    check(a["at"] <= start < finish <= b["at"] and min(a["threads"],b["threads"])>=3,
          "CPU coverage")
    peak = max(s[1] for s in trace)-initial
    waits = [(j["dispatch"]-j["queued"])/1000 for j in jobs]
    complete = len(pairs) == pieces
    return dict(block=row["block"], arm=row["arm"], seconds=(finish-start)/1e6,
                worker_done=complete, correct=codes.count(200), errors=len(codes)-codes.count(200),
                unstarted=JOBS-len(jobs), both_done=complete and codes.count(200)==JOBS,
                correct_5s=sum(j["reply"][1] <= start+HORIZON and j["reply"][2]==200 for j in jobs),
                worker_done_5s=complete and pairs[-1][1][2]<=start+HORIZON,
                first_touch_ms=(pairs[0][0][1]-due)/1000 if pairs else None,
                worker_elapsed_ms=(pairs[-1][1][2]-due)/1000 if complete else None,
                worker_grant_wait_ms=sum(decisions["grant_delays_ms"]) if complete else None,
                sql_at_due=sum(j["reply"][0] <= due < j["reply"][1] for j in jobs),
                sql_before_worker=sum(j["reply"][1] <= pairs[0][0][1] for j in jobs) if pairs else None,
                sql_during_worker=sum(pairs[0][0][1] <= j["reply"][1] <= pairs[-1][1][2]
                                      for j in jobs) if pairs else 0,
                queue_p95_ms=percentile(waits,95), sql_done_s=(last-start)/1e6 if len(jobs)==JOBS else None,
                growth_mib=peak/MIB, crossed=max(peak/MIB,activity["probe_growth_mib"])>WINDOW/MIB,
                max_gap_ms=max(gaps)/1000, competing_pct=max(background(a,b)), **decisions, **activity)


def summarize(rows):
    totals = {k:sum(r[k] for r in rows) for k in
              ("correct","errors","unstarted","both_done","worker_done","crossed","worker_done_5s",
               "correct_5s","sql_during_worker","mapping_collect_samples","held_collect_samples")}

    def middle(key):
        values = [r[key] for r in rows if r[key] is not None]
        return median(values) if values else None

    return dict(**totals, median_wait_ms=middle("worker_grant_wait_ms"),
                median_worker_elapsed_ms=middle("worker_elapsed_ms"),
                median_queue_p95_ms=middle("queue_p95_ms"), median_seconds=middle("seconds"),
                max_growth_mib=max(max(r["growth_mib"],r["probe_growth_mib"]) for r in rows),
                concurrent_bursts=sum(bool(r["mapping_collect_samples"]) for r in rows),
                http_overlap_bursts=sum(bool(r["mapping_http_ms"]) for r in rows),
                simultaneous_permit_bursts=sum(bool(r["concurrent_grants"]) for r in rows))


def report(folder):
    build = json.loads((folder/"build.json").read_text())
    reference = json.loads((folder.parent/"ahti-coop/build.json").read_text())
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
