"""Recompute pressure transitions, admission and outcomes from recorded events."""
import gzip
import hashlib
import json
from pathlib import Path
from statistics import median
import sys

from plan import ARMS, CLIENTS, HORIZON, JOBS, MIB, ROWS, SCENARIOS, SWITCH, schedule

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent/"ahti-size"))
sys.path.insert(0, str(HERE.parent/"ahti-reuse"))
from design import HZ, MASKS, background
from evaluate import (ERROR, FIXED, SUCCESS, WINDOW, check, count, percentile,
                      reconcile, validate_probe)
from policy import PHYSICAL, decide


def movements(r):
    initial, next_size = SCENARIOS[r["case"]]
    amounts = [initial] if next_size is None else [initial, next_size]
    check([m[0] for m in r["moves"]] == amounts and r["unload"][0] == 0, "wrong pressure schedule")
    previous = 0
    for amount, start, end, before, after in [*r["moves"], r["unload"]]:
        check(start <= end and min(before,after)>0, "worker interval")
        check(abs(after-before-(amount-previous)*MIB) <= MIB, "worker anonymous memory")
        previous = amount
    check(r["trace"][0][0] <= r["moves"][0][1] <= r["moves"][0][2]
          <= r["loaded"][0] <= r["start"], "initial mapping")
    check(abs(r["loaded"][1]-r["window"][1]-initial*MIB) <= 16*MIB, "initial cgroup charge")
    check(r["trace"][-1][0] <= r["unload"][1] <= r["unload"][2] <= r["after"]["at"],
          "worker freed before drain")
    if next_size is not None:
        _, begin, end, *_ = r["moves"][1]
        check(r["start"]+SWITCH <= begin <= end <= r["finish"], "switch outside burst")


def permits(r):
    arm, jobs = r["arm"], r["jobs"]
    if arm == "size":
        check(not r["attempts"] and all(j["release"] is None and not j["released_ns"] for j in jobs),
              "physical reservation on size control")
        return 0, 0, 0
    head = waits = discounts = pool = 0
    last = r["start"]
    released_ns = 0
    last_wall = r["baseline_wall"]
    recorded = {tuple(p) for p in r["probes"]}
    recorded.add(tuple(r["baseline_probe"]))
    for i, begin, end, amount, telemetry, reply in r["attempts"]:
        check(i == head < JOBS and last <= begin <= end <= r["finish"]
              and begin < r["start"]+HORIZON, "attempt order")
        if arm == "reuse":
            probe, wall, anon = telemetry
            validate_probe(probe, wall)
            check(tuple(probe) in recorded and probe[0] >= released_ns and wall >= last_wall and anon>0,
                  "missing or pre-release probe")
            last_wall = wall
            expected = decide(arm, ROWS, [], r["baseline"], probe, anon)
        else:
            check(arm == "physical" and telemetry is None, "invalid fixed policy")
            expected = PHYSICAL[ROWS]
        check(amount == expected, "wrong physical estimate")
        last = end
        if not amount:
            check(reply == ["pool",i], "unexpected pool reply")
            pool += 1
        elif reply[0] == "wait":
            check(len(reply) == 4 and reply[:3] == ["wait",i,0] and 0 <= reply[3] < amount,
                  "unjustified refusal")
            waits += 1
        else:
            check(reply == ["admit",i,amount] and i < len(jobs), "invalid grant")
            j = jobs[i]
            check(end <= j["dispatch"] and j["release"] == ["released",i,0]
                  and j["released_ns"] >= last_wall, "missing release")
            released_ns = j["released_ns"]
            last_wall = released_ns
            discounts += amount < PHYSICAL[ROWS]
            last = j["done"]
            head += 1
    check(head == len(jobs) and r["attempts"], "uncovered query")
    return waits, discounts, pool


