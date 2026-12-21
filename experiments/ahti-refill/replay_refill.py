"""Reconstruct fixed-ceiling pressure, permit lifetimes and per-transition reactions."""
import gzip
import hashlib
import json
from pathlib import Path
from statistics import median
import sys
from unittest.mock import patch

from refill import HERE, LOAD, MIB, MOVES, ORDER, SECOND, SIZE, TOLERANCE
import replay_sustained as load
from replay_sustained import (ERROR, FIXED, HZ, MASKS, RECOVERY, SUCCESS, WINDOW,
                              background, check, count, reconcile)

SIDES = ("sql","worker")


def verify_command(record,kind,action):
    storage,op,start,end,size = record
    check((storage,op)==(kind,action) and start<=end and
          size==(SIZE if action=="prime" else 0), "scratch command")
    return start,end


def calibration(setup):
    _,end = verify_command(setup["prime"],"ram","prime")
    begin,_ = verify_command(setup["cleanup"],"ram","drop")
    idle,full = setup["idle"],setup["full"]
    check(setup["files"]>0 and idle[0]<=setup["prime"][2] and
          end+SECOND<=full[0]<=begin and abs(full[4]-idle[4]-SIZE)<=TOLERANCE,
          "calibration timing or charge")
    name,base,allowance = setup["window"]
    check(name=="begin" and 0<base<=3<<30 and base+allowance+WINDOW==6<<30
          and abs(base-full[1])<=16*MIB, "fixed ceiling")
    return base+WINDOW


def memory(row,ceiling):
    # No per-trial reset. Compare both streams with the original absolute ceiling.
    trace,probes = row["trace"],row["probes"]
    start,drain = row["start"],row["drained"]
    check(row["before"]["at"]<=trace[0][0]<=start and start+LOAD<=drain<=row["snapshot"]["at"]
          <=row["cleanup"][2]<=row["cleanup"][3]<=trace[-1][0]-RECOVERY
          and trace[-1][0]<=row["after"]["at"], "sample boundaries")
    gaps = [b[0]-a[0] for a,b in zip(trace,trace[1:])]
    check(gaps and min(gaps)>0 and all(len(s)==5 and min(s[1:3])>0 and min(s[3:])>=0
          for s in trace), "driver samples")
    first,last = row["clocks"]
    check(first[0]<=first[2]<=start*1000<trace[-1][0]*1000<=last[0]<=last[2], "clock coverage")
    low = min(wall-b for a,wall,b in row["clocks"])
    high = max(wall-a for a,wall,b in row["clocks"])
    check(high-low<1_000_000, "clock uncertainty")
    check(probes and probes[0][0]<=start*1000+high+100_000_000 and probes[-1][0]>=last[1]
          and all(a<=b and current>0 and held>=0 and 0<=reserved<=256*MIB and 0<=slots<=4
                  for a,b,current,held,reserved,slots in probes)
          and all(a[1]<=b[0] for a,b in zip(probes,probes[1:])), "server samples")
    active = [p[2] for p in probes if p[0]>=start*1000+high and p[1]<=trace[-1][0]*1000+low]
    check(active,"probe coverage")
    peak = max(max(s[1] for s in trace),max(active))
    a,b = row["cpu"]
    check(a["at"]<=start and b["at"]>=start+LOAD,"CPU coverage")
    return dict(peak_mib=peak/MIB,crossed=peak>ceiling,initial_room_mib=(ceiling-trace[0][1])/MIB,
                max_gap_ms=max(gaps)/1000,max_probe_gap_ms=max(b[0]-a[0] for a,b in zip(probes,probes[1:]))/1e6,
                competing_pct=max(background(a,b)))


def permits(events):
    # The sustained replay has already checked grant ownership and FIFO jobs.
    grants = [[],[]]
    waiting = []
    for at,end,_,(op,side,*_) in events:
        if op=="admit":
            grants[side].append([end,None])
        elif op=="released":
            grants[side][-1][1] = at
        elif op=="wait":
            # A request keeps its ordinal across retries and scheduler yields.
            waiting.append((end,side,len(grants[side])))
    overlap = [(max(a,c),min(b,d)) for a,b in grants[0] for c,d in grants[1]
               if max(a,c)<min(b,d)]
    return grants,waiting,overlap


def delay(at,times,stop):
    return min(((t-at)/1000 for t in times if at<=t<stop),default=None)


