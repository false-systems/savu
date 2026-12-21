"""Audit the measured cache intervention and compare policies within fresh stores."""
import gzip
import hashlib
import json
from pathlib import Path
from statistics import mean, median
import sys
from unittest.mock import patch

from cache_plan import ARMS, HERE, LOAD, MIB, SECOND, SIZE, TOLERANCE, schedule
import replay_sustained as load
from replay_sustained import ERROR, FIXED, HZ, MASKS, SUCCESS, WINDOW, check, count, reconcile

METRICS = ("sql", "chunks", "shared_pct", "sql_max_wait_s", "chunk_max_wait_s")


def pilot(folder):
    """Report the failed control separately, without mixing designs."""
    drift = []
    with gzip.open(folder/"pilot.jsonl.gz","rt") as f:
        header = json.loads(next(f))
        worker = header["sources"]["worker.py"].encode()
        check(hashlib.sha256(worker).hexdigest()==header["build"]["worker"], "pilot worker")
        check(json.loads(next(f))["block"]==1, "pilot block")
        for policy,action in (("retry","keep"),("alternate","keep"),
                              ("alternate","drop"),("retry","drop")):
            row = json.loads(next(f))
            check(row["policy"]==policy and row["cache"]["action"][0]==action, "pilot order")
            with patch.object(load,"DURATION",LOAD):
                load.trial(row)
            active = [s[3] for s in row["trace"] if row["start"]<=s[0]<row["start"]+LOAD]
            drift.append(dict(policy=policy, action=action,
                              file_gain_mib=(row["cache"]["primed"][3]-row["cache"]["before"][3])/MIB,
                              max_file_loss_mib=(row["trace"][0][3]-min(active))/MIB))
        final = json.loads(next(f))
        check(final["ready"] and final["count"]==1_000_000 and not f.read(),"pilot health")
    return drift


def intervention(row, action):
    c = row["cache"]
    before,primed,loaded,empty = [c[k] for k in ("before","primed","loaded","empty")]
    initial = row["trace"][0]
    check(c["action"]==action and action in ("before","after"), "cache command")
    for event,name,size in [(c["prime"],"prime",SIZE),(c["drop"],"drop",0)]:
        check(event[0]==name and event[3]==size and event[1]<=event[2], "cache command")
    a,b = c["drop"][1:3]
    check(before[0]<=c["prime"][1]<=c["prime"][2]<=primed[0]<=row["before"]["at"]
          <=initial[0]<=loaded[0]<=row["start"] and primed[0]<=a and b+SECOND<=loaded[0]
          and row["after"]["at"]<=empty[0], "intervention timing")
    check(b<=row["before"]["at"] if action=="before" else initial[0]<=a, "baseline timing")
    check(all(len(s)==4 and min(s)>0 for s in [before,primed,loaded,empty]), "cache readings")
    # Keep deviations in the archive and in the unfiltered estimates.
    delta = SIZE if action=="after" else 0
    base = row["window"][1]
    samples = [s for s in row["trace"] if row["start"]<=s[0]<row["start"]+LOAD]
    check(samples,"no active charge samples")
    errors = dict(prime=abs(primed[3]-before[3]-SIZE),
                  baseline=abs(initial[3]-before[3]-delta),
                  loaded=abs(initial[3]-loaded[3]-delta),
                  active=max(abs(initial[3]-s[3]-delta) for s in samples),
                  cleanup=abs(empty[3]-before[3]))
    return dict(controlled=max(errors.values())<=TOLERANCE,
                file_errors_mib={k:v/MIB for k,v in errors.items()},
                file_gain_mib=(primed[3]-before[3])/MIB,
                initial_file_mib=initial[3]/MIB, initial_mib=base/MIB,
                initial_anon_mib=initial[2]/MIB,
                released_mib=(initial[3]-loaded[3])/MIB,
                median_release_mib=(initial[3]-median(s[3] for s in samples))/MIB,
                headroom_mib=(base+WINDOW-loaded[1])/MIB,
                peak_nonfile_growth_mib=max((s[1]-s[3])-(initial[1]-initial[3]) for s in samples)/MIB)


def trial(row, block, policy, action):
    check(row["policy"]==policy, "policy order")
    cache = intervention(row,action)
    with patch.object(load,"DURATION",LOAD):
        t = load.trial(row)
    m = t["memory"]
    check(t["errors"]==0, "SQL error in measured run")
    durations = [(end-start)/1000 for _,_,(start,end,code),done in row["jobs"][0]
                 if done<row["start"]+LOAD and code==200]
    return dict(block=block, policy=policy, action=action, **cache,
                sql=t["sql"]["completed"], chunks=t["worker"]["completed"],
                shared_pct=t["decisions"]["shared_pct"], correct=t["correct"], errors=t["errors"],
                sql_max_wait_s=t["sql"]["observed_wait_s"],
                chunk_max_wait_s=t["worker"]["observed_wait_s"],
                sql_gap_s=t["sql"]["gap_s"], chunk_gap_s=t["worker"]["gap_s"],
                sql_median_http_ms=median(durations) if durations else None,
                sql_wait_p95_ms=t["sql"]["wait_p95_ms"],
                chunk_wait_p95_ms=t["worker"]["wait_p95_ms"],
                refusals=t["decisions"]["refusals"], yields=t["decisions"]["yields"],
                bypasses=t["decisions"]["bypasses"],
                drain_s=t["drain_s"], left=t["sql"]["left"]+t["worker"]["left"],
                all_chunks=t["worker"]["completed"]+t["worker"]["drain_completions"],
                peak_mib=m["peak_mib"], crossed=m["crossed"], max_gap_ms=m["max_gap_ms"],
                max_probe_gap_ms=m["max_probe_gap_ms"], competing_pct=m["bins"][0]["competing_pct"])


