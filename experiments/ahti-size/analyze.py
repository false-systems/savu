"""Reconcile both policies and replay selection of low-interference pairs."""
import gzip
import json
from pathlib import Path
from statistics import median
import sys
from unittest.mock import patch

from design import ATTEMPTS, HZ, MASKS, MAX_BUSY, background, schedule

sys.path.insert(0, str(Path(__file__).resolve().parents[1]/"ahti-reuse"))
import evaluate as prior
from evaluate import ERROR, FIXED, SUCCESS, check, count, reconcile
from policy import LOGICAL, MIB


def size_replay(row):
    """Replace only the physical permit checks in the earlier trial verifier."""
    jobs = row["jobs"]
    check(not row["decisions"], "size queue read guard decisions")
    live, released = set(), set()
    head = peak = waits = 0
    last = row["start"]
    for at, kind, i in row["events"]:
        check(last <= at <= row["finish"] and 0 <= i < len(jobs), "event clock")
        last = at
        job = jobs[i]
        if kind == "released":
            check(i in live and job["reply"][1] <= at, "early release")
            live.remove(i)
            released.add(i)
            continue
        while head < len(jobs) and jobs[head].get("expired", at+1) <= at:
            head += 1
        check(i == head and job["queued"] <= at < job["queued"]+45_000_000, "FIFO head")
        demand = sum(LOGICAL[jobs[j]["rows"]] for j in live) + LOGICAL[job["rows"]]
        if demand > 256*MIB:
            check(kind == "pool", "oversubscribed size budget")
            waits += 1
        else:
            check(kind == "admit" and at == job["dispatch"], "wrong size decision")
            head += 1
            live.add(i)
            peak = max(peak, len(live))
    check(not live and released == {i for i,j in enumerate(jobs) if "reply" in j}, "missing releases")
    return dict(max_permits=peak, waits=0, pool_waits=waits, probe_only_waits=0,
                idle_wait_s=0, discounted=0, above_static=0, solo_discounted=0,
                solo_over=0, max_probe_age_ms=None, credit_mib=0)


def assess(row):
    start, end = row["cpu"]
    a, b = row["quiet"]
    check(a["at"]+1_000_000 <= b["at"] <= start["at"] <= row["before"]["at"]
          <= row["after"]["at"] <= end["at"], "CPU sample coverage")
    for s in (a,b,start,end):
        check(s["threads"] >= 2 and len(s["ticks"]) == 3 and len(s["owned_us"]) == 2,
              "incomplete CPU record")
    for x,y in ((a,b),(start,end)):
        expected = HZ*(y["at"]-x["at"])/1e6
        for ticks1,ticks2,mask in zip(x["ticks"], y["ticks"], MASKS, strict=True):
            ticks, busy = [q-p for p,q in zip(ticks1,ticks2, strict=True)]
            check(abs(ticks/len(mask)-expected) <= .1*expected and 0 <= busy <= ticks, "CPU ticks")
        check(all(0 <= v-u <= (y["at"]-x["at"])*len(mask)*1.05
                  for u,v,mask in zip(x["owned_us"], y["owned_us"], MASKS[:2], strict=True)),
              "CPU usage")
    check(start["owned_us"][0] <= row["before"]["cpu_us"] <= row["after"]["cpu_us"]
          <= end["owned_us"][0], "service accounting")
    check(max(background(a,b)) <= MAX_BUSY, "busy preflight")
    competing = background(start, end)
    check(start["throttled"] <= end["throttled"], "throttle counters")
    if row["arm"] == "size":
        with patch.object(prior, "replay", size_replay):
            result = prior.trial(row)
    else:
        check(row["arm"] == "reuse", "unexpected policy")
        result = prior.trial(row)
    result[0].update(attempt=row["attempt"], competing_pct=competing,
                     driver_cpu_s=(end["owned_us"][1]-start["owned_us"][1])/1e6,
                     clean=max(competing) <= MAX_BUSY and start["throttled"] == end["throttled"])
    return result


