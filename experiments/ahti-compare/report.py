"""Replay paired measurements using the common external observer only."""
import csv
import json
from pathlib import Path
from statistics import median
import sys

from compare import BINARIES, FIELDS, ORDER, REV, workload


def replay(root, block, arm, build, *, inner_cpu=False):
    path = root/f"{block}-{arm}"
    r = json.loads((path/"events.json").read_text())
    enabled = arm == "savu"
    binary = BINARIES[arm]
    if (r["server"] != build["hashes"][binary] or r["client"] != build["hashes"]["savu_load"]
            or r["block"] != block or r["arm"] != arm or r["limit"] != 1 << 30 or r["swap"]
            or not r["ready"] or r["distinct_ids"] != 77824
            or any(r["memory_events"][k] for k in ("oom", "oom_kill", "max"))):
        raise ValueError(f"{path}: server or outcome")
    with (path/"samples.csv").open() as f:
        reader = csv.DictReader(f)
        if reader.fieldnames != FIELDS:
            raise ValueError("unexpected counter fields")
        samples = [{k:int(v) for k,v in row.items()} for row in reader]
    previous = peak = cpu = 0
    for s in samples:
        if (not previous <= s["start_ns"] <= s["end_ns"] or s["cpu_us"] < cpu
                or not 0 < s["current"] <= s["peak"] or s["peak"] < peak or s["anon"] <= 0):
            raise ValueError(f"{path}: counter sequence")
        previous, peak, cpu = s["end_ns"], s["peak"], s["cpu_us"]
    windows = []
    rows = 65536
    last = 0
    schedule = [(False, i, m) for i in range(1,4) for m in workload.PHASES]
    schedule += [(True, i, "double") for i in range(1,4)]
    for (fixed, i, mode), e in zip(schedule, r["events"], strict=True):
        after = rows + (workload.INCREMENT if mode == "ingest" else 0)
        start, end = e["start_ns"], e["end_ns"]
        if ((e["fixed"], e["repeat"], e["mode"]) != (fixed, i, mode)
                or e["rows"] != rows or e["after"] != after
                or len(e["results"]) != (2 if mode == "double" else 1)
                or not all(rows <= v <= after for v in e["results"])
                or (e.get("probe_samples", 0) > 0) != enabled
                or not last < start < end < e["settled_ns"]):
            raise ValueError(f"{path}: invalid window {mode} {i}")
        if mode == "slow" and (e["delivered"] != 32768 or
                               not start < e["pause_ns"] < e["resume_ns"] < end):
            raise ValueError("incomplete paused response")
        rows, last = after, e["settled_ns"]
        before = next(s for s in reversed(samples) if s["end_ns"] <= start)
        active = [s for s in samples if start <= s["start_ns"] and s["end_ns"] <= end]
        idle = [s for s in samples if end <= s["start_ns"] and s["end_ns"] <= last]
        if not active or not idle:
            raise ValueError("no measurements")
        windows.append(dict(mode="fixed" if fixed else mode, repeat=i,
                            ms=(end-start)/1e6, cpu_ms=(idle[0]["cpu_us"]-before["cpu_us"])/1e3,
                            current_mb=max(s["current"] for s in active)/1e6,
                            anon_mb=max(s["anon"] for s in active)/1e6,
                            settled_mb=idle[-1]["current"]/1e6))
        if inner_cpu:
            windows[-1]["inner_cpu_ms"] = (active[-1]["cpu_us"]-active[0]["cpu_us"])/1e3
    return dict(block=block, arm=arm, peak_mb=peak/1e6, samples=len(samples),
                series_cpu_ms=(samples[-1]["cpu_us"]-samples[0]["cpu_us"])/1e3,
                series_ms=(samples[-1]["end_ns"]-samples[0]["start_ns"])/1e6,
                total_ms=sum(w["ms"] for w in windows), cpu_ms=sum(w["cpu_ms"] for w in windows),
                windows=windows)


def report(root):
    build = json.loads((root/"build.json").read_text())
    if build["revision"] != REV or build["hashes"]["ahti"] == build["hashes"]["ahti-vanilla"]:
        raise ValueError("invalid build pair")
    runs = [replay(root, block, arm, build) for block, arms in enumerate(ORDER, 1) for arm in arms]
    summary = {}
    for mode in (*workload.PHASES, "fixed"):
        arms = [[w for r in runs if r["arm"] == arm for w in r["windows"] if w["mode"] == mode]
                for arm in ("plain", "savu")]
        summary[mode] = {}
        for key in ("ms", "cpu_ms", "current_mb", "anon_mb", "settled_mb"):
            a, b = [[w[key] for w in arm] for arm in arms]
            diffs = [y-x for x,y in zip(a,b,strict=True)]
            summary[mode][key] = dict(plain=median(a), savu=median(b), paired_delta=median(diffs),
                                      paired_pct=median(100*d/x for d,x in zip(diffs,a,strict=True)),
                                      increases=sum(d > 0 for d in diffs))
    return dict(summary=summary, runs=runs)


if __name__ == "__main__":
    print(json.dumps(report(Path(sys.argv[1])), indent=2))
