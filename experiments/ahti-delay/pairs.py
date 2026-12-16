"""Measure two serial heavy SQL requests on an isolated fixed-size Ahti store."""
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
sys.path.insert(0, str(HERE.parent/"ahti-creep"))
import measure as recovery
from measure import N, scale, local, counters

DELAYS = (0, 1, 2, 5, 10, 15)
# Each delay occupies each position once and follows every other delay once.
ORDER = [[DELAYS[(i+j) % 6] for j in (0, 1, 5, 2, 4, 3)] for i in range(6)]


def measure_pairs(group, out):
    scale.METRICS.update(recovery.ALLOCATOR)
    admin, writer = local.config()["auth"]["principals"]
    load = subprocess.check_output(
        [scale.CLIENT, str(local.config()["ingest"]["grpc_port"]), "0", str(N)],
        env=dict(SAVU_WRITER=writer["token"], SAVU_ADMIN=admin["token"]), text=True, timeout=300)
    if sum(int(line.split()[1]) for line in load.splitlines()) != N or local.count() != N:
        raise RuntimeError("seed mismatch")
    print("verified seed", N, flush=True)
    pid = int((group/"cgroup.procs").read_text())
    proc = Path(f"/proc/{pid}")
    clock = time.monotonic_ns()

    def now():
        return (time.monotonic_ns()-clock)//1000

    def snapshot():
        row = scale.snapshot(group)
        row["file"] = counters(group, "memory.stat")["file"]
        row["at"] = now()
        return row

    def point():
        start = now()
        memory = counters(group, "memory.stat")
        current = int((group/"memory.current").read_text())
        # Fields 10 and 12 start at offsets 7 and 9 after pid and comm.
        fields = (proc/"stat").read_text().rsplit(")", 1)[1].split()
        rss = next(line for line in (proc/"status").read_text().splitlines()
                   if line.startswith("RssAnon:"))
        return [start, now(), current, memory["anon"], memory["file"],
                int(rss.split()[1])*1024, int(fields[7]), int(fields[9])]

    def sample(stop):
        rows = []
        while not stop.is_set():
            rows.append(point())
            stop.wait(.005)
        return rows

    def query(pool):
        stop = threading.Event()
        trace = pool.submit(sample, stop)
        try:
            before = point()
            start = now()
            code = scale.query(scale.DISTINCT, N)
            end = now()
            after = point()
        finally:
            stop.set()
        return dict(before=before, start=start, code=code, end=end, after=after,
                    trace=trace.result())

    def wait_until(end, seconds):
        remaining = seconds-(now()-end)/1e6
        if remaining > 0:
            time.sleep(remaining)

    time.sleep(20)
    with ThreadPoolExecutor(1) as pool, (out/"pairs.jsonl").open("x") as log:
        for block, delays in enumerate(ORDER, 1):
            for delay in delays:
                baseline = snapshot()
                first = query(pool)
                wait_until(first["end"], delay)
                # Same scrape in every arm. Zero means no added sleep.
                between = snapshot()
                second = query(pool)
                post = snapshot()
                wait_until(second["end"], 15)
                settled = snapshot()
                row = dict(block=block, delay=delay, baseline=baseline, first=first,
                           between=between, second=second, post=post, settled=settled)
                print(json.dumps(row, separators=(",", ":")), file=log, flush=True)
                print(block, delay, first["code"], second["code"], "anon MiB",
                      [round(s["anon"]/2**20) for s in (baseline, between, post, settled)],
                      "gap ms", round((second["start"]-first["end"])/1000, 1), flush=True)
                wait_until(second["end"], 18)
        if not local.ready() or local.count() != N:
            raise RuntimeError("failed final count or readiness")
        print(json.dumps(dict(ready=True, count=N, final=snapshot())), file=log)


if __name__ == "__main__":
    os.umask(0o077)
    (HERE/"target").mkdir(exist_ok=True)
    out = Path(tempfile.mkdtemp(prefix="run-", dir=HERE/"target"))
    print(out, flush=True)
    # Use the exact archived launcher and replace only its workload for this run.
    with tempfile.TemporaryDirectory(dir=HERE/"target") as tmp, patch.object(recovery, "measure", measure_pairs):
        recovery.run(Path(tmp), out)