def serial_timing(rows):
    """Partition serial burst time using checked HTTP intervals and permit events."""
    calls = gaps = elapsed = transitions = samples = grants = 0
    for r in rows:
        replies = [j["reply"] for j in r["jobs"] if "reply" in j]
        elapsed += r["finish"]-r["start"]
        calls += sum(end-start for start,end,_ in replies)
        for a,b in zip(replies, replies[1:]):
            check(a[1] <= b[0], "overlapping heavy requests")
            gaps += b[0]-a[1]
            transitions += 1
        if r["arm"] == "reuse":
            decisions = iter(r["decisions"])
            released = None
            for at,kind,*_ in r["events"]:
                if kind == "released":
                    released = at
                    continue
                when = next(decisions)[0]
                if kind == "admit" and released is not None:
                    samples += when-released
                    grants += at-when
                    released = None
    check(samples+grants <= gaps <= elapsed-calls, "serial timing")
    return dict(transitions=transitions, http_s=calls/1e6, between_calls_s=gaps/1e6,
                boundaries_s=(elapsed-calls-gaps)/1e6, release_to_decision_s=samples/1e6,
                decision_to_grant_s=grants/1e6)


def compare(pairs):
    arms = {}
    for arm in ("size", "reuse"):
        inputs, trials = zip(*(pair[arm] for pair in pairs))
        arm_stats = prior.summarize(inputs, trials)
        arm_stats["driver_cpu_s"] = sum(t[0]["driver_cpu_s"] for t in trials)
        arm_stats["max_competing_pct"] = max(max(t[0]["competing_pct"]) for t in trials)
        if inputs[0]["mix"] == "heavy":
            arm_stats["serial"] = serial_timing(inputs)
        arms[arm] = arm_stats
    deltas = []
    for pair in pairs:
        size, reuse = [pair[arm][1][0] for arm in ("size", "reuse")]
        deltas.append(dict(block=size["block"], attempt=size["attempt"], qps=size["qps"]-reuse["qps"],
                           growth_mib=size["growth_mib"]-reuse["growth_mib"]))
    return dict(arms=arms, size_minus_reuse=deltas,
                faster=sum(d["qps"] > 0 for d in deltas),
                lower_growth=sum(d["growth_mib"] < 0 for d in deltas),
                median_delta_qps=median(d["qps"] for d in deltas))


def analyze(rows, final):
    check(final["ready"] and final["count"] == 1_000_000, "final health")
    fixed = {k: count(rows[0]["before"],k) for k in FIXED}
    previous = None
    results = []
    kept = {"heavy":[], "mixed":[]}
    attempted = {"heavy":[], "mixed":[]}
    for block, mix, order in schedule():
        for attempt in range(1, ATTEMPTS+1):
            pair = {}
            for arm in order:
                check(len(results) < len(rows), "incomplete pair")
                r = rows[len(results)]
                check((r["block"],r["mix"],r["arm"],r["attempt"]) == (block,mix,arm,attempt),
                      "pair schedule")
                if previous:
                    check(r["quiet"][0]["at"]-previous["at"] >= 15_000_000, "rest interval")
                    reconcile(previous, r["before"], [])
                else:
                    check(count(r["before"], SUCCESS) == 3 and count(r["before"], ERROR) == 0, "warmup")
                for snap in (r["before"],r["after"]):
                    check(all(count(snap,k) == v for k,v in fixed.items()), "storage drift")
                t = assess(r)
                pair[arm] = r,t
                results.append(t[0])
                previous = r["after"]
            attempted[mix].append(pair)
            clean = all(t[0]["clean"] for _,t in pair.values())
            for _,t in pair.values():
                t[0]["included"] = clean
            if clean:
                kept[mix].append(pair)
                break
    check(len(results) == len(rows), "extra trials")
    reconcile(previous, final["final"], [200])
    first = {k: [p for p in v if p["size"][0]["attempt"] == 1] for k,v in attempted.items()}
    return dict(fixed=fixed, trials=results, panels={k:compare(v) for k,v in kept.items() if v},
                first_attempts={k:compare(v) for k,v in first.items()},
                all_attempts={k:compare(v) for k,v in attempted.items()})


def report(folder):
    build = json.loads((folder/"build.json").read_text())
    reference = json.loads((folder.parent/"ahti-reuse/build.json").read_text())
    check(all(build[k] == reference[k] for k in ("revision","server","client","guard","limit","swap")),
          "server, client, helper or cgroup change")
    cpu = json.loads((folder/"cpu.json").read_text())
    check(cpu == dict(hz=HZ, limit_pct=MAX_BUSY, masks=list(map(list,MASKS)),
                      siblings=[f"{i},{i+8}" for i in range(8)]), "CPU layout")
    with gzip.open(folder/"trials.jsonl.gz","rt") as f:
        rows = list(map(json.loads, f))
    final = rows.pop()
    return dict(build=build, cpu=cpu, **analyze(rows, final))


if __name__ == "__main__":
    print(json.dumps(report(Path(sys.argv[1])), indent=2, sort_keys=True))
