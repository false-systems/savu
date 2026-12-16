"""Verify release binaries, drive the existing workload and replay the measurements."""
import json
import os
from pathlib import Path
import shutil
import signal
from statistics import median
import subprocess
import sys
import time

from release import DEV, HERE, HOSTS, REV, TARGET, digest

sys.path.insert(0, str(HERE.parent/"ahti-compare"))
import compare
from counter import check_state, contrast
from report import replay

# Each position and each ordered pair of consecutive arms occurs once per design.
ARMS = ("plain", "allocator", "probes", "savu")
ORDER = tuple(tuple(ARMS[(i+j) % 4] for j in (0, 1, 3, 2)) for i in range(4))
PAIRS = (("plain", "allocator"), ("allocator", "probes"), ("probes", "savu"),
         ("plain", "probes"), ("plain", "savu"))
PROFILE = {"lto": "thin", "codegen-units": 1, "strip": "symbols"}
EXPECTED = {"plain": [], "allocator": ["allocation"],
            "probes": ["allocation", "collection", "sampling"]}


def inspect(path):
    symbols = subprocess.check_output(["nm", "-C", path])
    markers = {"allocation": b"savu::allocator::COUNTERS" in symbols,
               "collection": b"ahti_query::engine::COLLECTING" in symbols,
               "sampling": b"ahti_server::savu_sampler::start" in symbols}
    return [k for k,v in markers.items() if v]


def footprint(path):
    sections = subprocess.check_output(["size", "-A", "-d", path], text=True)
    text_size, = [int(s.split()[1]) for s in sections.splitlines() if s.startswith(".text ")]
    return dict(file_bytes=path.stat().st_size, text_bytes=text_size)


def validate(build):
    if (build["revision"] != REV or build["profile"] != PROFILE or build["markers"] != EXPECTED
            or len({build["hashes"][k] for k in HOSTS}) != len(HOSTS)):
        raise ValueError("unexpected build or instrumentation")


def prepare(root):
    root.mkdir(exist_ok=True, parents=True)
    build = json.loads((TARGET/"metadata.json").read_text())
    markers = {k:inspect(TARGET/(k+".symbols")) for k in HOSTS}
    if markers != EXPECTED:
        raise ValueError(f"unexpected instrumentation: {markers}")
    for k in HOSTS:
        subprocess.run(["strip", "--strip-all", "-o", TARGET/k, TARGET/(k+".symbols")], check=True)
    shutil.copy2(DEV/"savu_load", TARGET/"savu_load")
    build.update(markers=markers, hashes={k:digest(TARGET/k) for k in (*HOSTS, "savu_load")},
                 sizes={k:footprint(TARGET/k) for k in HOSTS})
    validate(build)
    with (root/"build.json").open("x") as f:
        print(json.dumps(build, indent=2), file=f)


def recorded(root, block, arm, build, last_end):
    record = json.loads((root/f"{block}-{arm}"/"events.json").read_text())
    end = check_state(record, arm, last_end)
    run = replay(root, block, arm, build, inner_cpu=True)
    run["inner_cpu_ms"] = sum(w["inner_cpu_ms"] for w in run["windows"])
    run["probe_samples"] = sum(e.get("probe_samples", 0) for e in record["events"])
    ticks = json.loads((root/f"{block}-{arm}"/"host.json").read_text())
    run["host_busy_pct"] = busy(ticks["before"], ticks["after"])
    return run, end


def ticks():
    with Path("/proc/stat").open() as f:
        # Guest ticks are already included in user/nice.
        return list(map(int, f.readline().split()[1:9]))


def busy(before, after):
    elapsed = sum(after)-sum(before)
    idle = sum(after[3:5])-sum(before[3:5])
    if len(before) != 8 or len(after) != 8 or not 0 <= idle <= elapsed or elapsed <= 0:
        raise ValueError("invalid host CPU counters")
    return 100 * (elapsed-idle)/elapsed


def wait_for_quiet():
    # Avoid beginning trials in the middle of other builds on a shared host.
    # Cap the wait, retain every run and report host activity for each service.
    before = ticks()
    for _ in range(12):
        time.sleep(5)
        after = ticks()
        if busy(before, after) < 20:
            break
        before = after
    return after


def study(root, live):
    build = json.loads((root/"build.json").read_text())
    validate(build)
    # Both the launcher and the replay checker share this binary map.
    compare.BINARIES.update(plain="plain", allocator="allocator", probes="probes", savu="probes")
    compare.local.TARGET = TARGET
    last_end = 0
    runs = []
    for block, order in enumerate(ORDER, 1):
        for arm in order:
            if live:
                before = wait_for_quiet()
                compare.run(root, block, arm, build)
                host = dict(before=before, after=ticks())
                (root/f"{block}-{arm}"/"host.json").write_text(json.dumps(host)+"\n")
            run, last_end = recorded(root, block, arm, build, last_end)
            runs.append(run)
    return runs


def report(runs):
    groups = {arm:[r for r in runs if r["arm"] == arm] for arm in ARMS}
    summary = {}
    for arm, group in groups.items():
        total = {k:sum(r[k] for r in group) for k in
                 ("cpu_ms", "inner_cpu_ms", "total_ms", "series_cpu_ms", "series_ms")}
        medians = {mode:{k:median(w[k] for r in group for w in r["windows"] if w["mode"] == mode)
                         for k in ("ms", "cpu_ms", "current_mb")}
                   for mode in (*compare.workload.PHASES, "fixed")}
        summary[arm] = dict(total=total, medians=medians)
    comparisons = {f"{a}_to_{b}":contrast(groups[a], groups[b]) for a,b in PAIRS}
    return dict(summary=summary, comparisons=comparisons, runs=runs)


def interrupted(signum, frame):
    # Unwind the launcher's finally block if the driver is asked to stop.
    raise SystemExit(128+signum)


if __name__ == "__main__":
    cmd, directory = sys.argv[1:]
    root = Path(directory)
    if cmd == "prepare":
        prepare(root)
    elif cmd == "run":
        os.umask(0o077)
        signal.signal(signal.SIGTERM, interrupted)
        study(root, live=True)
    elif cmd == "report":
        print(json.dumps(report(study(root, live=False)), indent=2))
    else:
        raise SystemExit("use prepare, run or report and an output directory")
