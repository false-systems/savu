"""Replay the FIFO and both memory budgets against an instrumented Ahti run."""
from collections import Counter
import gzip
import json
from pathlib import Path
from statistics import median
import sys

from policy import ARMS, HEAVY, SMALL, LOGICAL, PHYSICAL, MIB, ORDER, decide

sys.path.insert(0, str(Path(__file__).resolve().parents[1]/"ahti-queue"))
from report import (ERROR, FIXED, SUCCESS, WINDOW, check, concurrency, count,
                    percentile, reconcile, summary, times)


def validate_probe(p, wall=None):
    check(len(p) == 16 and min(p) >= 0 and p[0] <= p[1], "invalid probe")
    check(p[2] <= 4 and p[4] == 0 and p[5] <= p[6] == 256*MIB, "server activity or limit")
    check(p[11] <= p[10] and 0 < p[12] <= p[13], "invalid memory sample")
    if wall is not None:
        check(p[1] <= wall <= p[0]+100_000_000, "stale decision sample")


def replay(row):
    arm, jobs, events = row["arm"], row["jobs"], row["events"]
    guarded = arm not in ("one", "two")
    live, released = {}, set()
    head = high = index = released_ns = 0
    last = row["start"]
    last_wall = row["baseline_wall"]
    recorded = {tuple(p) for p in row["probes"]}
    recorded.add(tuple(row["baseline_probe"]))
    discounted = []
    counters = Counter()
    ages = []
    idle = 0
    waiting_empty = False
    for at, kind, i, *args in events:
        check(guarded and last <= at <= row["finish"] and 0 <= i < len(jobs), "event clock")
        if waiting_empty:
            idle += at-last
        job = jobs[i]
        if kind == "released":
            pending, released_ns = args
            check(i in live and job["reply"][1] <= at and released_ns >= last_wall, "early release")
            last_wall = released_ns
            del live[i]
            released.add(i)
        else:
            while head < len(jobs) and jobs[head].get("expired", at+1) <= at:
                head += 1
            check(head == i and job["queued"] <= at < job["queued"]+45_000_000, "FIFO head")
            when, wall, probe, current, anon, amount = row["decisions"][index]
            index += 1
            check(last <= when <= at and 0 < anon <= current, "decision order or charge")
            validate_probe(probe, wall)
            check(last_wall <= wall and tuple(probe) in recorded, "unrecorded or out-of-order probe")
            last_wall = wall
            ages.append((wall-probe[0])/1e6)
            if arm in ("credit", "reuse") and not live:
                check(probe[0] >= released_ns, "pre-completion idle sample")
            size = job["rows"]
            sizes = [jobs[j]["rows"] for j in live]
            check(amount == decide(arm, size, sizes, row["baseline"], probe, anon), "wrong estimate")
            if kind == "pool":
                check(amount == 0 and not args, "unjustified pool deferral")
                counters["pool"] += 1
                pending = sum(live.values())
                if sum(LOGICAL[n] for n in sizes)+LOGICAL[size] <= probe[6]:
                    counters["probe_only"] += 1
            elif kind == "wait":
                pending, available = args
                check(0 <= available < amount, "unjustified physical wait")
                counters["wait"] += 1
            else:
                pending, = args
                check(kind == "admit" and amount > 0 and at <= job["dispatch"], "bad admit")
                if amount < PHYSICAL[size]:
                    check(not live and not probe[2] and not probe[5], "credit already in use")
                    discounted.append((i, current, amount))
                    # Approximate counterfactual at the client read, before the guard's own read.
                    if current + PHYSICAL[size] > row["window"][1]+WINDOW:
                        counters["tight"] += 1
                live[i] = amount
                high = max(high, len(live))
                head += 1
        check(pending == sum(live.values()), "outstanding bytes")
        waiting_empty = not live and kind in ("wait", "pool")
        last = at
    check(index == len(row["decisions"]) and not live, "incomplete event log")
    if guarded:
        check(released == {i for i,j in enumerate(jobs) if "reply" in j}, "missing permits")
    # Credit was granted with no live permits. Exclude calls with a later
    # dispatch before their reply from this per-call charge comparison.
    solo = []
    for i, current, amount in discounted:
        end = jobs[i]["reply"][1]
        if any(j.get("dispatch", end) < end for j in jobs[i+1:]):
            continue
        charges = [s[1] for s in row["trace"] if jobs[i]["dispatch"] <= s[0] <= end]
        if charges:
            solo.append((max(charges)-current-amount)/MIB)
    return dict(max_permits=high, waits=counters["wait"], pool_waits=counters["pool"],
                probe_only_waits=counters["probe_only"], idle_wait_s=idle/1e6,
                discounted=len(discounted), above_static=counters["tight"],
                solo_discounted=len(solo), solo_over=sum(x > 0 for x in solo),
                max_probe_age_ms=max(ages, default=None),
                credit_mib=sum(PHYSICAL[jobs[i]["rows"]]-amount for i,_,amount in discounted)/MIB)


