"""Stress one release build with varied arrivals, workloads and retained responses."""
from concurrent.futures import ThreadPoolExecutor
import csv
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import threading
import time

from adaptive_build import SERVER, TARGET
from measure import (busy, calibrate, compare, interrupted, local, ticks, verify_process,
                     wait_for_quiet, work)

ARMS = ("adaptive", "5", "10", "25", "50", "off")
ORDER = tuple(tuple(ARMS[(i+j) % 6] for j in (0, 1, 5, 2, 4, 3)) for i in range(6))
SEEDS = (57344, 73728, 98304, 98304, 73728, 57344)
GAPS = {"dense": (0, 7, 15), "mixed": (50, 125, 250), "sparse": (400, 700, 1100)}
MODES = ("count", "distinct", "pair", "burst", "reader", "ingest", "write", "pressure")
FIELDS = ("start_ns", "end_ns", "current", "pool", "limit", "slots", "collecting",
          "appends", "admissions", "wait", "next")
POOL_MIB = 128


def schedule(block):
    profiles = list(GAPS)
    for index in range(3):
        profile = profiles[(index+block-1) % 3]
        # Cross timing and load instead of making every sparse round the largest.
        size = (index+2*(block-1)) % 3
        for n, mode in enumerate(MODES):
            yield dict(mode=mode, fixed=False, repeat=index+1, profile=profile,
                       gap_ms=GAPS[profile][(n+block-1) % 3],
                       stagger_ms=(0, 20, 85)[size] if mode == "pair" else 0,
                       pause_ms=(25, 175, 600)[size] if mode in ("reader", "pressure") else 0,
                       payloads=((4096, 16384, 32768)[size] if mode == "reader"
                                 else 55296 if mode == "pressure" else 0),
                       append=(512, 2048, 8192)[size] if mode in ("write", "ingest") else 0)


def stress_schedule(block):
    # Keep one store fixed. Compare two and four retained responses for
    # each dwell time with a recovery gap after every drain.
    for n in range(3):
        pause = (50, 250, 750)[(block-1+n) % 3]
        for readers in ((2, 4) if (block+n) % 2 else (4, 2)):
            yield dict(mode="hold", fixed=False, repeat=n+1, profile="hold", gap_ms=500,
                       stagger_ms=0, pause_ms=pause, payloads=55296, append=0, readers=readers)


def held_responses(e):
    readers = []
    try:
        for _ in range(e.get("readers", 3 if e["mode"] == "pressure" else 1)):
            readers.append(local.request(f'SELECT payload FROM occurrence LIMIT {e["payloads"]}', slow=True))
        e["pause_ns"] = time.time_ns()
        time.sleep(e["pause_ms"]/1000)
        # Keep the fourth slot cheap while three large responses remain charged.
        e["results"] = [] if e["mode"] == "hold" else [local.count() if len(readers) == 3 else work.query()]
        e["resume_ns"] = time.time_ns()
        e["delivered"] = []
        for pair in readers:
            body = local.read(pair)
            if len(body["rows"]) != body["row_count"] or not all("payload" in r for r in body["rows"]):
                raise ValueError("incomplete response")
            e["delivered"].append(body["row_count"])
            del body
    finally:
        for conn, _ in readers:
            conn.close()


def execute(e):
    mode, rows = e["mode"], e["rows"]
    if mode == "count":
        e["results"] = [local.count()]
    elif mode == "distinct":
        e["results"] = [work.query()]
    elif mode == "pair":
        def second():
            time.sleep(e["stagger_ms"]/1000)
            return work.query()
        e["results"] = list(work.together(work.query, second))
    elif mode == "burst":
        barrier = threading.Barrier(3, timeout=10)
        def query(_):
            barrier.wait()
            return work.query()
        with ThreadPoolExecutor(3) as pool:
            e["results"] = list(pool.map(query, range(3)))
    elif mode in ("reader", "pressure", "hold"):
        held_responses(e)
    elif mode == "ingest":
        seen, _ = work.together(work.query, lambda: local.append(rows, e["append"]))
        e["results"] = [seen]
    elif mode == "write":
        local.append(rows, e["append"])
        e["results"] = []
    else:
        raise ValueError(mode)


