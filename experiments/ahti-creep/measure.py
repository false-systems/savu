"""Measure memory after query bursts with a constant row count."""
from pathlib import Path
import json
import os
import subprocess
import sys
import tempfile
import time

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent/"ahti-scale"))
import scale
from scale import CLIENT, SERVER, local, counters, workload

N = 1_000_000
ORDER = ("count", "distinct", "distinct", "count") * 3
ALLOCATOR = ("allocator_allocated_bytes", "allocator_resident_bytes", "allocator_retained_bytes")


def measure(group, out):
    scale.METRICS.update(ALLOCATOR)
    admin, writer = local.config()["auth"]["principals"]
    result = subprocess.check_output(
        [CLIENT, str(local.config()["ingest"]["grpc_port"]), "0", str(N)],
        env=dict(SAVU_WRITER=writer["token"], SAVU_ADMIN=admin["token"]), text=True, timeout=300)
    if sum(int(line.split()[1]) for line in result.splitlines()) != N or local.count() != N:
        raise ValueError("load mismatch")
    print("verified seed", N, flush=True)
    time.sleep(20)
    clock = time.monotonic_ns()

    def elapsed():
        return (time.monotonic_ns()-clock)//1000

    def snapshot():
        sample = scale.snapshot(group)
        sample["file"] = counters(group, "memory.stat")["file"]
        sample["at_us"] = elapsed()
        if not sample["metrics"].get(ALLOCATOR[0]):
            raise ValueError("missing allocator data")
        return sample

    def after(end, delay):
        time.sleep(max(0, delay-(elapsed()-end)/1e6))
        return snapshot()

    with (out/"cycles.jsonl").open("x") as log:
        for i, kind in enumerate(ORDER):
            before = snapshot()
            queries = []
            for _ in range(3):
                start = elapsed()
                status = scale.query(scale.COUNT if kind == "count" else scale.DISTINCT, N)
                end = elapsed()
                queries.append([start, end, status])
            readings = [after(end, seconds) for seconds in (0, 2, 5, 15)]
            if i == len(ORDER)-1:
                readings.extend(after(end, seconds) for seconds in (30, 60))
            print(json.dumps(dict(kind=kind, before=before, queries=queries, readings=readings)),
                  file=log, flush=True)
            print(i+1, kind, [q[-1] for q in queries],
                  "anon MiB", [round(s["anon"]/2**20) for s in [before, *readings]], flush=True)
        if not local.ready() or local.count() != N:
            raise RuntimeError("final health check failed")
        print(json.dumps(dict(ready=True, count=N, final=snapshot())), file=log)


def run(root, out):
    scale.configure(root)
    config = local.CONFIG.read_text().replace("201326592", "67108864").replace("268435456", "536870912")
    local.CONFIG.write_text("checkpoint_interval_secs = 3600\n" +
                            config.replace("[storage]", "[storage]\ncold_flush_interval_secs = 2"))
    subprocess.run(["systemd-run", "--user", "--collect", "--unit="+local.UNIT,
                    "--working-directory="+str(root), "-p", "MemoryMax=6G", "-p", "MemorySwapMax=0",
                    "-p", "UMask=0077", "-p", "TimeoutStopSec=180s", "-p", "RuntimeMaxSec=20min",
                    "-p", "NoNewPrivileges=yes", "/usr/bin/env", "-i", "PATH=/usr/bin:/bin",
                    "TOKIO_WORKER_THREADS=4", "RUST_LOG=warn", str(SERVER), "serve",
                    "--config", str(local.CONFIG)], check=True)
    try:
        for _ in range(120):
            if local.ready():
                break
            time.sleep(.25)
        else:
            raise RuntimeError("readiness timeout")
        cg = subprocess.check_output(["systemctl", "--user", "show", local.UNIT, "-p",
                                      "ControlGroup", "--value"], text=True).strip()
        if not cg.endswith("/"+local.UNIT):
            raise ValueError("unexpected service")
        group = Path("/sys/fs/cgroup")/cg.lstrip("/")
        pid = int((group/"cgroup.procs").read_text())
        info = dict(revision=scale.REV, server=workload.digest(Path(f"/proc/{pid}/exe")),
                    client=workload.digest(CLIENT), limit=int((group/"memory.max").read_text()),
                    swap=int((group/"memory.swap.max").read_text()), linux=os.uname().release,
                    start_utc=time.strftime("%FT%TZ", time.gmtime()))
        if info["server"] != workload.digest(SERVER) or info["limit"] != 6<<30 or info["swap"]:
            raise ValueError("unexpected server or limits")
        (out/"build.json").write_text(json.dumps(info, indent=2)+"\n")
        if local.count() != 0:
            raise RuntimeError("expected an empty store")
        measure(group, out)
    finally:
        subprocess.run(["systemctl", "--user", "stop", local.UNIT], check=True)


if __name__ == "__main__":
    os.umask(0o077)
    (HERE/"target").mkdir(exist_ok=True)
    out = Path(tempfile.mkdtemp(prefix="run-", dir=HERE/"target"))
    print(out, flush=True)
    with tempfile.TemporaryDirectory(dir=HERE/"target") as tmp:
        run(Path(tmp), out)
