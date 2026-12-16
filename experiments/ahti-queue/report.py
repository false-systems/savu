"""Reconcile client replies, FIFO ordering, Savu permits and server counters."""
from collections import Counter
import gzip
import json
from pathlib import Path
from statistics import median
import sys

MIB = 1 << 20
ARMS = ("direct", "one", "two", "savu")
RESERVE = 224*MIB
WINDOW = 512*MIB
SUCCESS = 'query_total{interface="http_sql",result="success"}'
ERROR = 'query_total{interface="http_sql",result="error"}'
LIMIT = 'query_errors_total{error_kind="memory_limit",interface="http_sql"}'
BUSY = 'query_errors_total{error_kind="busy",interface="http_sql"}'
ACCEPTED = 'append_total{record_kind="occurrence",result="success"}'
FIXED = ("hot_records", "hot_bytes", "wal_bytes", "cold_files", "cold_bytes",
         'checkpoint_total{result="success"}')


def check(ok, reason):
    if not ok:
        raise ValueError(reason)


def count(s, k):
    return int(s["metrics"].get(k, 0))


def reconcile(before, after, codes):
    totals = Counter(codes)
    check(set(totals) <= {200, 429, 507}, "unexpected SQL response")
    for k,n in [(SUCCESS, totals[200]), (ERROR, totals[429]+totals[507]),
                (LIMIT, totals[507]), (BUSY, totals[429])]:
        check(count(after,k)-count(before,k) == n, "client/server mismatch")
    for s in (before,after):
        check(count(s, ACCEPTED) == 1_000_000 and
              not any(s["events"][k] for k in ("max","oom","oom_kill")), "service or memory error")


def same_server(build, reference):
    check(all(build[k] == reference[k] for k in ("revision","server","client","limit","swap")),
          "scale server or client mismatch")


def calibration(folder, name, reference):
    with gzip.open(folder/f"{name}.json.gz", "rt") as f:
        data = json.load(f)
    same_server(data["build"], reference)
    check(data["build"]["guard"] == reference["guard"], "unexpected calibration helper")
    cases = data["cases"]
    expected = ([(n,1) for n in (131072,196608,262144,327680,393216)] if name == "limit" else
                [(n,c) for n in (32768,65536,98304,131072,196608,262144) for c in (1,2,4)])
    check([(r["n"],len(r["replies"])) for r in cases] == expected, "calibration schedule")
    result = []
    for r in cases:
        codes = [q[2] for q in r["replies"]]
        reconcile(r["before"], r["after"], codes)
        peak = max(row[1] for row in r["trace"])
        result.append(dict(rows=r["n"], codes=codes,
                           growth_mib=round((peak-r["before"]["current"])/MIB, 2)))
    return result


def permits(row):
    events, jobs = row["events"], row["jobs"]
    if row["arm"] != "savu":
        check(not events, "guard in control")
        return 0
    live = set()
    released = set()
    high = 0
    last = row["start"]
    head = 0
    for at,kind,i,pending,*extra in events:
        check(last <= at <= row["finish"] and 0 <= i < len(jobs), "permit event time or index")
        last = at
        job = jobs[i]
        if kind == "released":
            check(i in live and job["reply"][1] <= at and not extra, "premature release")
            released.add(i)
            live.remove(i)
        else:
            while head < len(jobs) and jobs[head].get("expired", at+1) <= at:
                head += 1
            check(i == head and job["queued"] <= at, "non-FIFO attempt")
            if kind == "wait":
                check(len(extra)==1 and 0 <= extra[0] < RESERVE, "unjustified refusal")
            else:
                check(kind == "admit" and not extra and at <= job["dispatch"], "invalid grant")
                live.add(i)
                head += 1
        check(pending == len(live)*RESERVE, "bad outstanding promise total")
        high = max(high, len(live))
    check(not live and released == {i for i,j in enumerate(jobs) if "reply" in j}, "missing permits")
    return high


def concurrency(intervals):
    events = [(t,delta) for a,b in intervals for t,delta in ((a,1),(b,-1))]
    active = high = 0
    for _,delta in sorted(events):
        active += delta
        high = max(high,active)
    return high


def times(row):
    jobs = row["jobs"]
    check(len(jobs)==16 and [j["client"] for j in jobs[:4]] == list(range(4)), "missing clients")
    previous = [None]*4
    last_queued = last_dispatch = row["start"]
    calls = []
    waits, latency, codes = [], [], []
    for job in jobs:
        i = job["client"]
        check(0 <= i < 4 and last_queued <= job["queued"], "client or arrival order")
        old = previous[i]
        if old is None:
            check(job["iteration"] == 0 and job["queued"] == row["start"], "initial wave")
        else:
            check(job["iteration"] == old[0]+1 and old[1] <= job["queued"], "overlapping client")
        last_queued = job["queued"]
        if "expired" in job:
            end = dispatch = job["expired"]
            check(end-last_queued >= 45_000_000 and "reply" not in job, "invalid queue timeout")
        else:
            dispatch = job["dispatch"]
            start,end,code = job["reply"]
            check(dispatch <= start < end <= row["finish"], "request clock")
            calls.append((start,end))
            codes.append(code)
            if code == 200:
                latency.append((end-last_queued)/1000)
        check(max(last_queued,last_dispatch) <= dispatch <= row["finish"], "dispatch order")
        waits.append((dispatch-last_queued)/1000)
        last_dispatch = dispatch
        previous[i] = (job["iteration"],end)
    check(all(v[0]==3 for v in previous), "client quota")
    return calls, codes, waits, latency


