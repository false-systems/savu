"""Run identical clients against transient plain and instrumented Ahti servers."""
from concurrent.futures import ThreadPoolExecutor
from contextlib import ExitStack
from pathlib import Path
import csv
import json
import os
import socket
import subprocess
import sys
import tempfile
import threading
import time

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "ahti-local"))
import local
import run as workload
from build import REV

ORDER = (("plain", "savu"), ("savu", "plain"))
COUNTER_ORDER = (("counter", "savu", "plain"), ("savu", "plain", "counter"), ("plain", "counter", "savu"))
BINARIES = {"plain": "ahti-vanilla", "counter": "ahti", "savu": "ahti"}
FIELDS = "start_ns end_ns current anon file shmem peak cpu_us".split()


def counters(group, name):
    return {k:int(v) for k,v in (line.split() for line in (group/name).read_text().splitlines())}


def sample(group, stop):
    samples = []
    while not stop.is_set():
        start = time.time_ns()
        current = int((group/"memory.current").read_text())
        mem = counters(group, "memory.stat")
        peak = int((group/"memory.peak").read_text())
        cpu = counters(group, "cpu.stat")["usage_usec"]
        samples.append((start, time.time_ns(), current, mem["anon"], mem["file"], mem["shmem"], peak, cpu))
        stop.wait(.008)
    return samples


def configure(root):
    local.INSTANCE = root
    local.CONFIG = root/"ahti.toml"
    local.TRACE = root/"memory.csv"
    local.ENABLE = local.TRACE.with_suffix(".enabled")
    local.UNIT = f"savu-ab-{root.name}.service"
    local.prepare()
    cfg = local.CONFIG.read_text()
    with ExitStack() as stack:
        for port in (18080, 18051, 18052):
            sock = stack.enter_context(socket.socket())
            sock.bind(("127.0.0.1", 0))
            cfg = cfg.replace(f"= {port}\n", f"= {sock.getsockname()[1]}\n")
        local.CONFIG.write_text(cfg)


def measure(group, enabled):
    if local.count() != 0:
        raise ValueError("store not empty")
    local.append(0, 65536)
    rows = 65536
    print("seed complete", flush=True)
    events = []
    stop = threading.Event()
    with ThreadPoolExecutor(1) as pool:
        future = pool.submit(sample, group, stop)
        try:
            for fixed in (False, True):
                if local.count() != rows or workload.query() != rows:
                    raise ValueError("unexpected warmup")
                if enabled:
                    local.ENABLE.touch(exist_ok=False)
                try:
                    time.sleep(.4)
                    for repeat in range(1, 4):
                        for mode in (("double",) if fixed else workload.PHASES):
                            time.sleep(.2)
                            event = workload.exercise(mode, rows)
                            event.update(repeat=repeat, fixed=fixed)
                            events.append(event)
                            rows = event["after"]
                        print("fixed" if fixed else "mixed", repeat, rows, flush=True)
                finally:
                    local.ENABLE.unlink(missing_ok=True)
                    time.sleep(.1)
        finally:
            stop.set()
        samples = future.result()
    if enabled != local.TRACE.exists():
        raise ValueError("unexpected trace configuration")
    if enabled:
        with local.TRACE.open() as f:
            trace = list(csv.DictReader(f, fieldnames=workload.COLUMNS))
        for event in events:
            event["probe_samples"] = sum(event["start_ns"] <= int(r["start_ns"]) and
                                         int(r["end_ns"]) <= event["end_ns"] for r in trace)
            if not event["probe_samples"]:
                raise ValueError("missing probe")
    return events, samples


def run(out, block, arm, build):
    dest = out/f"{block}-{arm}"
    dest.mkdir()
    enabled = arm == "savu"
    binary = BINARIES[arm]
    print(block, arm, flush=True)
    with tempfile.TemporaryDirectory(dir=local.TARGET) as tmp:
        configure(Path(tmp))
        subprocess.run(["systemd-run", "--user", "--collect", "--unit="+local.UNIT,
                        "--working-directory="+tmp, "-p", "MemoryMax=1G", "-p", "MemorySwapMax=0",
                        "-p", "UMask=0077", "-p", "TimeoutStopSec=90s", "-p", "RuntimeMaxSec=480",
                        "-p", "NoNewPrivileges=yes", "/usr/bin/env", "-i", "PATH=/usr/bin:/bin",
                        "TOKIO_WORKER_THREADS=4", "RUST_LOG=warn",
                        *(["SAVU_TRACE="+str(local.TRACE)] if enabled else []),
                        str(local.TARGET/binary), "serve", "--config", str(local.CONFIG)], check=True)
        try:
            for _ in range(120):
                if local.ready():
                    break
                time.sleep(.25)
            else:
                raise RuntimeError("readiness timeout")
            group = local.group()
            pid = int((group/"cgroup.procs").read_text().strip())
            server = workload.digest(Path(f"/proc/{pid}/exe"))
            client = workload.digest(local.TARGET/"savu_load")
            if server != build["hashes"][binary] or client != build["hashes"]["savu_load"]:
                raise ValueError("binary mismatch")
            trace_env = any(entry.startswith(b"SAVU_TRACE=")
                            for entry in Path(f"/proc/{pid}/environ").read_bytes().split(b"\0"))
            # The sampler thread lives for the lifetime of the query engine.
            threads = 0
            for path in Path(f"/proc/{pid}/task").glob("*/comm"):
                try:
                    threads += path.read_text().strip() == "savu-sample"
                except (FileNotFoundError, ProcessLookupError):
                    continue  # Short-lived worker exited during enumeration.
            if trace_env != enabled or threads != int(enabled):
                raise ValueError("unexpected sampler state")
            events, samples = measure(group, enabled)
            record = dict(block=block, arm=arm, server=server, client=client,
                          trace_env=trace_env, sampler_threads=threads, trace_created=local.TRACE.exists(),
                          limit=int((group/"memory.max").read_text()), swap=int((group/"memory.swap.max").read_text()),
                          events=events, distinct_ids=local.scalar("SELECT COUNT(DISTINCT record_id) AS n FROM occurrence"),
                          ready=local.ready(), memory_events=counters(group, "memory.events"))
            (dest/"events.json").write_text(json.dumps(record, indent=2)+"\n")
            with (dest/"samples.csv").open("x") as f:
                writer = csv.writer(f, lineterminator="\n")
                writer.writerow(FIELDS)
                writer.writerows(samples)
        finally:
            subprocess.run(["systemctl", "--user", "stop", local.UNIT], check=True)


if __name__ == "__main__":
    os.umask(0o077)
    out = Path(sys.argv[1])
    build = json.loads((out/"build.json").read_text())
    if build["revision"] != REV:
        raise ValueError("unexpected Ahti revision")
    if sys.argv[2:] not in ([], ["--counter"]):
        raise SystemExit("use compare.py OUTPUT [--counter]")
    order = COUNTER_ORDER if sys.argv[2:] else ORDER
    for block, arms in enumerate(order, 1):
        for arm in arms:
            run(out, block, arm, build)
