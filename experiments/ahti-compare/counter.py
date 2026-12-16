"""Replay the three-way study. Pair by block, workload and repetition."""
import json
from pathlib import Path
from statistics import median
import sys

from compare import COUNTER_ORDER, REV, workload
from report import replay

ARMS = ("plain", "counter", "savu")
PAIRS = (("plain", "counter"), ("counter", "savu"), ("plain", "savu"))


def check_state(record, arm, last_end):
    enabled = arm == "savu"
    if (record["trace_env"] is not enabled or record["sampler_threads"] != int(enabled)
            or record["trace_created"] is not enabled
            or record["events"][0]["start_ns"] <= last_end):
        raise ValueError(f"{arm}: sampler state or run order")
    return record["events"][-1]["settled_ns"]


def runs(root):
    build = json.loads((root/"build.json").read_text())
    if build["revision"] != REV or build["hashes"]["ahti"] == build["hashes"]["ahti-vanilla"]:
        raise ValueError("invalid build pair")
    last_end = 0
    for block, order in enumerate(COUNTER_ORDER, 1):
        for arm in order:
            record = json.loads((root/f"{block}-{arm}"/"events.json").read_text())
            last_end = check_state(record, arm, last_end)
            run = replay(root, block, arm, build, inner_cpu=True)
            run["inner_cpu_ms"] = sum(w["inner_cpu_ms"] for w in run["windows"])
            yield run


def change(first, second):
    return 100 * (second-first) / first


def contrast(a, b):
    # Runs are ordered by block within each arm. replay checks the complete
    # workload sequence before windows from two services can be paired.
    diffs = {}
    for key in ("cpu_ms", "inner_cpu_ms", "total_ms", "series_cpu_ms", "series_ms"):
        diffs[key] = dict(total_pct=change(sum(r[key] for r in a), sum(r[key] for r in b)),
                          block_pct=[change(x[key], y[key]) for x,y in zip(a,b,strict=True)])
    for mode in (*workload.PHASES, "fixed"):
        diffs[mode] = {}
        for key in ("cpu_ms", "ms"):
            x, y = [[w[key] for r in group for w in r["windows"] if w["mode"] == mode]
                    for group in (a, b)]
            paired = [change(i, j) for i,j in zip(x,y,strict=True)]
            diffs[mode][key] = dict(median_paired_pct=median(paired),
                                    increases=sum(p > 0 for p in paired))
    return diffs


def report(root):
    measurements = list(runs(root))
    groups = {arm:[r for r in measurements if r["arm"] == arm] for arm in ARMS}
    summary = {}
    for arm, group in groups.items():
        total = {k:sum(r[k] for r in group) for k in
                 ("cpu_ms", "inner_cpu_ms", "total_ms", "series_cpu_ms", "series_ms")}
        medians = {mode:{k:median(w[k] for r in group for w in r["windows"] if w["mode"] == mode)
                         for k in ("ms", "cpu_ms", "current_mb")}
                   for mode in (*workload.PHASES, "fixed")}
        summary[arm] = dict(total=total, medians=medians)
    comparisons = {f"{a}_to_{b}":contrast(groups[a], groups[b]) for a,b in PAIRS}
    return dict(summary=summary, comparisons=comparisons, runs=measurements)


if __name__ == "__main__":
    print(json.dumps(report(Path(sys.argv[1])), indent=2))
