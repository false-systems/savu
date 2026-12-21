"""Audit all three permit holders, reconstruct writer progress, and pair the prior run."""
from bisect import bisect_left, bisect_right
import gzip
import hashlib
import json
from pathlib import Path
from statistics import median
import sys
from unittest.mock import patch

from writer_plan import CEILING, CHUNK, FIRST_ID, HERE, LOAD, MIB, ORDER, SECOND, SIZE, SIZES, TOLERANCE
from replay_margin import crossing, samples
from replay_refill import (ERROR, FIXED, HZ, MASKS, SIDES, SUCCESS, calibration, check, count,
                           distribution, load, memory, permits, phase, reconcile, verify_command)


def fixed_ceiling(setup):
    _,end = verify_command(setup["prime"],"ram","prime")
    begin,_ = verify_command(setup["cleanup"],"ram","drop")
    idle,full = setup["idle"],setup["full"]
    check(setup["files"]>0 and idle[0]<=setup["prime"][2] and
          end+SECOND<=full[0]<=begin and abs(full[4]-idle[4]-SIZE)<=TOLERANCE,
          "calibration timing or charge")
    name,base,allowance = setup["window"]
    check(name=="begin" and base>0 and abs(base-full[1])<=16*MIB
          and allowance+CEILING==6<<30,"fixed ceiling")
    return CEILING


def split_events(row):
    # Check every raw balance before projecting the two original queues.
    live = {}
    regular,writer = [],[]
    last = row["start"]
    for at,end,amount,reply in row["events"]:
        op,side,*args = reply
        check(last<=at<=end<=row["drained"] and side>=0,"guard clock")
        last = end
        if op=="yield":
            check(side<FIRST_ID and not args,"writer yield")
        else:
            if op=="released":
                check(side in live and amount==0,"unowned release")
                del live[side]
            else:
                check(side not in live and amount>0 and (side<FIRST_ID or amount==CHUNK),
                      "duplicate or wrong grant size")
                if op=="admit":
                    live[side] = amount
                else:
                    check(op=="wait" and len(args)==2 and 0<=args[1]<amount,"bad refusal")
            check(args and args[0]==sum(live.values()),"shared balance")
        if side>=FIRST_ID:
            writer.append((at,end,op,side))
        else:
            # Remove only the already verified file balance for two-queue replay.
            if args:
                args[0] -= sum(v for i,v in live.items() if i>=FIRST_ID)
            regular.append([at,end,amount,[op,side,*args]])
    check(not live,"outstanding permit")
    return regular,writer


def file_history(fill,drop,events):
    start,deadline,target = fill["at"],fill["deadline"],fill["target"]
    release,empty = verify_command(drop,"ram","release")
    writes = fill["writes"]
    cursor = start
    granted = released = waits = 0
    for at,end,op,side in events:
        if op=="released":
            check(at>=empty and side==FIRST_ID+released and released<granted,"early or wrong release")
            released += 1
            continue
        check(cursor<=at<deadline and end<=fill["done"] and side==FIRST_ID+granted
              and granted*CHUNK<target and not released,"writer order or deadline")
        if op=="wait":
            waits += 1
            cursor = end
            continue
        check(op=="admit","writer reply")
        granted += 1
        if granted>len(writes):
            check(granted==len(writes)+1 and fill["done"]>=deadline,"unused grant")
            cursor = end
            continue
        kind,action,a,b,length = writes[granted-1]
        check((kind,action)==("ram","append") and end<=a<=b<=fill["done"] and
              length==granted*CHUNK,"append without coverage")
        cursor = b
    written = len(writes)*CHUNK
    check(released==granted and granted>=len(writes) and written<=target,"writer coverage")
    check(start<=fill["done"]<=release and deadline<=release and
          (written==target or fill["done"]>=deadline),"premature timeout")
    return dict(written_mib=written//MIB,complete=written==target,
                by_deadline=written==target and writes[-1][3]<=deadline,
                writer_waits=waits,granted=granted,
                first_chunk_ms=(writes[0][3]-start)/1000 if writes else None,
                last_chunk_ms=(writes[-1][3]-start)/1000 if writes else None)