def trial(row):
    arm = row["arm"]
    before, after = row["before"], row["after"]
    mode, initial, allowance = row["window"]
    check(mode=="begin" and initial+allowance+WINDOW==6<<30 and allowance>0, "window")
    check(before["at"] <= row["start"] < row["finish"] <= after["at"], "clock")
    calls,codes,waits,latency = times(row)
    width = concurrency(calls)
    check(1 <= width <= {"one":1,"two":2}.get(arm,4), "client concurrency")
    high = permits(row)
    # From a denial with no live permits through the next attempt's response.
    # Includes polling and the next decision's cost. No SQL ran in these gaps.
    idle_us = sum(b[0]-a[0] for a,b in zip(row["events"],row["events"][1:])
                  if a[1]=="wait" and a[3]==0)
    if arm == "savu":
        check(width <= high, "uncovered query")
    reconcile(before, after, codes)
    samples = row["trace"]
    gaps = [b[0]-a[0] for a,b in zip(samples,samples[1:])]
    check(len(gaps)>1 and min(gaps)>0 and samples[0][0] <= row["start"] and
          samples[-1][0] >= row["finish"], "trace coverage")
    check(all(min(s[1:])>0 for s in samples), "invalid charge")
    elapsed = (row["finish"]-row["start"])/1e6
    growth = max(0, max(s[1] for s in samples)-initial)
    result = dict(arm=arm, block=row["block"], seconds=elapsed,
                  success=codes.count(200), http_507=codes.count(507), http_429=codes.count(429),
                  expired=16-len(codes), qps=codes.count(200)/elapsed, concurrent=width,
                  idle_wait_s=idle_us/1e6, max_permits=high, waits=sum(e[1]=="wait" for e in row["events"]),
                  cpu_s=(after["cpu_us"]-before["cpu_us"])/1e6,
                  peak_anon_mib=max(s[2] for s in samples)/MIB,
                  peak_current_mib=max(s[1] for s in samples)/MIB,
                  growth_mib=growth/MIB, crossed=growth>WINDOW, max_gap_ms=max(gaps)/1000)
    return result, waits, latency


def percentile(values, p):
    if values:
        return sorted(values)[(len(values)*p-1)//100]
    return None


def summary(trials):
    rows = [r for r,_,_ in trials]
    waits = [t for _,ws,_ in trials for t in ws]
    latencies = [t for _,_,ts in trials for t in ts]
    result = {k:sum(r[k] for r in rows) for k in
              ("success","http_507","http_429","expired","seconds","cpu_s","crossed","waits","idle_wait_s")}
    result.update(max_wait_ms=max(waits),
                  idle_pct=100*result["idle_wait_s"]/result["seconds"],
                  qps=result["success"]/result["seconds"], median_qps=median(r["qps"] for r in rows),
                  median_anon_mib=median(r["peak_anon_mib"] for r in rows),
                  median_growth_mib=median(r["growth_mib"] for r in rows),
                  worst_growth_mib=max(r["growth_mib"] for r in rows),
                  max_active=max(r["concurrent"] for r in rows),
                  p50_wait_ms=percentile(waits,50), p95_wait_ms=percentile(waits,95),
                  p50_success_ms=percentile(latencies,50), p95_success_ms=percentile(latencies,95))
    return result


def report(folder):
    build = json.loads((folder/"build.json").read_text())
    reference = json.loads((folder.parent/"ahti-admit/build.json").read_text())
    same_server(build, reference)
    check(build["limit"]==6<<30 and build["swap"]==0, "cgroup configuration")
    with gzip.open(folder/"trials.jsonl.gz","rt") as f:
        rows = list(map(json.loads, f))
    final = rows.pop()
    check(len(rows)==32 and final["ready"] and final["count"]==1_000_000, "incomplete run")
    fixed = {k:count(rows[0]["before"],k) for k in FIXED}
    previous = None
    results = []
    for idx,row in enumerate(rows):
        block,pos = divmod(idx,4)
        check(row["block"]==block+1 and row["arm"]==ARMS[(block+(0,1,3,2)[pos])%4], "schedule")
        if previous:
            check(row["before"]["at"]-previous["at"] >= 15_000_000, "missing rest period")
            reconcile(previous,row["before"],[])
        else:
            check(count(row["before"],SUCCESS)==3 and count(row["before"],ERROR)==0, "warmup")
        for snap in (row["before"],row["after"]):
            check(all(count(snap,k)==v for k,v in fixed.items()), "storage drift")
        results.append(trial(row))
        previous = row["after"]
    reconcile(previous,final["final"],[200])
    arms = {a:[t for t in results if t[0]["arm"]==a] for a in ARMS}
    paired = {}
    for control in ARMS[:-1]:
        pairs = [(g[0],c[0]) for g,c in zip(arms["savu"],arms[control],strict=True)]
        paired[control] = dict(faster=sum(g["qps"]>c["qps"] for g,c in pairs),
                               lower_growth=sum(g["growth_mib"]<c["growth_mib"] for g,c in pairs),
                               more_success=sum(g["success"]>c["success"] for g,c in pairs))
    return dict(build=build, fixed=fixed, trials=[r for r,_,_ in results],
                calibration={k:calibration(folder,k,reference) for k in ("limit","range")},
                arms={a:summary(t) for a,t in arms.items()}, savu_vs=paired)


if __name__ == "__main__":
    print(json.dumps(report(Path(sys.argv[1])), indent=2, sort_keys=True))
