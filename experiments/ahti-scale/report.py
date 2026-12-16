"""Replay the captured client timings against Ahti and cgroup counters."""
from collections import Counter
import gzip
import json
from pathlib import Path
import sys

TARGETS = (1_000_000, 10_000_000, 100_000_000)
ACCEPTED = 'append_total{record_kind="occurrence",result="success"}'


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def latency(values):
    values = sorted(values)
    result = {"n": len(values)}
    if values:
        result["max_ms"] = values[-1]/1000
        for p in (50, 95, 99):
            if len(values)*(100-p) >= 100:
                result[f"p{p}_ms"] = values[(p*len(values)-1)//100]/1000
    return result


def responses(rows):
    return dict(status=dict(sorted(Counter(str(row[2]) for row in rows).items())),
                success=latency(d for _, d, s in rows if s == 200),
                failed=latency(d for _, d, s in rows if s != 200))


def change(first, last, key):
    return last["metrics"].get(key, 0) - first["metrics"].get(key, 0)


def reconcile(first, last, workers):
    codes = Counter()
    for rows in workers:
        prev = first["time_us"]
        for start, duration, status in rows:
            require(prev <= start and duration > 0 and start+duration <= last["time_us"],
                    "request outside phase or overlapping the same client")
            prev = start+duration
            codes[status] += 1
    for result, n in [("success", codes[200]), ("error", codes.total()-codes[200]-codes[0])]:
        key = f'query_total{{interface="http_sql",result="{result}"}}'
        require(n <= change(first, last, key) <= n+codes[0], "client/server SQL mismatch")
    return {k.split('"')[1]: int(change(first, last, k)) for k in last["metrics"]
            if k.startswith("query_errors_total{") and change(first, last, k)}


def resources(first, last):
    ticks = last["ticks"]-first["ticks"]
    return dict(server_cpu_s=round((last["cpu_us"]-first["cpu_us"])/1e6, 3),
                host_busy_pct=round(100*(1-(last["idle"]-first["idle"])/ticks), 2),
                end_mib=round(last["current"]/2**20, 1),
                peak_to_date_mib=round(last["peak"]/2**20, 1))


def checkpoint_intervals(samples, acks):
    # Ahti increments this counter *after* checkpoint and WAL compaction.
    # The sample interval identifies completion, not the entire operation.
    key = 'checkpoint_total{result="success"}'
    groups = {name: dict(intervals=0, seconds=0, gaps_over_1s=0, max_gap_ms=0)
              for name in ("completion", "other")}
    previous = samples["start"]
    cursor = 0
    for name, current in samples.items():
        if not name.startswith("load"):
            continue
        done = change(previous, current, key)
        require(done >= 0 and current["time_us"] > previous["time_us"], "nonmonotone snapshot")
        group = groups["completion" if done else "other"]
        group["intervals"] += 1
        group["seconds"] += current["time_us"] - previous["time_us"]
        while cursor < len(acks) and acks[cursor][0] <= current["time_us"]:
            if cursor:
                gap = acks[cursor][0] - acks[cursor-1][0]
                group["gaps_over_1s"] += int(gap > 1_000_000)
                group["max_gap_ms"] = max(group["max_gap_ms"], gap/1000)
            cursor += 1
        previous = current
    require(cursor == len(acks), "acknowledgements beyond last snapshot")
    for group in groups.values():
        group["seconds"] /= 1e6
    return groups


def backoff(data):
    attempts = 0
    affected = 0
    refused_rows = 0
    sleep_ms = 0
    for retries, rows in zip(data["retries"], data["batches"], strict=True):
        cursor = 0
        delay = 250
        previous = -1
        for at, first, pause in retries:
            while cursor < len(rows) and rows[cursor][0] <= at:
                cursor += 1
            require(cursor < len(rows) and first == rows[cursor][1], "replayed acknowledged data")
            if previous != first:
                affected += 1
                delay = 250
            require(delay == pause, "incorrect retry backoff")
            delay = min(delay*2, 5000)
            refused_rows += rows[cursor][2]
            attempts += 1
            sleep_ms += pause
            previous = first
    start, loaded = (data["snapshots"][k] for k in ("start", "loaded"))
    for counter in ('append_storage_failures_total{reason="backpressure",record_kind="occurrence"}',
                    'append_total{record_kind="occurrence",result="failure"}'):
        require(change(start, loaded, counter) == refused_rows, "backpressure counter mismatch")
    return dict(refusals=attempts, affected_batches=affected, writer_sleep_ms=sleep_ms,
                rows_in_refused_attempts=refused_rows)


def longest_pause(data, acks):
    i = max(range(1, len(acks)), key=lambda j: acks[j][0]-acks[j-1][0])
    left, right = acks[i-1][0], acks[i][0]
    retries = [row for rows in data.get("retries", []) for row in rows if left <= row[0] < right]
    reads = [row for row in data["mixed"] if left <= row[0] < right]
    samples = [v["metrics"] for v in data["snapshots"].values() if left <= v["time_us"] < right]
    gauges = {k: sorted({int(m[k]) for m in samples}) for k in ("hot_records", "hot_bytes", "cold_files")}
    return dict(seconds=(right-left)/1e6, acknowledged=data["before"]+sum(r[2] for r in acks[:i]),
                lookups_started=responses(reads), refusals=len(retries), samples=len(samples),
                gauges=gauges)


def stage(data, before, target):
    require(data["before"] == before and data["target"] == target and data["seconds"] == 60,
            "wrong stage")
    samples = data["snapshots"]
    start, loaded, ready, queried, probed, after = (
        samples[k] for k in ("start", "loaded", "ready", "queried", "probed", "after"))
    require(data["ready"] and after["events"]["oom"] == after["events"]["oom_kill"] == 0,
            "server unhealthy")
    require(start["metrics"][ACCEPTED] == before and loaded["metrics"][ACCEPTED] == target
            and after["metrics"][ACCEPTED] == target, "server append counter mismatch")
    batches, reads = data["batches"], data["reads"]
    require(len(batches) == len(reads) == 4, "wrong parallelism")
    for i, rows in enumerate(batches):
        pos = before+(target-before)*i//4
        end = before+(target-before)*(i+1)//4
        prev = start["time_us"]
        for at, first, size, duration in rows:
            require(prev <= at <= loaded["time_us"] and duration > 0 and first == pos
                    and size == min(1024, end-pos) and size > 0, "invalid batch sequence")
            prev = at
            pos += size
        require(pos == end, "incomplete writer")
    acks = sorted(row for rows in batches for row in rows)
    first_us = start["time_us"]
    elapsed = (acks[-1][0]-first_us)/1e6
    require(data["mixed"] and data["mixed"][0][0] < min(rows[-1][0] for rows in batches)
            and data["mixed"][-1][0]+data["mixed"][-1][1] > acks[-1][0]-2_000_000,
            "missing reads during append")
    all_reads = sum(reads, [])
    require(all(rows and rows[0][0] < ready["time_us"]+1_000_000 and
                rows[-1][0]+rows[-1][1] >= ready["time_us"]+60_000_000 for rows in reads),
            "incomplete 60-second run")
    window = (max(t+d for t,d,_ in all_reads)-min(t for t,_,_ in all_reads))/1e6
    require(len(data["checks"]) == 4 and len(data["probe"]) == len(data["after"]) == 1
            and data["after"][0][2] == 200, "missing verification")
    errors = dict(loading=reconcile(start, loaded, [data["mixed"]]),
                  verification=reconcile(loaded, ready, [data["checks"]]),
                  reading=reconcile(ready, queried, reads),
                  distinct=reconcile(queried, probed, [data["probe"]]),
                  recovery=reconcile(probed, after, [data["after"]]))
    phases = {k.split('"')[1]: round(change(start, loaded, k)*1e6/(target-before), 3)
              for k in loaded["metrics"] if k.startswith("append_phase_duration_seconds_sum{")
              and 'record_kind="occurrence"' in k}
    return dict(target=target, added=target-before, load_seconds=round(elapsed, 3),
                rows_per_second=round((target-before)/elapsed, 1),
                batch=latency(row[3] for row in acks), phase_us_per_row=phases,
                checkpoint_windows=checkpoint_intervals(samples, acks),
                longest_pause=longest_pause(data, acks),
                backoff=backoff(data) if "retries" in data else None,
                during_append=responses(data["mixed"]), loading=resources(start, loaded),
                storage={k:int(loaded["metrics"][k]) for k in
                         ("hot_records", "cold_files", "cold_bytes", "wal_bytes")},
                count_verified=data["checks"][0][2] == 200,
                isolated_status=[row[2] for row in data["checks"]],
                isolated_ms=[row[1]/1000 for row in data["checks"]],
                read_seconds=round(window, 3), reading=resources(ready, queried),
                successful_qps=round(sum(s == 200 for _,_,s in all_reads)/window, 3),
                points=responses(sum(reads[:3], [])), counts=responses(reads[3]),
                distinct=responses(data["probe"]), server_errors=errors,
                post_probe_point_ms=data["after"][0][1]/1000,
                peak_to_date_mib=round(after["peak"]/2**20, 1),
                memory_events=after["events"])


def no_retry(folder, build):
    with gzip.open(folder/"no-retry.json.gz", "rt") as f:
        baseline = json.load(f)
    require(all(baseline["build"][k] == build[k] for k in ("revision", "server", "client", "limit", "swap")),
            "different build for initial run")
    completed = [stage(data, before, n) for data, before, n in
                 zip(baseline["completed"], (512, TARGETS[0]), TARGETS[:2], strict=True)]
    require(len(baseline["errors"]) == len(baseline["batches"]) == 4 and
            all("hot tier at capacity, apply backpressure" in e for e in baseline["errors"]),
            "missing backpressure evidence")
    total = TARGETS[1]
    for i, rows in enumerate(baseline["batches"]):
        start = TARGETS[1]+i*22_500_000
        require(0 < len(rows)*1024 < 22_500_000, "expected incomplete writer range")
        for j, (_, first, size, duration) in enumerate(rows):
            require(first == start+1024*j and size == 1024 and duration > 0, "missing partial batch")
            total += size
    sample = baseline["samples"][-1][2]
    require(TARGETS[1] < sample["metrics"][ACCEPTED] <= total, "invalid last counter")
    return dict(start_utc=baseline["build"]["start_utc"], completed=completed,
                acknowledged=total, hot_tier_refusals=len(baseline["errors"]),
                last_sample_accepted=int(sample["metrics"][ACCEPTED]))


def report(folder):
    build = json.loads((folder/"build.json").read_text())
    require(build["limit"] == 6<<30 and build["swap"] == 0, "incorrect memory limits")
    result = []
    before = 512
    for target in TARGETS:
        with gzip.open(folder/f"{target}.json.gz", "rt") as f:
            data = json.load(f)
        require("retries" in data, "missing retry data")
        result.append(stage(data, before, target))
        before = target
    summary = dict(build=build, stages=result)
    if (folder/"no-retry.json.gz").is_file():
        pin = Path(__file__).resolve().parents[2]/"docs/evidence/ahti-release/build.json"
        release = json.loads(pin.read_text())
        require(build["revision"] == release["revision"] and build["server"] == release["hashes"]["plain"],
                "unexpected release binary")
        summary["no_retry"] = no_retry(folder, build)
    return summary


if __name__ == "__main__":
    print(json.dumps(report(Path(sys.argv[1])), indent=2, sort_keys=True))
