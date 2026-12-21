"""Audit variable memory-backed refills against one absolute Savu ceiling."""
import gzip
import hashlib
import json
from pathlib import Path
from statistics import median
import sys
from unittest.mock import patch

from margin import HERE, LOAD, MIB, ORDER, SECOND, SIZES, TOLERANCE, moves
from replay_refill import (ERROR, FIXED, HZ, MASKS, SIDES, SUCCESS, calibration, check, count,
                           distribution, load, memory, permits, phase, reconcile, verify_command)


def samples(row):
    # Bound server probe times with the driver's two wall/monotonic clock brackets.
    low = min(wall-b for a,wall,b in row["clocks"])
    high = max(wall-a for a,wall,b in row["clocks"])
    readings = [(t,t,current,"driver") for t,current,*_ in row["trace"]]
    for a,b,current,*_ in row["probes"]:
        readings.append(((a-high)//1000,(b-low+999)//1000,current,"server"))
    return sorted(readings,key=lambda s:s[1])


def crossing(readings,start,stop,ceiling,grants):
    # Attribute only readings wholly inside the pulse. Choose the earliest
    # completed over-ceiling observation, retaining the clock uncertainty.
    inside = [s for s in readings if start<=s[0] and s[1]<stop]
    check(inside,"empty pulse")
    peak = max(s[2] for s in inside)
    over = [s for s in inside if s[2]>ceiling]
    first = None
    if over:
        a,b,current,source = over[0]
        live = {}
        uncertain = []
        for name,side in zip(SIDES,grants):
            for i,(grant,release) in enumerate(side):
                if grant<=a and b<release:
                    live[name] = dict(job=i,grant_ms=(grant-start)/1000,
                                      release_ms=(release-start)/1000,held_at_start=grant<=start)
                elif grant<=b and release>a:
                    uncertain.append(name)
        first = dict(source=source,at_ms=(b-start)/1000,span_ms=(b-a)/1000,
                     over_mib=(current-ceiling)/MIB,live=live,uncertain=uncertain)
    return dict(peak_mib=peak/MIB,excess_mib=(peak-ceiling)/MIB,first=first,
                driver_over=sum(s[3]=="driver" for s in over),
                server_over=sum(s[3]=="server" for s in over))


def pulse(row,fill,drop,stop,ceiling,readings,history):
    _,_,start,end,size = fill
    _,_,release,empty,_ = drop
    check(start<=end<release-SECOND and release<=empty<stop-250_000,"pulse interval")
    def charge(at):
        v = [s[4] for s in row["trace"] if at<=s[0]<at+250_000]
        check(v,"missing file readings")
        return median(v)

    base = charge(start-250_000)
    gain = charge(end)-base
    retained = charge(release-250_000)-base
    residual = charge(empty)-base
    controlled = max(abs(gain-size),abs(retained-size),abs(residual))<=TOLERANCE
    grants,waiting,_ = history
    pressure = phase(start,release,*history)
    full = phase(end,release,*history)
    recovery = phase(release,stop,*history)
    held = {}
    for name,side in zip(SIDES,grants):
        for i,(a,b) in enumerate(side):
            if a<=start<b:
                held[name] = dict(job=i,release_ms=(b-start)/1000)
    # Include any later replacements. Use the actual release reply for the
    # last job, so samples strictly after it have no outstanding grant.
    final_return = max((row["jobs"][side][i][-1] for side,items in enumerate(grants)
                        for i,(a,b) in enumerate(items) if a<release and b>=start),default=start)
    tail = [v for a,b,v,_ in readings if final_return<a and b<release]
    recovery_over = [(b-release)/1000 for a,b,v,_ in readings
                     if release<=a and b<stop and v>ceiling]
    result = crossing(readings,start,release,ceiling,grants)
    last = max((v["release_ms"] for v in held.values()),default=None)
    first = result["first"]
    if first:
        upper = start+round(first["at_ms"]*1000)
        lower = upper-round(first["span_ms"]*1000)
        prior = [(t,side) for t,side,_ in waiting if start<=t<lower]
        first["prior_refusal"] = bool(prior)
        first["first_refused_side"] = SIDES[prior[0][1]] if prior else None
        first["granted_after_refusal"] = [name for name,g in first["live"].items()
                                          if prior and start+round(g["grant_ms"]*1000)>prior[0][0]]
        first["during_write"] = upper<end
        first["last_live_release_ms"] = max((g["release_ms"] for g in first["live"].values()),default=None)
        result["last_over_ms"] = max((b-start)/1000 for a,b,v,_ in readings
                                    if start<=a and b<release and v>ceiling)
        result["next_below_ms"] = next(((b-start)/1000 for a,b,v,_ in readings
                                      if upper<a and b<release and v<=ceiling),None)
        result["next_grant_ms"] = min(((a-start)/1000 for side in grants for a,_ in side
                                      if upper<a<release),default=None)
    return dict(size_mib=size//MIB,at_s=(start-row["start"])/SECOND,write_ms=(end-start)/1000,
                gain_mib=gain/MIB,retained_mib=retained/MIB,residual_mib=residual/MIB,
                controlled=controlled,held=held,last_original_release_ms=last,
                final_return_ms=(final_return-start)/1000,
                tail_peak_mib=max(tail)/MIB if tail else None,
                over_after_returns=any(v>ceiling for v in tail),
                last_recovery_over_ms=max(recovery_over,default=None),
                deferred=pressure["deferred"],refusals=pressure["refusals"],
                first_wait_ms=pressure["first_wait_ms"],
                full_grants=sum(full[k]["grants"] for k in SIDES),
                full_shared_pct=full["shared_pct"],resume_ms=recovery["first_shared_ms"],
                next_sql_ms=recovery["sql"]["first_grant_ms"],
                next_worker_ms=recovery["worker"]["first_grant_ms"],**result)


def trial(row,policy,sizes,ceiling):
    check(row["policy"]==policy and row["kind"]=="sweep","trial order")
    a,b = verify_command(row["prime"],"ram","empty")
    verify_command(row["cleanup"],"ram","empty")
    check(row["idle"][0]<=a and b+SECOND<=row["before"]["at"],"initial file")
    records = row["moves"]
    plan = moves(sizes)
    check(len(records)==len(plan),"pulse count")
    for record,(seconds,op) in zip(records,plan):
        kind,action,start,end,size = record
        check((kind,action)==("ram",op) and size==(int(op)*MIB if op.isdecimal() else 0),
              "file command")
        check(row["start"]+seconds*SECOND<=start<row["start"]+(seconds+1)*SECOND
              and start<=end,"command timing")
    with patch.object(load,"DURATION",LOAD), patch.object(load,"samples",lambda r:memory(r,ceiling)):
        summary = load.trial(row)
    history = permits(row["events"])
    readings = samples(row)
    bounds = [m[2] for m in records[2::2]]+[row["start"]+LOAD]
    pulses = [pulse(row,fill,drop,t,ceiling,readings,history)
              for fill,drop,t in zip(records[::2],records[1::2],bounds,strict=True)]
    outside = sum(current>ceiling and row["start"]<=a and b<row["trace"][-1][0]
                  and not any(f[2]<=a and b<d[2] for f,d in zip(records[::2],records[1::2]))
                  for a,b,current,_ in readings)
    return dict(policy=policy,pulses=pulses,outside_over=outside,
                sql=summary["sql"]["completed"],chunks=summary["worker"]["completed"],
                correct=summary["correct"],errors=summary["errors"],all_chunks=len(row["jobs"][1]),
                left=summary["sql"]["left"]+summary["worker"]["left"],
                drain_s=summary["drain_s"],**summary["memory"])


def summarize(pulses):
    first = [p["first"] for p in pulses if p["first"]]
    return dict(n=len(pulses),controlled=sum(p["controlled"] for p in pulses),
                over_after_returns=sum(p["over_after_returns"] for p in pulses),
                crossed=len(first),prior_refusal=sum(f["prior_refusal"] for f in first),
                live=sum(bool(f["live"]) for f in first),
                live_granted_after_refusal=sum(bool(f["granted_after_refusal"]) for f in first),
                both_streams=sum(bool(p["driver_over"] and p["server_over"]) for p in pulses),
                original_live=sum(any(g["held_at_start"] for g in f["live"].values()) for f in first),
                peak_mib=distribution(p["peak_mib"] for p in pulses),
                excess_mib=distribution(p["excess_mib"] for p in pulses),
                first_over_ms=distribution(f["at_ms"] for f in first),
                write_ms=distribution(p["write_ms"] for p in pulses),
                first_wait_ms=distribution(p["first_wait_ms"] for p in pulses),
                resume_ms=distribution(p["resume_ms"] for p in pulses),
                full_grants=sum(p["full_grants"] for p in pulses),
                refused=sum(p["refusals"] for p in pulses))


def report(folder):
    build = json.loads((folder/"build.json").read_text())
    reference = json.loads((folder.parent/"ahti-refill/build.json").read_text())
    check(all(build[k]==reference[k] for k in ("revision","server","guard","client","limit","swap"))
          and build["worker"]==hashlib.sha256((HERE/"worker.py").read_bytes()).hexdigest()
          and reference["worker"]==hashlib.sha256((HERE.parent/"ahti-refill/worker.py").read_bytes()).hexdigest()
          and build["masks"]==list(map(list,MASKS)) and build["hz"]==HZ, "build or CPU layout")
    trials = []
    with gzip.open(folder/"trials.jsonl.gz","rt") as f:
        setup = json.loads(next(f))
        ceiling = calibration(setup)
        previous = None
        for policy,sizes in ORDER:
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
            trials.append(trial(row,policy,sizes,ceiling))
            previous = row["after"]
        final = json.loads(next(f))
        check(final["ready"] and final["count"]==1_000_000 and not f.read(),"final health")
        reconcile(previous,final["final"],[200])
    all_pulses = [p for t in trials for p in t["pulses"]]
    groups = {size:summarize([p for p in all_pulses if p["size_mib"]==size]) for size in SIZES}
    return dict(build=build,setup=setup,ceiling_mib=ceiling/MIB,trials=trials,by_size=groups,
                overall=summarize(all_pulses))


if __name__=="__main__":
    print(json.dumps(report(Path(sys.argv[1])),indent=2,sort_keys=True))
