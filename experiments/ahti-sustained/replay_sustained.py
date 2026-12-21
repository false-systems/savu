"""Reconstruct the live queues, cutoff, drain and idle period."""
import gzip
import hashlib
import json
from pathlib import Path
from statistics import median
import sys

from sustained import (AMOUNTS, CHUNK, CLIENTS, DRAIN, DURATION, HERE, HOLD, MIB,
                       POLICIES, RECOVERY, SECOND, SQL, WORKER)
from fairness import HERE as WORKER_DIR
sys.path.insert(0,str(HERE.parent/"ahti-size"))
sys.path.insert(0,str(HERE.parent/"ahti-queue"))
from design import HZ, MASKS, background
from report import ERROR, FIXED, SUCCESS, WINDOW, check, count, percentile, reconcile

STEP = 30*SECOND


def job_clock(side, job, start, end):
    _,dispatch,result,done = job
    check(start <= dispatch <= end <= done, "dispatch interval")
    if side == SQL:
        a,b,_ = result
        check(dispatch <= a < b <= end, "SQL clock")
    else:
        load,free = result
        check(load[0]*MIB == CHUNK and free[0] == 0, "worker size")
        check(dispatch <= load[1] < load[2] and load[2]+HOLD <= free[1] <= free[2] <= end,
              "mapping interval")
        check(abs(load[4]-load[3]-CHUNK) <= MIB and abs(free[4]-free[3]+CHUNK) <= MIB
              and abs(free[3]-load[4]) <= MIB, "worker charge")