def trial(r):
    start, finish, jobs = r["start"], r["finish"], r["jobs"]
    before, after = r["before"], r["after"]
    kind, initial, allowance = r["window"]
    check(kind == "begin" and 0 < initial <= 3<<30 and initial+allowance+WINDOW == 6<<30, "budget")
    check(before["at"] <= r["trace"][0][0] <= start < finish <= r["trace"][-1][0] <= after["at"],
          "trace boundaries")
    movements(r)
    samples = r["trace"]
    gaps = [b[0]-a[0] for a,b in zip(samples,samples[1:])]
    check(len(gaps)>1 and min(gaps)>0 and all(min(s[1:])>0 for s in samples), "sample clock")
    validate_probe(r["baseline_probe"], r["baseline_wall"])
    check(r["baseline_probe"][11] == r["baseline"][0] and r["baseline"][1]>0, "wrong baseline")
    for p in r["probes"]:
        validate_probe(p)
    check(len(r["probes"])>1 and all(a[1]<=b[0] for a,b in zip(r["probes"], r["probes"][1:])),
          "probe sequence")
    check(len(jobs) <= JOBS and (len(jobs)==JOBS or finish >= start+HORIZON), "premature stop")
    last = start
    for i,j in enumerate(jobs):
        arrival = start if i < CLIENTS else jobs[i-CLIENTS]["done"]
        a,b,code = j["reply"]
        check(j["queued"] == arrival <= last <= j["dispatch"] <= a < b <= j["done"] <= finish,
              "client FIFO or reply clock")
        attempted = j["dispatch"] if r["arm"] == "size" else last
        check(attempted < start+HORIZON, "admission after deadline")
        last = j["done"]
    codes = [j["reply"][2] for j in jobs]
    reconcile(before,after,codes)
    waits, discounts, pool = permits(r)
    a,b = r["cpu"]
    check(a["at"] <= start < finish <= b["at"] and min(a["threads"],b["threads"])>=3,
          "CPU coverage")
    competition = max(background(a,b))
    growth = max(r["loaded"][1], max(s[1] for s in samples))-initial
    over = [s for s in samples if s[1] > initial+WINDOW]
    elapsed = (finish-start)/1e6
    # A reply during drain cannot enqueue another closed-loop request.
    cutoff = start + HORIZON
    queued = [start if i < CLIENTS else jobs[i-CLIENTS]["done"]
              for i in range(len(jobs), min(JOBS,len(jobs)+CLIENTS))
              if i < CLIENTS or jobs[i-CLIENTS]["done"] < cutoff]
    queue_ms = [(j["dispatch"]-j["queued"])/1000 for j in jobs]
    extra = {}
    if len(r["moves"]) == 2:
        _, moving, moved, *_ = r["moves"][1]
        since = [j for j in jobs if j["dispatch"] >= moving]
        post = [j for j in since if j["dispatch"] >= moved]
        denied = [t for t in r["attempts"] if t[1] >= moved and t[-1][0]=="wait"]
        waits_since = [t for t in r["attempts"] if t[1] >= moving and t[-1][0]=="wait"]
        extra = dict(switch_delay_ms=(moving-start-SWITCH)/1000, move_ms=(moved-moving)/1000,
                     before_switch=sum(j["dispatch"] < moving for j in jobs),
                     in_flight=sum(j["reply"][0] <= moving < j["reply"][1] for j in jobs),
                     after_switch=len(post), during_move=sum(moving <= j["dispatch"] < moved for j in jobs),
                     dispatch_from_start_ms=(since[0]["dispatch"]-moving)/1000 if since else None,
                     dispatch_from_end_ms=(since[0]["dispatch"]-moved)/1000 if since else None,
                     refusal_from_start_ms=(waits_since[0][2]-moving)/1000 if waits_since else None,
                     over_from_start_ms=(over[0][0]-moving)/1000 if over else None,
                     next_ms=(post[0]["dispatch"]-moved)/1000 if post else None,
                     next_wait_ms=(denied[0][2]-moved)/1000 if denied else None,
                     over_before=any(s[0]<moving for s in over))
    # A crossing is a sample over the experimental window, not a kernel limit event.
    return dict(block=r["block"], case=r["case"], arm=r["arm"], seconds=elapsed,
                correct=codes.count(200), errors=len(codes)-codes.count(200), unstarted=JOBS-len(jobs),
                queued=len(queued), unoffered=JOBS-len(jobs)-len(queued),
                oldest_pending_ms=(cutoff-min(queued))/1000 if queued else None,
                rate=codes.count(200)/elapsed, growth_mib=growth/MIB, crossed=growth>WINDOW,
                first_over_ms=(over[0][0]-start)/1000 if over else None,
                waits=waits, discounted=discounts, pool=pool, competing_pct=competition,
                throttles=b["throttled"]-a["throttled"], max_gap_ms=max(gaps)/1000,
                max_pool_mib=max(p[5] for p in r["probes"])/MIB, **extra), queue_ms


def summarize(group):
    trials = [t for t,_ in group]
    values = {key:sum(t[key] for t in trials) for key in
              ("seconds","correct","errors","unstarted","queued","unoffered","crossed","waits",
               "discounted","pool","throttles")}
    values.update(rate=values["correct"]/values["seconds"],
                  median_growth_mib=median(t["growth_mib"] for t in trials),
                  max_growth_mib=max(t["growth_mib"] for t in trials),
                  max_competing_pct=max(t["competing_pct"] for t in trials),
                  queue_p95_ms=percentile([w for _,ws in group for w in ws],95))
    return values


def report(folder):
    build = json.loads((folder/"build.json").read_text())
    reference = json.loads((folder.parent/"ahti-size/build.json").read_text())
    check(all(build[k] == reference[k] for k in ("revision","server","guard","client","limit","swap"))
          and build["worker"] == hashlib.sha256((HERE/"worker.py").read_bytes()).hexdigest()
          and build["masks"] == list(map(list,MASKS)) and build["hz"]==HZ, "build or CPU layout")
    with gzip.open(folder/"trials.jsonl.gz","rt") as f:
        rows = list(map(json.loads,f))
    final = rows.pop()
    check(final["ready"] and final["count"]==1_000_000, "final health")
    check([(r["block"],r["case"],r["arm"]) for r in rows] == list(schedule()), "schedule")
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
    panels = {case:{arm:summarize([t for t in results if t[0]["arm"]==arm and t[0]["case"]==case])
                    for arm in ARMS} for case in SCENARIOS}
    return dict(build=build, fixed=fixed, trials=[t for t,_ in results], panels=panels)


if __name__ == "__main__":
    print(json.dumps(report(Path(sys.argv[1])), indent=2, sort_keys=True))
