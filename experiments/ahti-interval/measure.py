"""Run one release server at a time with the same client and a fresh store."""
import csv
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import time

import calibrate
from interval_build import DELAYS, DEV, SERVER, TARGET, digest
from study import compare, busy, interrupted, ticks, wait_for_quiet

local = compare.local
work = compare.workload
# Balanced order. Each delay follows every other one once within blocks.
ARMS = (0, *DELAYS)
ORDER = tuple(tuple(ARMS[(i+j) % 6] for j in (0, 1, 5, 2, 4, 3)) for i in range(6))
FIELDS = ("start_ns", "end_ns", "current", "collecting", "slots", "appends")
SCHEDULE = [(False, n, m) for n in range(1, 4) for m in work.PHASES]
SCHEDULE += [(True, n, "double") for n in range(1, 4)]


def execute(event):
    # Same requests as run.exercise. Stop the peak window before settlement
    # and the count check so neither can raise the reference peak.
    mode, rows = event["mode"], event["rows"]
    if mode == "single":
        event["results"] = [work.query()]
    elif mode == "double":
        event["results"] = list(work.together(work.query, work.query))
    elif mode == "slow":
        pair = local.request("SELECT payload FROM occurrence LIMIT 32768", slow=True)
        try:
            event["pause_ns"] = time.time_ns()
            time.sleep(.25)
            event["results"] = [work.query()]
            event["resume_ns"] = time.time_ns()
            body = local.read(pair)
            if body["row_count"] != len(body["rows"]) or not all("payload" in r for r in body["rows"]):
                raise ValueError("incomplete response")
            event["delivered"] = body["row_count"]
        finally:
            pair[0].close()
    elif mode == "ingest":
        seen, _ = work.together(work.query, lambda: local.append(rows, work.INCREMENT))
        event["results"] = [seen]
    else:
        raise ValueError(mode)


def verify_process(group, delay, build):
    pid = int((group/"cgroup.procs").read_text().strip())
    proc = Path(f"/proc/{pid}")
    if digest(proc/"exe") != build["server"] or digest(DEV/"savu_load") != build["client"]:
        raise ValueError("wrong binary or append client")
    expected = ([f"SAVU_INTERVAL_MS={delay}".encode(), f"SAVU_TRACE={local.TRACE}".encode()]
                if delay else [])
    flags = [v for v in (proc/"environ").read_bytes().split(b"\0") if v.startswith(b"SAVU_")]
    threads = []
    for path in (proc/"task").glob("*/comm"):
        try:
            if path.read_text().strip() == "savu-sample":
                threads.append(path.parent/"schedstat")
        except (FileNotFoundError, ProcessLookupError):
            continue
    if sorted(flags) != expected or len(threads) != int(bool(delay)):
        raise ValueError("wrong sampler state")
    return threads


def capture(group, threads):
    def cpu():
        return compare.counters(group, "cpu.stat")["usage_usec"]

    def sampler_cpu():
        return int(threads[0].read_text().split()[0]) if threads else 0

    if local.count() != 0:
        raise ValueError("store not empty")
    local.append(0, 65536)
    rows = 65536
    events = []
    with (group/"memory.peak").open("r+b", buffering=0) as peak:
        fd = peak.fileno()
        start = time.time_ns()
        initial_cpu, initial_thread = cpu(), sampler_cpu()
        for fixed in (False, True):
            if local.count() != rows or work.query() != rows:
                raise ValueError("unexpected warmup")
            if threads:
                local.ENABLE.touch(exist_ok=False)
            try:
                time.sleep(.4)
                for is_fixed, repeat, mode in SCHEDULE:
                    if fixed != is_fixed:
                        continue
                    time.sleep(.2)
                    event = dict(fixed=fixed, repeat=repeat, mode=mode, rows=rows)
                    event["before_us"] = cpu()
                    event["baseline"] = calibrate.reset(fd)
                    event["start_ns"] = time.time_ns()
                    execute(event)
                    event["end_ns"] = time.time_ns()
                    event["peak"] = calibrate.read(fd)
                    event["after_us"] = cpu()
                    event["lifetime"] = int((group/"memory.peak").read_text())
                    time.sleep(.2)
                    event["after"] = rows = local.count()
                    events.append(event)
            finally:
                local.ENABLE.unlink(missing_ok=True)
                time.sleep(.1)
        final_thread, final_cpu = sampler_cpu(), cpu()
        end = time.time_ns()
    return dict(start_ns=start, end_ns=end, start_us=initial_cpu, end_us=final_cpu,
                sampler_ns=final_thread-initial_thread, events=events)


def run(build, block, delay):
    before = wait_for_quiet()
    print("block", block, "delay", delay or "off", flush=True)
    with tempfile.TemporaryDirectory(dir=TARGET) as tmp:
        compare.configure(Path(tmp))
        extra = [f"SAVU_INTERVAL_MS={delay}", f"SAVU_TRACE={local.TRACE}"] if delay else []
        subprocess.run(["systemd-run", "--user", "--quiet", "--collect", "--unit="+local.UNIT,
                        "--working-directory="+tmp, "-p", "MemoryMax=1G", "-p", "MemorySwapMax=0",
                        "-p", "UMask=0077", "-p", "TimeoutStopSec=90s", "-p", "RuntimeMaxSec=480",
                        "-p", "NoNewPrivileges=yes", "/usr/bin/env", "-i", "PATH=/usr/bin:/bin",
                        "TOKIO_WORKER_THREADS=4", "RUST_LOG=warn", *extra,
                        str(SERVER), "serve", "--config", str(local.CONFIG)], check=True)
        try:
            for _ in range(120):
                if local.ready():
                    break
                time.sleep(.25)
            else:
                raise RuntimeError("readiness timeout")
            group = local.group()
            threads = verify_process(group, delay, build)
            record = capture(group, threads)
            record.update(block=block, delay=delay, server=build["server"], client=build["client"],
                          limit=int((group/"memory.max").read_text()), swap=int((group/"memory.swap.max").read_text()),
                          sampler_threads=len(threads), trace=local.TRACE.exists(),
                          distinct_ids=local.scalar("SELECT COUNT(DISTINCT record_id) AS n FROM occurrence"),
                          ready=local.ready(), memory_events=compare.counters(group, "memory.events"))
        finally:
            subprocess.run(["systemctl", "--user", "stop", local.UNIT], check=True)
        record["host_busy_pct"] = busy(before, ticks())
        samples = []
        if local.TRACE.exists():
            with local.TRACE.open() as f:
                for r in csv.DictReader(f, fieldnames=work.COLUMNS):
                    samples.append([int(r[k]) for k in FIELDS])
        record.update(fields=FIELDS, samples=samples)
        return record


def path_for(root, block, delay):
    return root/f"{block}-{delay:03d}.json"


if __name__ == "__main__":
    os.umask(0o077)
    signal.signal(signal.SIGTERM, interrupted)
    root = Path(sys.argv[1])
    build = json.loads((root/"build.json").read_text())
    calibrate.check(json.loads((root/"calibration.json").read_text()))
    for block, order in enumerate(ORDER, 1):
        for delay in order:
            path = path_for(root, block, delay)
            if path.exists():
                raise FileExistsError(path)
            record = run(build, block, delay)
            with path.open("x") as f:
                print(json.dumps(record, separators=(",", ":")), file=f)
            print("  windows", len(record["events"]), "samples", len(record["samples"]),
                  "CPU ms", (record["end_us"]-record["start_us"])/1000, flush=True)
