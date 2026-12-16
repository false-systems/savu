"""Replay a fixed-size Ahti run and compare post-burst readings in MiB."""
from pathlib import Path
from statistics import median
import json
import sys

KEYS = ("allocated", "resident", "anon", "file", "current")
FIXED = ("hot_records", "hot_bytes", "cold_files", "cold_bytes", "wal_bytes",
         'checkpoint_total{result="success"}')
ERROR = 'query_errors_total{error_kind="memory_limit",interface="http_sql"}'
SUCCESS = 'query_total{interface="http_sql",result="success"}'
ACCEPTED = 'append_total{record_kind="occurrence",result="success"}'


def check(ok, label):
    if not ok:
        raise ValueError(label)


def mib(sample, key):
    value = (sample["metrics"][f"allocator_{key}_bytes"]
             if key in ("allocated", "resident") else sample[key])
    return value / 2**20


def report(folder):
    build = json.loads((folder/"build.json").read_text())
    scale = json.loads((folder.parent/"ahti-scale/build.json").read_text())
    check(all(build[k] == scale[k] for k in ("revision", "server", "client", "limit", "swap")),
          "scale server or client mismatch")
    cycles = list(map(json.loads, (folder/"cycles.jsonl").read_text().splitlines()))
    end = cycles.pop()
    check(end["ready"] and end["count"] == 1_000_000, "final verification")
    check([c["kind"] for c in cycles] == ["count", "distinct", "distinct", "count"]*3, "order")
    first = cycles[0]["before"]
    fixed = {k:first["metrics"][k] for k in FIXED}
    previous = -1
    errors, successes = 0, first["metrics"][SUCCESS]

    def sample(row):
        nonlocal previous
        metrics = row["metrics"]
        check(row["at_us"] > previous, "nonmonotone clock")
        previous = row["at_us"]
        check(all(metrics[k] == v for k,v in fixed.items()) and metrics[ACCEPTED] == 1_000_000,
              "storage changed")
        check(metrics.get(ERROR, 0) == errors and metrics[SUCCESS] == successes,
              "unexpected server counters")
        check(all(row["events"][k] == 0 for k in ("max", "oom", "oom_kill")), "memory pressure")
        check(all(mib(row,k) > 0 for k in KEYS), "missing memory reading")

    for i, cycle in enumerate(cycles):
        sample(cycle["before"])
        count = cycle["kind"] == "count"
        check(len(cycle["queries"]) == 3, "query count")
        for start, finish, status in cycle["queries"]:
            check(previous <= start < finish and status == (200 if count else 507), "SQL outcome")
            previous = finish
            errors += int(not count)
            successes += int(count)
        delays = (0, 2, 5, 15, 30, 60) if i == len(cycles)-1 else (0, 2, 5, 15)
        for seconds, row in zip(delays, cycle["readings"], strict=True):
            sample(row)
            check(0 <= row["at_us"]-finish-seconds*1_000_000 < 1_000_000, "sampling delay")
    successes += 1
    sample(end["final"])

    result = {}
    for kind in ("count", "distinct"):
        rows = [[c["before"], *c["readings"][:4]] for c in cycles if c["kind"] == kind]
        values = {}
        for key in KEYS:
            series = [[mib(r,key) for r in samples] for samples in rows]
            values[key] = dict(
                median=[round(median(col),2) for col in zip(*series)],
                settled=[round(s[-1],2) for s in series],
                median_jump=round(median(s[1]-s[0] for s in series),2),
                median_residual=round(median(s[-1]-s[0] for s in series),2))
        result[kind] = values
    return dict(mib=result, order=["before", "immediate", "2s", "5s", "15s"],
                final_60s_mib={k:round(mib(cycles[-1]["readings"][-1],k),2) for k in KEYS},
                fixed=fixed, queries_per_arm=18, memory_limit_errors=errors)


if __name__ == "__main__":
    print(json.dumps(report(Path(sys.argv[1])), indent=2, sort_keys=True))