def trial(row):
    arm, mix = row["arm"], row["mix"]
    before, after = row["before"], row["after"]
    mode, initial, allowance = row["window"]
    check(mode == "begin" and initial+allowance+WINDOW == 6<<30 and allowance > 0, "window")
    check(before["at"] <= row["start"] < row["finish"] <= after["at"], "trial clock")
    for j in row["jobs"]:
        expected = SMALL if mix == "mixed" and j["client"] % 2 else HEAVY
        check(j["rows"] == expected, "wrong SQL range")
    calls, codes, waits, latency = times(row)
    width = concurrency(calls)
    check(1 <= width <= 4 and width == {"one":1, "two":2}.get(arm, width), "concurrency")
    reconcile(before, after, codes)
    validate_probe(row["baseline_probe"], row["baseline_wall"])
    check(row["baseline"][0] == row["baseline_probe"][11] and row["baseline"][1] > 0
          and not row["baseline_probe"][2] and not row["baseline_probe"][5], "baseline")
    samples, probes = row["trace"], row["probes"]
    for p in probes:
        validate_probe(p)
    check(len(probes) > 1 and all(a[1] <= b[0] for a,b in zip(probes, probes[1:])), "probe order")
    check(probes[-1][1]-probes[0][0] >= (row["finish"]-row["start"])*1000-100_000_000,
          "probe coverage")
    gaps = [b[0]-a[0] for a,b in zip(samples,samples[1:])]
    check(len(gaps)>1 and min(gaps)>0 and samples[0][0] <= row["start"] and
          samples[-1][0] >= row["finish"] and all(min(s[1:])>0 for s in samples), "Linux samples")
    permits = replay(row)
    if arm not in ("one", "two"):
        check(width <= permits["max_permits"], "uncovered query")
    elapsed = (row["finish"]-row["start"])/1e6
    growth = max(0, max(s[1] for s in samples)-initial)
    ticks = after["ticks"]-before["ticks"]
    idle_ticks = after["idle"]-before["idle"]
    check(0 <= idle_ticks <= ticks and ticks > 0, "host CPU counters")
    result = dict(arm=arm, mix=mix, block=row["block"], seconds=elapsed,
                  success=codes.count(200), http_507=codes.count(507), http_429=codes.count(429),
                  expired=16-len(codes), qps=codes.count(200)/elapsed, concurrent=width,
                  cpu_s=(after["cpu_us"]-before["cpu_us"])/1e6,
                  host_busy_pct=100*(ticks-idle_ticks)/ticks,
                  peak_anon_mib=max(s[2] for s in samples)/MIB,
                  peak_pool_mib=max(p[5] for p in probes)/MIB,
                  peak_held_mib=max(p[11] for p in probes)/MIB,
                  growth_mib=growth/MIB, crossed=growth>WINDOW, max_gap_ms=max(gaps)/1000, **permits)
    return result, waits, latency