def phase(at,stop,grants,waiting,overlap):
    replies = [(t,side,i) for t,side,i in waiting if at<=t<stop]
    both = sum(max(0,min(b,stop)-max(a,at)) for a,b in overlap)
    return dict(duration_ms=(stop-at)/1000, shared_pct=100*both/(stop-at),
                first_shared_ms=delay(at,(max(a,at) for a,b in overlap if b>at),stop),
                first_wait_ms=delay(at,(t for t,_,_ in replies),stop),
                refusals=len(replies), deferred=len({(side,i) for _,side,i in replies}),
                **{name:dict(first_grant_ms=delay(at,(a for a,_ in live),stop),
                             live=any(a<=at<b for a,b in live),
                             grants=sum(at<=a<stop for a,b in live),
                             deferred=len({i for _,s,i in replies if s==side}))
                   for side,(name,live) in enumerate(zip(SIDES,grants))})


def attempts(events,at,stop):
    # A reply can arrive in this interval for an attempt that started before it.
    # Measure only calls actually issued during this interval for response times.
    calls = [(a,b,reply[0]) for a,b,_,reply in events
             if at<=a<stop and reply[0] in ("admit","wait")]
    failed = next(((a,b) for a,b,op in calls if op=="wait"),None)
    return dict(first_call_ms=(calls[0][0]-at)/1000 if calls else None,
                first_result=calls[0][2] if calls else None,
                first_refused_call_ms=(failed[0]-at)/1000 if failed else None,
                first_refused_roundtrip_ms=(failed[1]-failed[0])/1000 if failed else None)


def transition(row,record,stop,ceiling,history):
    _,action,at,end,_ = record
    trace = row["trace"]
    check(at<=end<stop-SECOND,"overlapping changes")
    before = [s for s in trace if at-250_000<=s[0]<at]
    after = [s for s in trace if end<=s[0]<end+250_000]
    segment = [s for s in trace if at<=s[0]<stop]
    check(before and after and segment,"transition samples")
    # File includes shmem on Linux. For disk files remove shmem from the counter.
    def charge(s):
        return s[4] if row["kind"]=="ram" else s[3]-s[4]
    median_before = median(map(charge,before))
    delta = median(map(charge,after))-median_before
    target = SIZE if action=="prime" else -SIZE
    active = {}
    for side,(name,jobs) in enumerate(zip(SIDES,row["jobs"])):
        # Record HTTP or mapping activity at command start separately from grants.
        for i,(_,_,result,done) in enumerate(jobs):
            a,b = result[:2] if side==0 else (result[0][1],result[1][2])
            if a<=at<b:
                active[name] = dict(index=i,release_ms=(done-at)/1000,
                                    status=result[2] if side==0 else "unmapped")
    response = phase(at,stop,*history)
    return dict(action=action,at_s=(at-row["start"])/SECOND,command_ms=(end-at)/1000,
                change_mib=delta/MIB,on_target=abs(delta-target)<=TOLERANCE,
                file_target_ms=delay(at,(s[0] for s in segment
                    if abs(charge(s)-median_before-target)<=TOLERANCE),stop),
                active=active,peak_mib=max(s[1] for s in segment)/MIB,
                first_over_ms=delay(at,(s[0] for s in segment if s[1]>ceiling),stop),
                attempts=attempts(row["events"],at,stop),
                after_command=attempts(row["events"],end,stop),
                response=response,settled=phase(end,stop,*history))


def trial(row,policy,kind,ceiling):
    check((row["policy"],row["kind"])==(policy,kind),"trial order")
    a,b = verify_command(row["prime"],kind,"prime")
    verify_command(row["cleanup"],kind,"drop")
    check(row["idle"][0]<=a and b+SECOND<=row["before"]["at"],"initial file")
    check(len(row["moves"])==len(MOVES),"transition count")
    for record,(seconds,action) in zip(row["moves"],MOVES):
        at,_ = verify_command(record,kind,action)
        check(row["start"]+seconds*SECOND<=at<row["start"]+(seconds+1)*SECOND,"transition timing")
    with patch.object(load,"DURATION",LOAD), patch.object(load,"samples",lambda r:memory(r,ceiling)):
        summary = load.trial(row)
    history = permits(row["events"])
    stop = row["start"]+LOAD
    bounds = [m[2] for m in row["moves"]]+[stop]
    moves = [transition(row,m,t,ceiling,history) for m,t in zip(row["moves"],bounds[1:])]
    check(abs(phase(row["start"],stop,*history)["shared_pct"]-summary["decisions"]["shared_pct"])<1e-8,
          "permit overlap")
    return dict(policy=policy,kind=kind,moves=moves,initial=phase(row["start"],bounds[0],*history),
                sql=summary["sql"]["completed"],chunks=summary["worker"]["completed"],
                correct=summary["correct"],errors=summary["errors"],all_chunks=len(row["jobs"][1]),
                left=summary["sql"]["left"]+summary["worker"]["left"],
                drain_s=summary["drain_s"],**summary["memory"])