def progress(row,start,release,stop,history,readings):
    grants,waiting,overlap = history
    pressure = phase(start,release,grants,waiting,overlap)
    recovery = phase(release,stop,grants,waiting,overlap)
    peak = crossing(readings,start,release,CEILING,grants)
    return dict(peak_mib=peak["peak_mib"],crossed=peak["first"] is not None,
                resume_ms=recovery["first_shared_ms"],refusals=pressure["refusals"],
                **{name:dict(new_grants=pressure[name]["grants"],
                             completions=sum(start<=job[-1]<release for job in row["jobs"][i]),
                             late_completions=sum(release-2*SECOND<=job[-1]<release for job in row["jobs"][i]),
                             next_grant_ms=recovery[name]["first_grant_ms"])
                   for i,name in enumerate(SIDES)})


def permits_to_fit(available,amount,held):
    """Minimum completed writer grants to subtract at this exact observation."""
    check(0<=available<amount and held%CHUNK==0,"refusal arithmetic")
    # At zero the guard has clipped the deficit. Adding permits back to
    # zero could invent headroom, so leave that decision unresolved.
    if not available:
        return None
    needed = (amount-available+CHUNK-1)//CHUNK
    return needed if needed*CHUNK<=held else None


def audit(row,times,fill,release):
    trace = row["trace"]
    writes = fill["writes"]
    # Bound an append by the nearest readings on either side. Discard
    # comparisons whose samples may include a neighbouring file operation.
    isolated = matched = below = 0
    losses = []
    for i,(_,_,start,end,_) in enumerate(writes):
        before = trace[bisect_left(times,start)-1]
        after = trace[bisect_right(times,end)]
        prior = writes[i-1][3] if i else row["start"]
        following = writes[i+1][2] if i+1<len(writes) else release
        if before[0]<=prior or after[0]>=following:
            continue
        isolated += 1
        if after[4]-before[4]==CHUNK:
            matched += 1
            delta = after[1]-before[1]
            below += delta<CHUNK
            if delta<0:
                losses.append(dict(chunk=i+1,current_delta_mib=delta/MIB,
                                   anon_delta_mib=(after[2]-before[2])/MIB))

    sides = (*SIDES,"writer")
    results = {name:dict(waits=0,zero=0,verified=0,min_permits=None,
                         admits=0,yields=0,max_wait_available_mib=None) for name in sides}
    recent = []
    example = None
    if writes:
        _,_,_,done,length = writes[-1]
        for a,b,amount,reply in row["events"]:
            if a<done or b>=release:
                continue
            name = sides[min(reply[1],FIRST_ID)]
            counts = results[name]
            if reply[0]!="wait":
                if reply[0] in ("admit","yield"):
                    counts[reply[0]+"s"] += 1
                recent.clear()
                continue
            _,_,pending,available = reply
            counts["max_wait_available_mib"] = max(counts["max_wait_available_mib"] or 0,available/MIB)
            counts["waits"] += 1
            counts["zero"] += available==0
            check(pending>=length,"missing completed promises")
            needed = permits_to_fit(available,amount,length)
            left,right = bisect_left(times,a)-1,bisect_right(times,b)
            if (needed is None or times[left]<done or times[right]>=release or
                    any(s[4]!=length for s in trace[left:right+1])):
                recent.clear()
                continue
            counts["verified"] += 1
            counts["min_permits"] = min(counts["min_permits"] or needed,needed)
            # Locate a concrete sequence for the report. Require three consecutive
            # refusals with equal headroom and no other pending reservations.
            if pending!=length or (recent and recent[-1][-1]!=available):
                recent.clear()
            if pending==length:
                recent.append((name,a,b,amount,available))
                recent = recent[-3:]
                if len({v[0] for v in recent})==3:
                    example = dict(start_us=recent[0][1],end_us=b,span_ms=(b-recent[0][1])/1000,
                                   pending_mib=pending/MIB,available_mib=available/MIB,
                                   requests_mib={v[0]:v[3]/MIB for v in recent})
    return dict(decisions=results,example=example,isolated=isolated,matched=matched,
                below_chunk=below,losses=losses)


