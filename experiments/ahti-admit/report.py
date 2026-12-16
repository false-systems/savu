"""Replay Savu decisions and sampled Ahti charge for the dispatch experiment."""
import gzip
import json
from pathlib import Path
from statistics import median
import sys

MIB = 1 << 20
WINDOW = 384 * MIB
ARMS = ("immediate", "guard", "fixed", "lookup")
FIXED = ("hot_records", "hot_bytes", "wal_bytes", "cold_files", "cold_bytes",
         'checkpoint_total{result="success"}')
ERRORS = ('query_errors_total{error_kind="memory_limit",interface="http_sql"}',
          'query_total{interface="http_sql",result="error"}',
          'query_memory_limit_total{interface="http_sql"}')


def check(ok, reason):
    if not ok:
        raise ValueError(reason)


def check_snapshot(s, fixed, errors, successes):
    m = s["metrics"]
    check(all(m[k] == v for k,v in fixed.items()) and
          m['append_total{record_kind="occurrence",result="success"}'] == 1_000_000, "store changed")
    check(all(m.get(k, 0) == errors for k in ERRORS) and
          m['query_total{interface="http_sql",result="success"}'] == successes, "SQL counters")
    check(not any(s["events"][k] for k in ("oom", "oom_kill", "max")), "cgroup event")


def check_reading(s):
    check(len(s) == 5 and 0 <= s[0] <= s[1] and min(s[2:]) > 0, "invalid sample")


def query(q, policy, earliest):
    guarded = policy in ("lookup", "guard")
    request = (16 if policy == "lookup" else 368)*MIB
    trials = q["attempts"]
    check(bool(trials) == guarded, "missing or unexpected reservation")
    timeout = q.get("timeout", False)
    last = earliest
    for i, (sample, reply, at) in enumerate(trials):
        check_reading(sample)
        check(last <= sample[0] and sample[1] <= at, "attempt time")
        if i:
            check(sample[0]-last >= 99_000, "premature retry")
        last = at
        if timeout or i < len(trials)-1:
            check(reply[:2] == ["wait", request] and 0 <= reply[2] < request, "unjustified refusal")
        else:
            check(reply == ["admit", request, request], "missing pending bytes")
    if timeout:
        check(guarded and last-trials[0][0][0] >= 24_990_000 and "code" not in q, "invalid timeout")
        return None
    check(q["code"] == (200 if policy == "lookup" else 507), "SQL outcome")
    check(q["release"] == (["released", 0] if guarded else None), "unreleased permit")
    before, after = q["before"], q["after"]
    check(last <= before[0] <= before[1] <= q["start"] < q["end"] <= after[0] <= after[1]
          <= q["released_at"], "request outside permit")
    for s in [before, *q["trace"], after]:
        check_reading(s)
    inside = [s for s in q["trace"] if q["start"] <= s[0] and s[1] <= q["end"]]
    if policy != "lookup":
        check(len(inside) >= 2, "missing heavy-query samples")
    samples = [before, *inside, after]
    gaps = [b[0]-a[0] for a,b in zip(samples,samples[1:])]
    check(min(gaps) > 0, "unordered samples")
    current = max(s[2] for s in samples)
    return dict(anon=max(s[3] for s in samples)/MIB, current=current/MIB,
                start_anon=before[3]/MIB, start_current=before[2]/MIB,
                growth=(current-before[2])/MIB, over_estimate=current-before[2] > request,
                sample_gap_ms=max(gaps)/1000, samples=len(inside))


