"""Checked SQL, per-service resource samples and a standalone load calibration."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import json
import os
import subprocess
import sys
import tempfile
import threading
import time
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent/"ahti-admit"))
import run_guard as host
from run_guard import local, scale, N, counters


def now():
    return time.monotonic_ns()//1000


def seed():
    admin, writer = local.config()["auth"]["principals"]
    load = subprocess.check_output(
        [scale.CLIENT, str(local.config()["ingest"]["grpc_port"]), "0", str(N)],
        env=dict(SAVU_WRITER=writer["token"], SAVU_ADMIN=admin["token"]), text=True, timeout=600)
    if sum(int(line.split()[1]) for line in load.splitlines()) != N or local.count() != N:
        raise RuntimeError("seed mismatch")
    print("verified seed", N, flush=True)
    time.sleep(18)


def heavy(n):
    # The fixture has consecutive ULIDs beginning at ordinal zero.
    _, boundary = scale.point(n)
    return f"SELECT COUNT(DISTINCT payload) AS n FROM occurrence WHERE record_id < '{boundary}'", n


def request(n):
    start = now()
    code = scale.query(*heavy(n))
    return [start, now(), code]


def point(group):
    current = int((group/"memory.current").read_text())
    m = counters(group, "memory.stat")
    return [now(), current, m["anon"], m["file"]]


def sample(group, stop):
    rows = []
    while not stop.is_set():
        rows.append(point(group))
        stop.wait(.005)
    return rows


def calibrate(group, channel, out):
    seed()
    with ThreadPoolExecutor(5) as pool, (out/"calibration.jsonl").open("x") as f:
        for n in (32768, 65536, 98304, 131072, 196608, 262144):
            for clients in (1, 2, 4):
                stop = threading.Event()
                before = scale.snapshot(group)
                trace = pool.submit(sample, group, stop)
                try:
                    jobs = [pool.submit(request, n) for _ in range(clients)]
                    replies = [job.result() for job in jobs]
                finally:
                    stop.set()
                readings = trace.result()
                after = scale.snapshot(group)
                row = dict(n=n, replies=replies, before=before, after=after, trace=readings)
                print(json.dumps(row, separators=(",",":")), file=f, flush=True)
                print(n, clients, [r[-1] for r in replies], "peak anon MiB",
                      round(max(s[2] for s in readings)/2**20), flush=True)
                if clients == 1 and replies[0][-1] != 200:
                    break
                time.sleep(2)
            time.sleep(10)
    if local.count() != N or not local.ready():
        raise ValueError("calibration health")


def launch(name, workload, guard):
    os.umask(0o077)
    (HERE/"target").mkdir(exist_ok=True)
    out = Path(tempfile.mkdtemp(prefix=name+"-", dir=HERE/"target"))
    print(out, flush=True)
    with tempfile.TemporaryDirectory(dir=HERE/"target") as tmp, \
            patch.object(host, "GUARD", guard), patch.object(host, "experiment", workload):
        host.run(Path(tmp), out)


if __name__ == "__main__":
    launch("calibration", calibrate, host.GUARD)