def effects(rows, key):
    # Evaluate both orders of the two changes before averaging contributions.
    cells = {(r["policy"],r["action"]):r[key] for r in rows}
    check(len(rows)==4 and set(cells)==set(ARMS),"incomplete block")
    rb,ab,ra,aa = (cells[k] for k in ARMS)
    return dict(schedule_before=ab-rb, schedule_after=aa-ra,
                release_retry=ra-rb, release_alternate=aa-ab,
                interaction=(aa-ra)-(ab-rb), diagonal=aa-rb,
                schedule_average=((ab-rb)+(aa-ra))/2,
                release_average=((ra-rb)+(aa-ab))/2)


def summarize(rows):
    if not rows:
        return None
    cells = {}
    for policy,action in ARMS:
        group = [r for r in rows if (r["policy"],r["action"])==(policy,action)]
        cells[policy+"_"+action] = {k:mean(r[k] for r in group) for k in
            (*METRICS,"headroom_mib","median_release_mib","competing_pct","peak_nonfile_growth_mib")}
    blocks = sorted({r["block"] for r in rows})
    contrasts = {}
    for key in METRICS:
        values = [effects([r for r in rows if r["block"]==b],key) for b in blocks]
        contrasts[key] = {name:dict(mean=mean(v[name] for v in values),
                                    by_block=[v[name] for v in values]) for name in values[0]}
    totals = {}
    for action in ("before","after"):
        group = [r for r in rows if r["action"]==action]
        totals[action] = {k:sum(sum(r[k]) for r in group) for k in ("refusals","yields")}
    return dict(blocks=blocks,cells=cells,contrasts=contrasts,totals=totals)


def read_block(folder, block):
    build = json.loads((folder/f"{block}-build.json").read_text())
    reference = json.loads((folder.parent/"ahti-sustained/build.json").read_text())
    check(all(build[k]==reference[k] for k in ("revision","server","guard","client","limit","swap"))
          and build["worker"]==hashlib.sha256((HERE/"worker.py").read_bytes()).hexdigest()
          and reference["worker"]==hashlib.sha256((load.WORKER_DIR/"worker.py").read_bytes()).hexdigest()
          and build["masks"]==list(map(list,MASKS)) and build["hz"]==HZ, "build or CPU layout")
    rows = []
    with gzip.open(folder/f"{block}-trials.jsonl.gz","rt") as f:
        setup = json.loads(next(f))
        check(setup["block"]==block and setup["files"]>0
              and setup["initial"][0]+2*SECOND<=setup["cold"][0],"store preparation")
        previous = None
        for policy,action in schedule(block):
            row = json.loads(next(f))
            if previous:
                check(previous["cache"]["empty"][0]<=row["cache"]["before"][0],"trial overlap")
                reconcile(previous["after"],row["before"],[])
            else:
                check(setup["cold"][0]<=row["cache"]["before"][0]
                      and count(row["before"],SUCCESS)==3 and count(row["before"],ERROR)==0,"warmup")
                fixed = {k:count(row["before"],k) for k in FIXED}
            for snap in (row["before"],row["snapshot"],row["after"]):
                check(all(count(snap,k)==v for k,v in fixed.items()),"storage drift")
            rows.append(trial(row,block,policy,action))
            previous = row
        final = json.loads(next(f))
        check(final["ready"] and final["count"]==1_000_000 and not f.read(),"final health")
        reconcile(previous["after"],final["final"],[200])
    return dict(build=build,setup=setup,fixed=fixed,trials=rows)


def controlled_blocks(blocks):
    return [r for b in blocks if all(t["controlled"] for t in b["trials"]) for r in b["trials"]]


def report(folder):
    blocks = [read_block(folder,b) for b in range(1,5)]
    check(all(a["build"]["start_utc"]<b["build"]["start_utc"] for a,b in zip(blocks,blocks[1:])),
          "store order")
    rows = [r for b in blocks for r in b["trials"]]
    stable = controlled_blocks(blocks)
    return dict(pilot=pilot(folder),blocks=blocks,all_trials=summarize(rows),controlled_only=summarize(stable))


if __name__=="__main__":
    print(json.dumps(report(Path(sys.argv[1])),indent=2,sort_keys=True))