def trial(row, prev, fixed, errors, successes):
    arm = row["arm"]
    a, b = row["first"], row["second"]
    base, response, post, settled = (row[k] for k in ("baseline", "response", "post", "settled"))
    mode, origin, allowance = row["window"]
    check(mode == "begin" and origin+WINDOW+allowance == 6<<30 and allowance > 0, "policy window")
    check(prev <= base["at"], "missing recovery period")
    check_snapshot(base, fixed, errors, successes)
    first = query(a, "guard", base["at"])
    check(first is not None and a["released_at"] <= response["at"], "first query incomplete")
    errors += 1
    check_snapshot(response, fixed, errors, successes)
    second = query(b, arm, response["at"])
    if second is not None:
        check(b["released_at"] <= post["at"], "early post-query sample")
        if arm == "lookup":
            successes += 1
        else:
            errors += 1
    check_snapshot(post, fixed, errors, successes)
    check_snapshot(settled, fixed, errors, successes)
    end = b.get("end", post["at"])
    check(post["at"] < settled["at"] and 15_000_000 <= settled["at"]-end < 16_000_000,
          "settling time")
    delay = (b.get("start", end)-a["end"])/1e6
    if arm == "fixed":
        check(15 <= delay < 16, "fixed wait")
    charges = [first["current"], response["current"]/MIB, post["current"]/MIB]
    charges.extend(s[2]/MIB for s,_,_ in b["attempts"])
    if second:
        charges.append(second["current"])
    peak_growth = max(charges)-origin/MIB
    result = dict(block=row["block"], arm=arm, origin=origin/MIB, first=first, second=second,
                  delay_s=delay, wait_decisions=sum(r[0]=="wait" for _,r,_ in b["attempts"]),
                  peak_growth=peak_growth, crossed=peak_growth>384, timeout=second is None)
    if second:
        result.update(anon_delta=second["anon"]-first["anon"],
                      current_delta=second["current"]-first["current"],
                      growth_from_origin=second["current"]-origin/MIB,
                      second_elapsed_ms=(b["end"]-b["start"])/1000)
    return result, end+18_000_000, errors, successes


def summary(rows):
    completed = [r for r in rows if r["second"] is not None]
    result = dict(n=len(rows), timeouts=len(rows)-len(completed), crossed=sum(r["crossed"] for r in rows),
                  worst_growth=max(r["peak_growth"] for r in rows),
                  waited=sum(r["wait_decisions"]>0 for r in rows),
                  first_over_estimate=sum(r["first"]["over_estimate"] for r in rows),
                  second_over_estimate=sum(r["second"]["over_estimate"] for r in completed))
    if completed:
        result.update(median={k:median(r[k] for r in completed) for k in
                             ("delay_s", "anon_delta", "current_delta", "growth_from_origin",
                              "peak_growth", "second_elapsed_ms")},
                      delay_range=[fn(r["delay_s"] for r in completed) for fn in (min,max)],
                      second={k:median(r["second"][k] for r in completed)
                              for k in ("start_anon", "anon", "growth")})
    return result


def report(folder):
    build = json.loads((folder/"build.json").read_text())
    reference = json.loads((folder.parent/"ahti-delay/build.json").read_text())
    check(all(build[k] == reference[k] for k in ("server","client","revision","limit","swap"))
          and build["limit"] == 6<<30 and build["swap"] == 0, "build or limits")
    with gzip.open(folder/"trials.jsonl.gz", "rt") as f:
        rows = list(map(json.loads, f))
    final = rows.pop()
    check(len(rows) == 32 and final["ready"] and final["count"] == 1_000_000, "incomplete run")
    fixed = {k:rows[0]["baseline"]["metrics"][k] for k in FIXED}
    results = []
    prev, errors, successes = 0, 0, 2
    for i, row in enumerate(rows):
        block, pos = divmod(i, 4)
        check(row["block"] == block+1 and row["arm"] == ARMS[(block+(0,1,3,2)[pos])%4], "order")
        result, prev, errors, successes = trial(row, prev, fixed, errors, successes)
        results.append(result)
    check(final["final"]["at"] >= prev, "final timing")
    check_snapshot(final["final"], fixed, errors, successes+1)
    groups = {arm:[r for r in results if r["arm"] == arm] for arm in ARMS}
    comparisons = {}
    for control in ("immediate", "fixed"):
        matched = [(g,c) for g,c in zip(groups["guard"],groups[control],strict=True) if g["second"]]
        if matched:
            comparisons[control] = dict(n=len(matched),
                lower_pair_growth=sum(g["peak_growth"] < c["peak_growth"] for g,c in matched),
                lower_second_anon=sum(g["second"]["anon"] < c["second"]["anon"] for g,c in matched),
                faster_dispatch=sum(g["delay_s"] < c["delay_s"] for g,c in matched),
                paired_medians={k:median(g[k]-c[k] for g,c in matched) for k in ("peak_growth","delay_s")})
    return dict(build=build, fixed=fixed, refusals=errors, lookups=successes-2,
                arms={k:summary(v) for k,v in groups.items()}, guard_vs=comparisons, trials=results)


if __name__ == "__main__":
    print(json.dumps(report(Path(sys.argv[1])), indent=2, sort_keys=True))