def capture(group, threads, block, stress):
    def cpu():
        return compare.counters(group, "cpu.stat")["usage_usec"]

    def sampler_cpu():
        return int(threads[0].read_text().split()[0]) if threads else 0

    rows = 65536 if stress else SEEDS[block-1]
    if local.count() != 0:
        raise ValueError("store not empty")
    local.append(0, rows)
    if local.count() != rows or work.query() != rows:
        raise ValueError("seed mismatch")
    events = []
    with (group/"memory.peak").open("r+b", buffering=0) as peak:
        fd = peak.fileno()
        if threads:
            local.ENABLE.touch(exist_ok=False)
        try:
            time.sleep(.4)
            start, initial_cpu, initial_thread = time.time_ns(), cpu(), sampler_cpu()
            for e in (stress_schedule(block) if stress else schedule(block)):
                e["rows"] = rows
                time.sleep(e["gap_ms"]/1000)
                e["before_us"] = cpu()
                e["baseline"] = calibrate.reset(fd)
                e["start_ns"] = time.time_ns()
                execute(e)
                e["end_ns"] = time.time_ns()
                e["peak"] = calibrate.read(fd)
                e["after_us"] = cpu()
                e["lifetime"] = int((group/"memory.peak").read_text())
                rows += e["append"]
                events.append(e)
            if stress:
                time.sleep(.5)
            final_thread, final_cpu, end = sampler_cpu(), cpu(), time.time_ns()
        finally:
            # Let a sample crossing the last boundary complete before shutdown.
            time.sleep(.12)
            local.ENABLE.unlink(missing_ok=True)
            time.sleep(.12)
    return dict(start_ns=start, end_ns=end, start_us=initial_cpu, end_us=final_cpu,
                sampler_ns=final_thread-initial_thread, events=events, final_rows=local.count())


def run(build, block, arm, stress=False):
    before = wait_for_quiet()
    delay = arm if arm != "off" else None
    print("block", block, arm, flush=True)
    with tempfile.TemporaryDirectory(dir=TARGET) as tmp:
        compare.configure(Path(tmp))
        cfg = local.CONFIG.read_text().replace("max_memory_mb = 256", f"max_memory_mb = {POOL_MIB}")
        local.CONFIG.write_text(cfg)
        if local.config()["query"]["max_memory_mb"] != POOL_MIB:
            raise ValueError("wrong query pool size")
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
            r = capture(group, threads, block, stress)
            r.update(block=block, arm=arm, server=build["server"], client=build["client"],
                     limit=int((group/"memory.max").read_text()), swap=int((group/"memory.swap.max").read_text()),
                     sampler_threads=len(threads), trace=local.TRACE.exists(), pool_mib=POOL_MIB,
                     distinct_ids=local.scalar("SELECT COUNT(DISTINCT record_id) AS n FROM occurrence"),
                     ready=local.ready(), memory_events=compare.counters(group, "memory.events"))
        finally:
            subprocess.run(["systemctl", "--user", "stop", local.UNIT], check=True)
        r["host_busy_pct"] = busy(before, ticks())
        samples = []
        if local.TRACE.exists():
            with local.TRACE.open() as f:
                columns = [*work.COLUMNS, "admissions", "wait", "next"]
                for sample in csv.DictReader(f, fieldnames=columns):
                    samples.append([int(sample[k]) for k in FIELDS])
        r.update(fields=FIELDS, samples=samples)
        return r


def path_for(root, block, arm):
    return root/f"{block}-{arm}.json"


if __name__ == "__main__":
    os.umask(0o077)
    signal.signal(signal.SIGTERM, interrupted)
    root = Path(sys.argv[1])
    build = json.loads((root/"build.json").read_text())
    calibrate.check(json.loads((root/"calibration.json").read_text()))
    for block, order in enumerate(ORDER, 1):
        for arm in order:
            path = path_for(root, block, arm)
            if path.exists():
                raise FileExistsError(path)
            record = run(build, block, arm)
            with path.open("x") as f:
                print(json.dumps(record, separators=(",", ":")), file=f)
            print("  windows", len(record["events"]), "samples", len(record["samples"]),
                  "CPU ms", (record["end_us"]-record["start_us"])/1000, flush=True)