def summarize(rows, trials):
    result = summary(trials)
    metrics = [t[0] for t in trials]
    for key in ("discounted", "above_static", "solo_discounted", "solo_over",
                "credit_mib", "pool_waits", "probe_only_waits"):
        result[key] = sum(t[key] for t in metrics)
    result["max_pool_mib"] = max(t["peak_pool_mib"] for t in metrics)
    result["median_held_mib"] = median(t["peak_held_mib"] for t in metrics)
    for size, name in [(SMALL, "small"), (HEAVY, "heavy")]:
        jobs = [j for row in rows for j in row["jobs"] if j["rows"] == size]
        if jobs:
            waits = [(j.get("expired") or j["dispatch"])-j["queued"] for j in jobs]
            success = [j for j in jobs if j.get("reply", [0])[-1] == 200]
            latencies = [(j["reply"][1]-j["queued"])/1000 for j in success]
            result[name] = dict(success=len(success), requests=len(jobs),
                                p95_wait_ms=percentile(waits, 95)/1000,
                                p95_success_ms=percentile(latencies, 95))
    return result


def compare(results, a, b):
    pairs = list(zip(results[a], results[b], strict=True))

    def rate(arm, omit):
        kept = [r for r in results[arm] if r["block"] != omit]
        return sum(r["success"] for r in kept)/sum(r["seconds"] for r in kept)

    # Always omit a whole matched block. Positive means a returned more
    # correct answers per second than b in the remaining five blocks.
    sensitivity = [rate(a, omit)-rate(b, omit) for omit in range(1, len(ORDER)+1)]
    return dict(faster=sum(x["qps"] > y["qps"] for x,y in pairs),
                leave_one_out_qps_delta=sensitivity,
                fewer_errors=sum(x["success"] > y["success"] for x,y in pairs),
                less_idle=sum(x["idle_wait_s"] < y["idle_wait_s"] for x,y in pairs),
                lower_growth=sum(x["growth_mib"] < y["growth_mib"] for x,y in pairs))


def analyze(rows, final):
    schedule = []
    for block, arms in enumerate(ORDER, 1):
        for mix in (("heavy", "mixed") if block % 2 else ("mixed", "heavy")):
            for arm in (arms if mix == "heavy" else arms[::-1]):
                schedule.append((block, mix, arm))
    check([(r["block"],r["mix"],r["arm"]) for r in rows] == schedule, "schedule")
    check(final["ready"] and final["count"] == 1_000_000, "final health")
    fixed = {k:count(rows[0]["before"],k) for k in FIXED}
    previous = None
    results = []
    for row in rows:
        if previous:
            check(row["before"]["at"]-previous["at"] >= 15_000_000, "missing rest period")
            reconcile(previous, row["before"], [])
        else:
            check(count(row["before"], SUCCESS) == 3 and count(row["before"], ERROR) == 0, "warmup")
        for snap in (row["before"], row["after"]):
            check(all(count(snap,k) == v for k,v in fixed.items()), "storage drift")
        results.append(trial(row))
        previous = row["after"]
    reconcile(previous, final["final"], [200])
    panels = {}
    for mix in ("heavy", "mixed"):
        arms, metrics = {}, {}
        for arm in ARMS:
            subset = [(r,t) for r,t in zip(rows, results, strict=True)
                      if r["mix"] == mix and r["arm"] == arm]
            raw, validated = zip(*subset)
            arms[arm] = summarize(raw, validated)
            metrics[arm] = [t[0] for t in validated]
        paired = {f"{a}_vs_{b}":compare(metrics,a,b)
                  for a,b in [("reuse",x) for x in ARMS[:-1]] +
                             [("logical","original"), ("credit","original")]}
        panels[mix] = dict(arms=arms, paired=paired)
    return dict(fixed=fixed, panels=panels, trials=[r for r,_,_ in results])


def report(folder):
    build = json.loads((folder/"build.json").read_text())
    queue = json.loads((folder.parent/"ahti-queue/build.json").read_text())
    release = json.loads((folder.parent/"ahti-release/build.json").read_text())
    check(build["revision"] == queue["revision"] == release["revision"] and
          build["server"] == release["hashes"]["probes"] and build["guard"] == queue["guard"] and
          build["client"] == queue["client"] and build["limit"] == 6<<30 and not build["swap"],
          "incorrect host, guard, load client or cgroup")
    with gzip.open(folder/"trials.jsonl.gz","rt") as f:
        rows = list(map(json.loads, f))
    final = rows.pop()
    return dict(build=build, **analyze(rows, final))


if __name__ == "__main__":
    print(json.dumps(report(Path(sys.argv[1])), indent=2, sort_keys=True))