def summarize_audit(trials):
    records = [(i,j,p) for i,t in enumerate(trials,1) for j,p in enumerate(t["pulses"],1)]
    examples = [dict(trial=i,refill=j,**p["audit"]["example"]) for i,j,p in records
                if p["audit"]["example"]]
    result = {}
    for name in (*SIDES,"writer"):
        counts = [p["audit"]["decisions"][name] for _,_,p in records]
        result[name] = dict(waits=sum(c["waits"] for c in counts),
                            zero=sum(c["zero"] for c in counts),
                            verified=sum(c["verified"] for c in counts),
                            refills=sum(c["verified"]>0 for c in counts),
                            with_waits=sum(c["waits"]>0 for c in counts))
    stalled = {}
    for policy in ("alternate","retry"):
        six = [p["audit"]["decisions"] for t in trials if t["policy"]==policy
               for p in t["pulses"] if p["written_mib"]==6*CHUNK//MIB]
        stalled[policy] = dict(n=len(six),sql_waits=sum(d["sql"]["waits"] for d in six),
            worker_yields=sum(d["worker"]["yields"] for d in six),
            worker_waits=sum(d["worker"]["waits"] for d in six),
            new_grants=sum(d[name]["admits"] for d in six for name in SIDES),
            max_sql_wait_available_mib=max((d["sql"]["max_wait_available_mib"] for d in six
                                           if d["sql"]["waits"]),default=None))
    return dict(refusals=result,after_six_chunks=stalled,last_example=examples[-1] if examples else None,
                appends=sum(p["written_mib"]*MIB//CHUNK for _,_,p in records),
                isolated=sum(p["audit"]["isolated"] for _,_,p in records),
                matched=sum(p["audit"]["matched"] for _,_,p in records),
                below_chunk=sum(p["audit"]["below_chunk"] for _,_,p in records),
                losses=[dict(trial=i,refill=j,**loss) for i,j,p in records for loss in p["audit"]["losses"]])


def trial(row,policy,sizes,cooperative=True):
    check(row["policy"]==policy and row["kind"]==("writer" if cooperative else "sweep"),"trial order")
    a,b = verify_command(row["prime"],"ram","empty")
    verify_command(row["cleanup"],"ram","empty")
    check(row["idle"][0]<=a and b+SECOND<=row["before"]["at"],"initial file")
    regular,writer = split_events(row)
    with patch.object(load,"DURATION",LOAD), patch.object(load,"samples",lambda r:memory(r,CEILING)):
        t = load.trial(dict(row,events=regular))
    history = permits(regular)
    readings = samples(row)
    times = [s[0] for s in row["trace"]]
    records = row["moves"]
    check(len(records)==2*len(sizes),"pulse count")
    pulses = []
    used = 0
    for i,size in enumerate(sizes):
        fill,drop = records[2*i:2*i+2]
        due = row["start"]+(3+7*i)*SECOND
        deadline = due+4*SECOND
        start = fill["at"] if cooperative else fill[2]
        release,empty = verify_command(drop,"ram","release")
        stop = row["start"]+LOAD
        if i+1<len(sizes):
            nxt = records[2*i+2]
            stop = nxt["at"] if cooperative else nxt[2]
        check(due<=start<due+SECOND and deadline<=release<deadline+SECOND
              and empty<stop-250_000,"pulse timing")
        if cooperative:
            check(fill["target"]==size*MIB and fill["deadline"]==deadline,"target")
            events = [e for e in writer if start<=e[0]<stop]
            used += len(events)
            data = file_history(fill,drop,events)
            data["audit"] = audit(row,times,fill,release)
        else:
            check(fill[:2]==["ram",str(size)] and fill[-1]==size*MIB and start<=fill[3]<release,
                  "comparison size")
            data = dict(written_mib=size,complete=True,by_deadline=fill[3]<=deadline)
        # Compare observed shmem with the file length 250 ms before truncation.
        cutoff = release-250_000
        expected = (sum(w[3]<=cutoff for w in fill["writes"])*CHUNK if cooperative else size*MIB)
        def shmem(at):
            values = [s[4] for s in row["trace"] if at<=s[0]<at+100_000]
            check(values,"shmem samples")
            return median(values)
        base = shmem(start-150_000)
        delta = shmem(cutoff)-base
        residual = shmem(empty+100_000)-base
        if cooperative:
            # One second before truncation, what was already charged and
            # how much was still promised? Reconstruct from actual replies.
            mark = release-SECOND
            sample = max((s for s in row["trace"] if s[0]<=mark),key=lambda s:s[0])
            promised = sum(CHUNK for _,end,op,_ in events if op=="admit" and end<=sample[0])
            others = sum(load.AMOUNTS[k] for k,side in enumerate(history[0])
                         if any(a<=sample[0]<b for a,b in side))
            waits = [reply for _,end,_,reply in row["events"]
                     if mark<=end<release and reply[0]=="wait" and reply[1]>=FIRST_ID]
            data["before_release"] = dict(room_mib=(CEILING-sample[1])/MIB,
                file_mib=(sample[4]-base)/MIB,writer_pending_mib=promised//MIB,
                other_pending_mib=others//MIB,
                writer_waits_last_second=len(waits),
                last_wait_pending_mib=waits[-1][2]/MIB if waits else None,
                last_wait_available_mib=waits[-1][3]/MIB if waits else None)
        pulses.append(dict(size_mib=size,shmem_mib=delta/MIB,residual_mib=residual/MIB,
                           controlled=max(abs(delta-expected),abs(residual))<=TOLERANCE,
                           at_s=(start-row["start"])/SECOND,**data,
                           **progress(row,start,release,stop,history,readings)))
    check(used==len(writer),"stray writer event")
    return dict(policy=policy,pulses=pulses,sql=t["sql"]["completed"],chunks=t["worker"]["completed"],
                sql_gap_s=t["sql"]["gap_s"],worker_gap_s=t["worker"]["gap_s"],
                sql_wait_s=t["sql"]["observed_wait_s"],worker_wait_s=t["worker"]["observed_wait_s"],
                drain_s=t["drain_s"],correct=t["correct"],errors=t["errors"],
                all_chunks=len(row["jobs"][1]),left=t["sql"]["left"]+t["worker"]["left"],**t["memory"])


def summarize(pulses):
    return dict(n=len(pulses),controlled=sum(p["controlled"] for p in pulses),
                crossed=sum(p["crossed"] for p in pulses),
                complete=sum(p["complete"] for p in pulses),
                by_deadline=sum(p["by_deadline"] for p in pulses),
                requested_mib=sum(p["size_mib"] for p in pulses),
                written_mib=sum(p["written_mib"] for p in pulses),
                no_progress=sum(not p["written_mib"] for p in pulses),
                quiet_end=sum(not any(p[k]["late_completions"] for k in SIDES) for p in pulses),
                written=distribution(p["written_mib"] for p in pulses),
                peak=distribution(p["peak_mib"] for p in pulses),
                resume_ms=distribution(p["resume_ms"] for p in pulses),
                **{name:dict(no_grants=sum(not p[name]["new_grants"] for p in pulses),
                             no_completions=sum(not p[name]["completions"] for p in pulses),
                             quiet_end=sum(not p[name]["late_completions"] for p in pulses),
                             next_grant_ms=distribution(p[name]["next_grant_ms"] for p in pulses),
                             completions=sum(p[name]["completions"] for p in pulses))
                   for name in SIDES})


def study(folder,cooperative):
    build = json.loads((folder/"build.json").read_text())
    root = HERE if cooperative else HERE.parent/"ahti-margin"
    check(build["worker"]==hashlib.sha256((root/"worker.py").read_bytes()).hexdigest()
          and build["masks"]==list(map(list,MASKS)) and build["hz"]==HZ
          and build["limit"]==6<<30 and not build["swap"],"worker or service layout")
    trials = []
    with gzip.open(folder/"trials.jsonl.gz","rt") as f:
        setup = json.loads(next(f))
        check((fixed_ceiling if cooperative else calibration)(setup)==CEILING,"comparison ceiling")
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
            trials.append(trial(row,policy,sizes,cooperative))
            previous = row["after"]
        final = json.loads(next(f))
        check(final["ready"] and final["count"]==1_000_000 and not f.read(),"final health")
        reconcile(previous,final["final"],[200])
    pulses = [p for t in trials for p in t["pulses"]]
    groups = {s:summarize([p for p in pulses if p["size_mib"]==s]) for s in SIZES}
    return dict(build=build,trials=trials,by_size=groups,overall=summarize(pulses),
                totals={k:sum(t[k] for t in trials) for k in
                        ("sql","chunks","correct","all_chunks","errors","left","crossed")},
                ranges={k:distribution(t[k] for t in trials) for k in
                        ("sql_gap_s","worker_gap_s","sql_wait_s","worker_wait_s","peak_mib",
                         "drain_s","max_gap_ms","max_probe_gap_ms","competing_pct")})


def report(folder):
    prior = study(folder.parent/"ahti-margin",False)
    writer = study(folder,True)
    check(all(prior["build"][k]==writer["build"][k] for k in ("revision","server","client","linux")),
          "comparison binaries")
    writer["audit"] = summarize_audit(writer["trials"])
    return dict(ceiling_mib=CEILING/MIB,independent=prior,cooperative=writer)


if __name__=="__main__":
    print(json.dumps(report(Path(sys.argv[1])),indent=2,sort_keys=True))