def distribution(values):
    values = [v for v in values if v is not None]
    if not values:
        return dict(n=0)
    return dict(n=len(values),minimum=min(values),median=median(values),maximum=max(values))


def summarize(moves):
    phases = [m["response"] for m in moves]
    return dict(n=len(moves),on_target=sum(m["on_target"] for m in moves),
                changes_mib=distribution(m["change_mib"] for m in moves),
                command_ms=distribution(m["command_ms"] for m in moves),
                first_shared_ms=distribution(p["first_shared_ms"] for p in phases),
                resumed_ms=distribution(p["first_shared_ms"] for p in phases if p["first_shared_ms"]!=0),
                first_wait_ms=distribution(p["first_wait_ms"] for p in phases),
                post_command_wait_ms=distribution(m["settled"]["first_wait_ms"] for m in moves),
                active_both=sum(len(m["active"])==2 for m in moves),
                wait_during_command=sum(m["response"]["first_wait_ms"] is not None
                                        and m["response"]["first_wait_ms"]<m["command_ms"] for m in moves),
                refusals=sum(p["refusals"] for p in phases),deferred=sum(p["deferred"] for p in phases),
                settled_shared_pct=distribution(m["settled"]["shared_pct"] for m in moves),
                first_call_ms=distribution(m["attempts"]["first_call_ms"] for m in moves),
                first_refused_roundtrip_ms=distribution(m["attempts"]["first_refused_roundtrip_ms"] for m in moves),
                first_refused=sum(m["attempts"]["first_result"]=="wait" for m in moves),
                after_command_first_refused=sum(m["after_command"]["first_result"]=="wait" for m in moves),
                already_shared=sum(p["first_shared_ms"]==0 for p in phases),
                **{name:dict(active=sum(name in m["active"] for m in moves),
                             release_ms=distribution(m["active"][name]["release_ms"] for m in moves
                                                     if name in m["active"]),
                             deferred=sum(p[name]["deferred"] for p in phases),
                             resume_ms=distribution(p[name]["first_grant_ms"] for p in phases
                                                    if not p[name]["live"]),
                             first_grant_ms=distribution(p[name]["first_grant_ms"] for p in phases))
                   for name in SIDES})


def report(folder):
    build = json.loads((folder/"build.json").read_text())
    reference = json.loads((folder.parent/"ahti-cache/1-build.json").read_text())
    check(all(build[k]==reference[k] for k in ("revision","server","guard","client","limit","swap"))
          and build["worker"]==hashlib.sha256((HERE/"worker.py").read_bytes()).hexdigest()
          and reference["worker"]==hashlib.sha256((HERE.parent/"ahti-cache/worker.py").read_bytes()).hexdigest()
          and build["masks"]==list(map(list,MASKS)) and build["hz"]==HZ, "build or CPU layout")
    trials = []
    with gzip.open(folder/"trials.jsonl.gz","rt") as f:
        setup = json.loads(next(f))
        ceiling = calibration(setup)
        previous = None
        for policy,kind in ORDER:
            row = json.loads(next(f))
            if previous:
                check(previous["at"]<=row["idle"][0],"trial overlap")
                reconcile(previous,row["before"],[])
            else:
                check(setup["cleanup"][3]<=row["idle"][0] and count(row["before"],SUCCESS)==3
                      and count(row["before"],ERROR)==0,"warmup")
                fixed = {k:count(row["before"],k) for k in FIXED}
            for snap in (row["before"],row["snapshot"],row["after"]):
                check(all(count(snap,k)==v for k,v in fixed.items()),"storage drift")
            trials.append(trial(row,policy,kind,ceiling))
            previous = row["after"]
        final = json.loads(next(f))
        check(final["ready"] and final["count"]==1_000_000 and not f.read(),"final health")
        reconcile(previous,final["final"],[200])
    groups = {}
    for action in ("drop","prime"):
        for label in ("all","ram","disk","retry","alternate","on_target"):
            moves = [m for r in trials for m in r["moves"] if m["action"]==action and
                     (label in ("all",r["kind"],r["policy"]) or (label=="on_target" and m["on_target"]))]
            groups[action+"_"+label] = summarize(moves)
    return dict(build=build,setup=setup,ceiling_mib=ceiling/MIB,trials=trials,groups=groups)


if __name__=="__main__":
    print(json.dumps(report(Path(sys.argv[1])),indent=2,sort_keys=True))