def replay(row):
    start, jobs, policy = row["start"],row["jobs"],row["policy"]
    stop = start+DURATION
    # Keep all arrivals, even ones that never received a grant. A live head
    # remains at its index until the corresponding release reply.
    arrivals = [[start]*CLIENTS,[start]]
    head = [0,0]
    live = {}
    shared = [0]*(DURATION//STEP)
    last = start
    latest = None
    yields,refusals = [0,0],[0,0]
    streak,worst = [0,0],[0,0]
    check(policy in POLICIES and len(jobs)==2, "unknown policy or queue")
    for at,end,amount,reply in row["events"]:
        kind,side,*args = reply
        check(side in (SQL,WORKER) and last<=at<=end<=row["drained"], "guard clock")
        last = end
        i = head[side]
        check(i<len(arrivals[side]), "queue exhausted")
        if kind == "released":
            check(side in live and not amount and i < len(jobs[side]), "unowned release")
            job = jobs[side][i]
            check(job[0]==arrivals[side][i] and job[-1]==end, "FIFO arrival or release")
            if len(live)==2:
                # The dispatcher knows a permit is live from the grant reply
                # until it sends the release. Clip to the load bins.
                for j,begin in enumerate(range(start,stop,STEP)):
                    shared[j] += max(0,min(at,begin+STEP)-max(begin,max(live.values())))
            job_clock(side,job,live.pop(side),at)
            check(args == [sum(AMOUNTS[k] for k in live)], "bad release balance")
            head[side] += 1
            if end < stop:
                arrivals[side].append(end)
            continue
        check(at < stop+DRAIN and side not in live and amount==AMOUNTS[side],
              "duplicate, late or wrong request")
        opposing = 1-side
        both = not live and head[opposing] < len(arrivals[opposing])
        preferred = None
        if both and policy == "alternate":
            preferred = WORKER if latest == SQL else SQL
        elif both and policy == "oldest":
            preferred = min((SQL,WORKER),key=lambda k:arrivals[k][head[k]])
        if preferred is not None and preferred != side:
            check(kind=="yield" and not args, "priority bypass")
            yields[side] += 1
            continue
        pending = sum(AMOUNTS[k] for k in live)
        if kind == "wait":
            check(len(args)==2 and args[0]==pending and 0<=args[1]<amount, "invalid refusal")
            refusals[side] += 1
        else:
            check(kind=="admit" and args==[pending+amount], "bad grant or spurious yield")
            if both and end < stop:
                streak[opposing] += 1
                worst[opposing] = max(worst[opposing],streak[opposing])
            streak[side] = 0
            latest = side
            live[side] = end
    check(not live and head==list(map(len,jobs)), "unreleased grant or uncovered job")
    pending = [a[n:] for a,n in zip(arrivals,head)]
    check(not any(pending) or row["drained"]>=stop+DRAIN, "premature stop")
    return pending, dict(yields=yields,refusals=refusals,bypasses=worst,
                         shared_pct=100*sum(shared)/DURATION,
                         shared_bins_pct=[100*t/STEP for t in shared])


def at_boundary(jobs, pending, at):
    # Timestamps at the boundary belong to the following interval. In
    # particular a release at exactly the cutoff cannot generate a new job.
    queued = [a for a,d,_,_ in jobs if a<at<=d] + [a for a in pending if a<at]
    live = sum(d<at<=done for _,d,_,done in jobs)
    return dict(waiting=len(queued), live=live, oldest_ms=(at-min(queued))/1000 if queued else 0)


def progress(jobs,pending,start,expected):
    stop = start+DURATION
    counts = at_boundary(jobs,pending,stop)
    check(counts["waiting"]+counts["live"]==expected, "missing cutoff request")
    finishes = [done for *_,done in jobs if done<stop]
    boundaries = [start,*finishes,stop]
    intervals = [(b-a,a,b) for a,b in zip(boundaries,boundaries[1:])]
    longest,a,b = max(intervals)
    # Include the observed waiting time for work still queued at cutoff.
    observed = [min(d,stop)-arrival for arrival,d,_,_ in jobs]
    observed.extend(stop-arrival for arrival in pending)
    bins = []
    for end in range(start+STEP,stop+1,STEP):
        waits = [(d-a)/1000 for a,d,_,_ in jobs if end-STEP<=d<end]
        bins.append(dict(at_s=(end-start)//SECOND,completed=sum(end-STEP<=t<end for t in finishes),
                         p95_ms=percentile(waits,95),**at_boundary(jobs,pending,end)))
    return dict(completed=len(finishes), rate=len(finishes)/(DURATION/SECOND),
                gap_s=longest/SECOND, gap_from_s=(a-start)/SECOND, gap_to_s=(b-start)/SECOND,
                observed_wait_s=max(observed)/SECOND, cutoff=counts, bins=bins,
                drain_completions=len(jobs)-len(finishes),left=len(pending),
                wait_p95_ms=percentile([(d-a)/1000 for a,d,_,_ in jobs if d<stop],95))


def samples(row):
    trace = row["trace"]
    start,drain = row["start"],row["drained"]
    check(row["before"]["at"] <= trace[0][0] <= start and
          start+DURATION <= drain <= row["snapshot"]["at"] <= trace[-1][0]-RECOVERY
          and trace[-1][0] <= row["after"]["at"], "sample boundaries")
    kind,base,allowance = row["window"]
    check(kind=="begin" and 0<base<=3<<30 and base+allowance+WINDOW==6<<30
          and abs(trace[0][1]-base)<=16*MIB, "growth budget")
    gaps = [b[0]-a[0] for a,b in zip(trace,trace[1:])]
    check(gaps and min(gaps)>0 and all(min(s[1:])>0 for s in trace), "driver samples")
    first,last = row["clocks"]
    check(first[0]<=first[2]<=start*1000<trace[-1][0]*1000<=last[0]<=last[2], "clock coverage")
    low = min(wall-b for a,wall,b in row["clocks"])
    high = max(wall-a for a,wall,b in row["clocks"])
    check(high-low<1_000_000, "clock uncertainty")
    probes = row["probes"]
    check(probes and probes[0][0]<=start*1000+high+100_000_000 and probes[-1][0]>=last[1],
          "probe coverage")
    check(all(a<=b and current>0 and held>=0 and 0<=reserved<=256*MIB and 0<=slots<=4
              for a,b,current,held,reserved,slots in probes)
          and all(a[1]<=b[0] for a,b in zip(probes,probes[1:])), "server samples")
    active = [p for p in probes if p[0]>=start*1000+high and p[1]<=trace[-1][0]*1000+low]
    peak = max(max(s[1] for s in trace),max(p[2] for p in active))-base
    bins = []
    cpus = row["cpu"]
    check(len(cpus)==DURATION//STEP+1 and cpus[0]["at"]<=start, "CPU coverage")
    for i,begin in enumerate(range(start,start+DURATION,STEP)):
        end = begin+STEP
        driver = [s for s in trace if begin<=s[0]<end]
        server = [p for p in active if p[0]>=begin*1000+high and p[1]<=end*1000+low]
        check(driver and server and cpus[i+1]["at"]>=end, "missing interval")
        bins.append(dict(at_s=(end-start)//SECOND,
                         median_mib=(median(s[1] for s in driver)-base)/MIB,
                         peak_mib=(max(max(s[1] for s in driver),max(p[2] for p in server))-base)/MIB,
                         anon_mib=median(s[2] for s in driver)/MIB,
                         file_mib=median(s[3] for s in driver)/MIB,
                         held_mib=median(p[3] for p in server)/MIB,
                         competing_pct=max(background(cpus[i],cpus[i+1]))))
    recovery = []
    for seconds in (1,5,10,15,20,25,30):
        at = drain+seconds*SECOND
        readings = [s for s in trace if at-SECOND <= s[0] < at]
        check(readings, "missing recovery sample")
        recovery.append(dict(at_s=seconds, median_mib=(median(s[1] for s in readings)-base)/MIB,
                             anon_mib=median(s[2] for s in readings)/MIB,
                             file_mib=median(s[3] for s in readings)/MIB))
    return dict(baseline_mib=base/MIB, peak_mib=peak/MIB, crossed=peak>WINDOW,
                recovery=recovery, initial_anon_mib=trace[0][2]/MIB, initial_file_mib=trace[0][3]/MIB,
                max_gap_ms=max(gaps)/1000, clock_span_us=(high-low)/1000,
                max_probe_gap_ms=max(b[0]-a[0] for a,b in zip(probes,probes[1:]))/1e6,
                drain_growth_mib=(row["snapshot"]["current"]-base)/MIB,
                idle_growth_mib=(trace[-1][1]-base)/MIB, bins=bins)


def trial(row):
    pre = row["preflight"]
    check(0<=pre["cpu_some"]<=100 and 0<=pre["memory_full"]<=3
          and pre["available_kib"]>=4*1024*1024 and pre["wait_us"]>=0, "preflight")
    pending,decisions = replay(row)
    start = row["start"]
    jobs,worker = row["jobs"]
    sql = progress(jobs,pending[SQL],start,CLIENTS)
    work = progress(worker,pending[WORKER],start,1)
    codes = [result[2] for _,_,result,_ in jobs]
    reconcile(row["before"],row["snapshot"],codes)
    reconcile(row["snapshot"],row["after"],[])
    # All four clients and the single worker remain represented at cutoff.
    # Their final offers cannot be replaced during drain.
    check(sql["drain_completions"]+sql["left"]==CLIENTS and
          work["drain_completions"]+work["left"]==1, "drain accounting")
    return dict(policy=row["policy"],sql=sql,worker=work,decisions=decisions,
                correct=codes.count(200),errors=len(codes)-codes.count(200),
                drain_s=(row["drained"]-start-DURATION)/SECOND,memory=samples(row))


def report(folder):
    build = json.loads((folder/"build.json").read_text())
    reference = json.loads((folder.parent/"ahti-fairness/build.json").read_text())
    check(all(build[k]==reference[k] for k in ("revision","server","guard","client","limit","swap","worker"))
          and build["worker"]==hashlib.sha256((WORKER_DIR/"worker.py").read_bytes()).hexdigest()
          and build["masks"]==list(map(list,MASKS)) and build["hz"]==HZ, "build or CPU layout")
    results = {}
    previous = None
    with gzip.open(folder/"trials.jsonl.gz","rt") as f:
        for policy in POLICIES:
            row = json.loads(next(f))
            check(row["policy"]==policy, "schedule")
            if previous:
                check(previous["at"]<=row["before"]["at"], "overlap")
                reconcile(previous,row["before"],[])
            else:
                check(count(row["before"],SUCCESS)==3 and count(row["before"],ERROR)==0, "warmup")
                fixed = {k:count(row["before"],k) for k in FIXED}
            for snap in (row["before"],row["snapshot"],row["after"]):
                check(all(count(snap,k)==v for k,v in fixed.items()), "storage drift")
            results[policy] = trial(row)
            previous = row["after"]
            del row
        final = json.loads(next(f))
        check(final["ready"] and final["count"]==1_000_000 and not f.read(), "final health")
        reconcile(previous,final["final"],[200])
    return dict(build=build,fixed=fixed,policies=results)


if __name__ == "__main__":
    print(json.dumps(report(Path(sys.argv[1])),indent=2,sort_keys=True))
