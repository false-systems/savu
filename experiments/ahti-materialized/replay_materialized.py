"""Audit each append, observation and return before comparing the three policies."""
import json
from pathlib import Path
import sys
from unittest.mock import patch

from materialized import CEILING, CHUNK, FIRST_ID, INTERVAL, LOAD, MIB, ORDER, SECOND, SIZES, matches
import replay_writer as prior
from replay_writer import (SIDES, TOLERANCE, check, distribution, load, memory, permits, progress,
                           samples, split_events, verify_command)


def confirmation(points,length,finished,deadline,done):
    previous = None
    confirmed = False
    for point in points:
        check(len(point)==5 and min(point[1:])>=0 and finished<=point[0]<=done
              and (previous is None or point[0]>previous[0]) and not confirmed,"observation clock")
        confirmed = (point[0]<deadline and previous is not None
                     and point[0]-previous[0]>=INTERVAL
                     and matches(previous,length) and matches(point,length))
        previous = point
    return confirmed


def file_history(fill,drop,events):
    start,deadline,target,done = (fill[k] for k in ("at","deadline","target","done"))
    release,empty = verify_command(drop,"ram","release")
    writes,observations = fill["writes"],fill["observations"]
    check(len(writes)==len(observations) and len(writes)*CHUNK<=target,"append count")
    cursor,_,_,_,baseline = fill["baseline"]
    check(start<=cursor<=done<=release and deadline<=release and baseline==0,"empty baseline")
    confirmed_ms,return_ms = [],[]
    used = granted = waits = 0
    outstanding = None
    for at,end,op,ident in events:
        check(cursor<=at<=end,"writer clock")
        if op=="released":
            check(outstanding is not None and ident==outstanding,"unowned return")
            if len(confirmed_ms)==granted:
                check(end<=done and at<release,"confirmed return")
                return_ms.append((end-writes[used-1][3])/1000)
            else:
                check(at>=empty,"return without confirmation or cleanup")
            cursor = end
            outstanding = None
            continue
        check(outstanding is None and ident==FIRST_ID+used and used*CHUNK<target
              and at<deadline and end<=done,"writer order or deadline")
        cursor = end
        if op=="wait":
            waits += 1
            continue
        check(op=="admit","writer reply")
        outstanding = ident
        granted += 1
        if used==len(writes):
            check(done>=deadline,"unused grant")
            continue
        kind,action,a,b,length = writes[used]
        check((kind,action)==("ram","append") and end<=a<=b<=done and length==(used+1)*CHUNK,
              "uncovered append")
        points = observations[used]
        used += 1
        cursor = points[-1][0] if points else b
        if confirmation(points,length,b,deadline,done):
            confirmed_ms.append((cursor-b)/1000)
        else:
            check(done>=deadline and used==len(writes),"missing confirmation")
    check(outstanding is None and used==len(writes) and len(return_ms)==len(confirmed_ms),
          "writer coverage")
    complete = used*CHUNK==target
    check(complete or done>=deadline,"premature timeout")
    return dict(written_mib=used*CHUNK//MIB,complete=complete,
                by_deadline=complete and writes[-1][3]<=deadline,
                writer_waits=waits,granted=granted,confirmed_ms=confirmed_ms,return_ms=return_ms,
                missing_confirmation=used-len(confirmed_ms),unused=granted-used,
                first_chunk_ms=(writes[0][3]-start)/1000 if writes else None,
                last_chunk_ms=(writes[-1][3]-start)/1000 if writes else None)


def crossing_detail(row,fill,release,events,readings):
    """Keep enough timing evidence to distinguish writing from permit return."""
    start = fill["at"]
    over = [(a,b,v,source) for a,b,v,source in readings if start<=a and b<release and v>CEILING]
    if not over:
        return None
    first = over[0][1]
    result = dict(first_ms=(first-start)/1000,last_ms=(over[-1][1]-start)/1000,
                  driver=sum(s[3]=="driver" for s in over),server=sum(s[3]=="server" for s in over),
                  excess_kib=(max(s[2] for s in over)-CEILING)/1024)
    for i,write in enumerate(fill["writes"]):
        ident = FIRST_ID+i
        begin,grant = next((a,b) for a,b,op,k in events if op=="admit" and k==ident)
        send,returned = next((a,b) for a,b,op,k in events if op=="released" and k==ident)
        if not (grant<=over[0][0] and first<send):
            continue
        # The helper did not log its own successful observation. Keep the
        # driver's last pre-write reading distinct from the guard's decision.
        point = max(s for s in row["trace"] if s[0]<write[2])
        result.update(chunk=i+1,request_ms=(begin-start)/1000,grant_ms=(grant-start)/1000,
                      append_ms=(write[2]-start)/1000,sync_ms=(write[3]-start)/1000,
                      release_ms=(send-start)/1000,returned_ms=(returned-start)/1000,
                      before_ms=(point[0]-start)/1000,before_mib=point[1]/MIB,
                      before_shmem_mib=point[4]/MIB,after_shmem_mib=write[-1]/MIB,
                      confirmation_over=sum(s[1]>CEILING for s in fill["observations"][i]),
                      other_grants=sum(r[0]=="admit" and r[1]!=ident and grant<=b<=over[-1][1]
                                       for _,b,_,r in row["events"]))
        break
    return result


