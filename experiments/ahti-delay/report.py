"""Validate the paired SQL trace and summarize within-pair changes."""
import gzip
import json
from pathlib import Path
from statistics import median
import sys

DELAYS = (0, 1, 2, 5, 10, 15)
MIB = 1 << 20
FIXED = ("hot_records", "hot_bytes", "wal_bytes", "cold_files", "cold_bytes",
         'checkpoint_total{result="success"}')
ERRORS = ('query_errors_total{error_kind="memory_limit",interface="http_sql"}',
          'query_total{interface="http_sql",result="error"}',
          'query_memory_limit_total{interface="http_sql"}')
SUCCESS = 'query_total{interface="http_sql",result="success"}'
ACCEPTED = 'append_total{record_kind="occurrence",result="success"}'


def check(ok, reason):
    if not ok:
        raise ValueError(reason)


def snapshot(row, fixed, errors, successes=2):
    metrics = row["metrics"]
    check(all(metrics.get(k, 0) == errors for k in ERRORS) and metrics[SUCCESS] == successes,
          "unexpected query counters")
    check(metrics[ACCEPTED] == 1_000_000 and all(metrics[k] == v for k,v in fixed.items()),
          "storage changed")
    check(not any(row["events"][k] for k in ("max", "oom", "oom_kill")), "memory limit hit")
    check(0 < metrics["allocator_allocated_bytes"] <= metrics["allocator_resident_bytes"],
          "allocator readings missing")


def query(q):
    before, after = q["before"], q["after"]
    check(q["code"] == 507 and before[1] <= q["start"] < q["end"] <= after[0], "SQL outcome")
    check(all(len(s) == 8 and s[0] <= s[1] and min(s[2:6]) > 0
              for s in [before, *q["trace"], after]), "bad sample")
    inside = [s for s in q["trace"] if q["start"] <= s[0] <= s[1] <= q["end"]]
    check(len(inside) >= 2, "missing in-request samples")
    samples = [before, *inside, after]
    gaps = [b[0]-a[0] for a,b in zip(samples, samples[1:])]
    check(min(gaps) > 0 and after[6] >= before[6] and after[7] >= before[7], "invalid trace")
    return dict(start=before[3]/MIB, peak=max(s[3] for s in samples)/MIB,
                rss_peak=max(s[5] for s in samples)/MIB,
                current_peak=max(s[2] for s in samples)/MIB,
                minor=after[6]-before[6], major=after[7]-before[7],
                elapsed_ms=(q["end"]-q["start"])/1000,
                samples=len(inside), max_sample_gap_ms=max(gaps)/1000)


def pair(row, fixed, index, previous):
    a, b = row["first"], row["second"]
    base, mid, post, end = [row[k] for k in ("baseline", "between", "post", "settled")]
    for item, delta in ((base, 0), (mid, 1), (post, 2), (end, 2)):
        snapshot(item, fixed, 2*index+delta)
    gap = b["start"]-a["end"]
    check(0 <= gap-row["delay"]*1_000_000 < 250_000, "delay outside tolerance")
    check(previous < base["at"] <= a["before"][0] and
          a["after"][1] <= mid["at"] <= b["before"][0] and
          b["after"][1] <= post["at"] < end["at"], "overlapping measurements")
    check(15_000_000 <= end["at"]-b["end"] < 15_250_000, "settling time")
    first, second = query(a), query(b)
    result = dict(block=row["block"], delay=row["delay"], actual_ms=gap/1000,
                  baseline=first["start"], before_second=second["start"],
                  first_peak=first["peak"], second_peak=second["peak"],
                  first_growth=first["peak"]-first["start"],
                  second_growth=second["peak"]-second["start"],
                  peak_delta=second["peak"]-first["peak"],
                  rss_peak_delta=second["rss_peak"]-first["rss_peak"],
                  current_peak_delta=second["current_peak"]-first["current_peak"],
                  first_minor=first["minor"], second_minor=second["minor"],
                  major=first["major"]+second["major"],
                  first_ms=first["elapsed_ms"], second_ms=second["elapsed_ms"],
                  allocated_before_second=mid["metrics"]["allocator_allocated_bytes"]/MIB,
                  resident_before_second=mid["metrics"]["allocator_resident_bytes"]/MIB,
                  settled=end["anon"]/MIB, residual=end["anon"]/MIB-first["start"],
                  samples=first["samples"]+second["samples"],
                  max_sample_gap_ms=max(first["max_sample_gap_ms"],second["max_sample_gap_ms"]))
    return result


def summarize(rows):
    centers = {k:round(median(r[k] for r in rows), 3) for k in rows[0] if k not in ("block", "delay")}
    def bounds(key):
        values = [r[key] for r in rows]
        return [round(min(values), 3), round(max(values), 3)]
    return dict(n=len(rows), medians=centers, actual_ms=bounds("actual_ms"),
                peak_delta=bounds("peak_delta"), second_peak=bounds("second_peak"),
                before_second=bounds("before_second"),
                higher_cgroup_peak=sum(r["current_peak_delta"] > 0 for r in rows),
                higher_peak=sum(r["peak_delta"] > 0 for r in rows),
                fewer_minor=sum(r["second_minor"] < r["first_minor"] for r in rows),
                less_growth=sum(r["second_growth"] < r["first_growth"] for r in rows))


def report(folder):
    build = json.loads((folder/"build.json").read_text())
    reference = json.loads((folder.parent/"ahti-creep/build.json").read_text())
    check(all(build[k] == reference[k] for k in ("server","client","revision","limit","swap")),
          "different binary or cgroup limits")
    with gzip.open(folder/"pairs.jsonl.gz", "rt") as f:
        rows = list(map(json.loads, f))
    final = rows.pop()
    check(len(rows) == 36 and final["ready"] and final["count"] == 1_000_000, "incomplete run")
    fixed = {k:rows[0]["baseline"]["metrics"][k] for k in FIXED}
    previous = -1
    pairs = []
    for i, row in enumerate(rows):
        block, pos = divmod(i, 6)
        check(row["block"] == block+1 and row["delay"] == DELAYS[(block+(0,1,5,2,4,3)[pos])%6],
              "trial order")
        pairs.append(pair(row, fixed, i, previous))
        previous = row["second"]["end"] + 18_000_000 - 1
    check(final["final"]["at"] > previous, "premature health check")
    snapshot(final["final"], fixed, 72, successes=3)
    return dict(fixed=fixed, queries=72, major_faults=sum(r["major"] for r in pairs),
                samples=sum(r["samples"] for r in pairs),
                max_sample_gap_ms=max(r["max_sample_gap_ms"] for r in pairs),
                by_delay={str(d):summarize([r for r in pairs if r["delay"] == d]) for d in DELAYS},
                pairs=pairs)


if __name__ == "__main__":
    print(json.dumps(report(Path(sys.argv[1])), indent=2, sort_keys=True))