def trial(row,policy,sizes,cooperative=True):
    check(cooperative and row["policy"]==policy and row["kind"]=="materialized","trial order")
    a,b = verify_command(row["prime"],"ram","empty")
    verify_command(row["cleanup"],"ram","empty")
    check(row["idle"][0]<=a and b+SECOND<=row["before"]["at"],"initial file")
    regular,writer = split_events(row)
    with patch.object(load,"DURATION",LOAD), patch.object(load,"samples",lambda r:memory(r,CEILING)):
        t = load.trial(dict(row,events=regular))
    history = permits(regular)
    readings = samples(row)
    records = row["moves"]
    check(len(records)==2*len(sizes),"pulse count")
    pulses = []
    used = 0
    for i,size in enumerate(sizes):
        fill,drop = records[2*i:2*i+2]
        due = row["start"]+(3+7*i)*SECOND
        deadline = due+4*SECOND
        start = fill["at"]
        release,empty = verify_command(drop,"ram","release")
        stop = records[2*i+2]["at"] if i+1<len(sizes) else row["start"]+LOAD
        check(due<=start<due+SECOND and deadline<=release<deadline+SECOND
              and empty<stop-250_000,"pulse timing")
        check(fill["target"]==size*MIB and fill["deadline"]==deadline,"target")
        events = [e for e in writer if start<=e[0]<stop]
        used += len(events)
        data = file_history(fill,drop,events)
        # Compare an independent stream of samples with the actual file length
        # while no append is in progress. This stream does not trigger a return.
        reads = [s for s in row["trace"] if start<=s[0]<release]
        check(reads,"no file samples")
        writes = fill["writes"]
        stable = [s for s in reads if not writes or s[0]>=writes[-1][3]]
        after = [s for s in row["trace"] if empty+100_000<=s[0]<empty+200_000]
        check(after,"no cleanup samples")
        final = max((s[4] for s in stable),default=None)
        residual = max(s[4] for s in after)
        controlled = (final is not None and abs(final-data["written_mib"]*MIB)<=TOLERANCE
                      and residual<=TOLERANCE)
        sixth = writes[5][3] if len(writes)>=6 else None
        after_six = {name:sum(sixth<=a<release for a,b in history[0][j])
                     for j,name in enumerate(SIDES)} if sixth else None
        observed_peak = max((s[1] for group in fill["observations"] for s in group),default=0)
        metrics = progress(row,start,release,stop,history,readings)
        # Writer reservation attempts are serial. At any refusal the pending
        # balance can only belong to SQL or the mapping worker.
        last = next((e for e in reversed(row["events"])
                     if start<=e[0] and e[1]<release and e[3][1]>=FIRST_ID),None)
        if last and last[3][0]=="wait":
            _,_,pending,available = last[3]
            data["final_wait"] = dict(pending_mib=pending/MIB,available_mib=available/MIB,
                                      before_release_ms=(release-last[1])/1000)
        else:
            data["final_wait"] = None
        data["delayed_checks"] = sum(len(o)>2 for o in fill["observations"])
        data["deadline_mib"] = sum(w[3]<=deadline for w in writes)*CHUNK//MIB
        if metrics["crossed"]:
            data["crossing"] = crossing_detail(row,fill,release,events,readings)
        pulses.append(dict(size_mib=size,at_s=(start-row["start"])/SECOND,
                           controlled=controlled,final_shmem_mib=final/MIB if final is not None else None,
                           residual_mib=residual/MIB,after_six=after_six,
                           confirmation_peak_mib=observed_peak/MIB,**data,**metrics))
    check(used==len(writer),"stray writer event")
    return dict(policy=policy,pulses=pulses,sql=t["sql"]["completed"],chunks=t["worker"]["completed"],
                sql_gap_s=t["sql"]["gap_s"],worker_gap_s=t["worker"]["gap_s"],
                sql_wait_s=t["sql"]["observed_wait_s"],worker_wait_s=t["worker"]["observed_wait_s"],
                drain_s=t["drain_s"],correct=t["correct"],errors=t["errors"],
                all_chunks=len(row["jobs"][1]),left=t["sql"]["left"]+t["worker"]["left"],**t["memory"])


def report(folder):
    earlier = prior.report(folder.parent/"ahti-writer")
    held = earlier["cooperative"]
    with patch.object(prior,"trial",trial):
        current = prior.study(folder,True)
    check(all(current["build"][k]==v for k,v in held["build"].items() if k!="start_utc"),
          "changed binary, host layout or limit")
    records = [p for t in current["trials"] for p in t["pulses"]]
    baseline = [p for t in held["trials"] for p in t["pulses"]]
    extra = [a["written_mib"]-b["written_mib"] for a,b in zip(records,baseline,strict=True)]
    current["observations"] = dict(
        confirmation_ms=distribution(v for p in records for v in p["confirmed_ms"]),
        return_ms=distribution(v for p in records for v in p["return_ms"]),
        deadline_mib=sum(p["deadline_mib"] for p in records),
        delayed_checks=sum(p["delayed_checks"] for p in records),
        missing=sum(p["missing_confirmation"] for p in records),
        unused=sum(p["unused"] for p in records),
        peak_mib=max(p["confirmation_peak_mib"] for p in records),
        reached_six=sum(p["after_six"] is not None for p in records),
        grants_after_six={name:sum(p["after_six"][name] for p in records if p["after_six"])
                          for name in SIDES},
        more=sum(v>0 for v in extra),less=sum(v<0 for v in extra),extra_mib=sum(extra))
    def compact(study):
        return {key:study[key] for key in ("build","totals","ranges","overall","by_size")}
    return dict(ceiling_mib=CEILING/MIB,independent=compact(earlier["independent"]),
                held=compact(held),observed=current)


if __name__=="__main__":
    print(json.dumps(report(Path(sys.argv[1])),indent=2,sort_keys=True))
