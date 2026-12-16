"""Measure one growing, disposable plain Ahti store on loopback."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import http.client
import json
import os
import random
import subprocess
import sys
import tempfile
import threading
import time

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent/"ahti-compare"))
from compare import REV, configure, counters, local, workload

SERVER = HERE.parent/"ahti-release/target/plain"
CLIENT = HERE/"target/scale_load"
METRICS = set("""append_storage_failures_total hot_records hot_bytes cold_files cold_bytes wal_bytes append_total
    query_total query_rejected_total query_errors_total query_memory_limit_total
    checkpoint_total cold_rollover_total append_phase_duration_seconds_sum""".split())
COUNT = "SELECT COUNT(*) AS n FROM occurrence"
DISTINCT = "SELECT COUNT(DISTINCT payload) AS n FROM occurrence"


def snapshot(group):
    cfg = local.config()
    conn = http.client.HTTPConnection("127.0.0.1", cfg["http_port"], timeout=20)
    try:
        token = cfg["auth"]["principals"][0]["token"]
        conn.request("GET", "/metrics", headers={"Authorization": f"Bearer {token}"})
        resp = conn.getresponse()
        if resp.status != 200:
            raise RuntimeError(f"metrics {resp.status}")
        metrics = {}
        for line in resp.read().decode().splitlines():
            if line.startswith("ahti_") and line[5:].split("{")[0].split()[0] in METRICS:
                key, value = line[5:].split()
                if float(value) or "{" not in key:
                    metrics[key] = float(value)
    finally:
        conn.close()
    cpu = list(map(int, Path("/proc/stat").read_text().splitlines()[0].split()[1:9]))
    return dict(cpu_us=counters(group, "cpu.stat")["usage_usec"],
                current=int((group/"memory.current").read_text()),
                peak=int((group/"memory.peak").read_text()),
                anon=counters(group, "memory.stat")["anon"],
                events=counters(group, "memory.events"), metrics=metrics,
                ticks=sum(cpu), idle=cpu[3]+cpu[4])


def point(n):
    value = n + 1000
    key = "".join("0123456789ABCDEFGHJKMNPQRSTVWXYZ"[(value >> k) & 31]
                  for k in range(125, -1, -5))
    return f"SELECT record_id FROM occurrence WHERE record_id = '{key}'", key


def query(sql, expected):
    try:
        data = local.read(local.request(sql))
    except RuntimeError as err:
        if str(err).startswith("HTTP SQL status "):
            return int(str(err).split()[-1])
        raise
    except (OSError, http.client.HTTPException):
        return 0
    value = data["rows"][0]
    actual = value["record_id"] if isinstance(expected, str) else int(value["n"])
    if data["row_count"] != 1 or actual != expected:
        raise ValueError(f"incorrect result {actual} expected {expected}")
    return 200


def measure(group, out, before, target, seconds):
    print("loading", before, "to", target, flush=True)
    batches = [[] for _ in range(4)]
    retries = [[] for _ in range(4)]
    reads = [[] for _ in range(4)]
    snapshots = {}
    cfg = local.config()
    writer = cfg["auth"]["principals"][1]["token"]
    end_load = threading.Event()
    start = time.monotonic_ns()

    def now():
        return (time.monotonic_ns()-start)//1000

    def capture(label):
        snapshots[label] = snapshot(group)
        snapshots[label]["time_us"] = now()
        with (out/"progress.jsonl").open("a") as log:
            print(json.dumps([target, label, snapshots[label]]), file=log)

    def append(i):
        lo = before + (target-before)*i//4
        hi = before + (target-before)*(i+1)//4
        deadline = None
        delay = 0.25
        with (out/f"{target}-{i}.log").open("x", buffering=1) as log:
            while lo < hi:
                cmd = [CLIENT, str(cfg["ingest"]["grpc_port"]), str(lo), str(hi-lo)]
                with subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                                      text=True, env={"SAVU_WRITER": writer}) as proc:
                    for line in proc.stdout:
                        first, size, latency = map(int, line.split())
                        if first != lo or size != min(1024, hi-lo):
                            raise ValueError("invalid batch")
                        lo += size
                        batches[i].append([now(), first, size, latency])
                        print(*batches[i][-1], file=log)
                        deadline = None
                        delay = 0.25
                    error = proc.stderr.read().strip()
                    code = proc.wait()
                if not code and lo == hi:
                    return
                # Ahti rejects this condition before WAL append. Never replay
                # ambiguous transport failures or other gRPC errors.
                if (not code or lo == hi or 'message: "hot tier at capacity, apply backpressure"'
                        not in error or "Some resource has been exhausted" not in error):
                    raise RuntimeError(f"writer {i} stopped at {lo} of {hi}: {error[:240]}")
                if deadline is None:
                    deadline = time.monotonic()+300
                if time.monotonic()+delay > deadline:
                    raise RuntimeError("hot tier full for five minutes")
                retries[i].append([now(), lo, int(delay*1000)])
                print("backpressure", *retries[i][-1], file=log)
                time.sleep(delay)
                delay = min(5, delay*2)

    def ask(log, pair):
        begin = now()
        status = query(*pair)
        log.append([begin, now()-begin, status])

    mixed = []

    def live_reader():
        rng = random.Random(target)
        while not end_load.is_set():
            lo = now()
            # Sample only IDs covered by a completed acknowledgement.
            batch_list = batches[rng.randrange(4)]
            if batch_list:
                _, first, size, _ = rng.choice(batch_list)
                n = first + rng.randrange(size)
            else:
                n = rng.randrange(before)
            ask(mixed, point(n))
            end_load.wait(max(0, 1-(now()-lo)/1e6))

    capture("start")
    with ThreadPoolExecutor(5) as pool:
        writers = [pool.submit(append, i) for i in range(4)]
        reader = pool.submit(live_reader)
        try:
            while not all(w.done() for w in writers):
                time.sleep(.1)
                if now()-snapshots[next(reversed(snapshots))]["time_us"] >= 20_000_000:
                    total = before + sum(sum(row[2] for row in rows) for rows in batches)
                    capture(f"load-{now()}")
                    print(total, "acknowledged, elapsed", round(now()/1e6, 2), flush=True)
                for w in writers:
                    if w.done():
                        w.result()
        finally:
            end_load.set()
        for w in writers:
            w.result()
        reader.result()
    capture("loaded")
    print("loaded", target, "in", now()/1e6, "s", flush=True)
    record = dict(before=before, target=target, seconds=seconds, batches=batches,
                  mixed=mixed, snapshots=snapshots, reads=reads, retries=retries)
    path = out/f"{target}.json"
    checks = []
    for pair in [(COUNT, target), point(0), point(target//2), point(target-1)]:
        ask(checks, pair)
    record["checks"] = checks
    path.write_text(json.dumps(record))
    print("checks", checks, flush=True)
    accepted = 'append_total{record_kind="occurrence",result="success"}'
    if snapshots["loaded"]["metrics"].get(accepted) != target:
        raise RuntimeError("client and server disagree on the number of records")
    # Keep measuring when even the isolated full scan exceeds the SQL deadline.
    # A non-200 is never recorded as a verified count or successful lookup.

    barrier = threading.Barrier(4)

    def stress(i):
        rng = random.Random(target+i)
        barrier.wait()
        while now() < deadline:
            ask(reads[i], (COUNT, target) if i == 3 else point(rng.randrange(target)))

    with ThreadPoolExecutor(4) as pool:
        capture("ready")
        deadline = now()+seconds*1_000_000
        list(pool.map(stress, range(4)))
    capture("queried")
    path.write_text(json.dumps(record))
    probe = []
    ask(probe, (DISTINCT, target))
    capture("probed")
    after = []
    ask(after, point(target-1))
    capture("after")
    record.update(probe=probe, ready=local.ready(), after=after)
    path.write_text(json.dumps(record, separators=(",", ":"))+"\n")
    print("completed", target, "read samples", list(map(len, reads)), "probe", probe, flush=True)
    if not record["ready"] or after[0][2] != 200:
        raise ValueError("post-probe health check failed")


def run(root, out, pilot):
    configure(root)
    config = local.CONFIG.read_text().replace("201326592", "67108864").replace("268435456", "536870912")
    local.CONFIG.write_text("checkpoint_interval_secs = 120\n" +
                            config.replace("[storage]", "[storage]\ncold_flush_interval_secs = 2"))
    subprocess.run(["systemd-run", "--user", "--collect", "--unit="+local.UNIT,
                    "--working-directory="+str(root), "-p", "MemoryMax=6G", "-p", "MemorySwapMax=0",
                    "-p", "UMask=0077", "-p", "TimeoutStopSec=180s", "-p", "RuntimeMaxSec=6h",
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
        info = dict(revision=REV, server=workload.digest(Path(f"/proc/{pid}/exe")),
                    client=workload.digest(CLIENT), limit=int((group/"memory.max").read_text()),
                    swap=int((group/"memory.swap.max").read_text()), linux=os.uname().release,
                    cpus=os.cpu_count(), start_utc=time.strftime("%FT%TZ", time.gmtime()))
        if info["server"] != workload.digest(SERVER) or info["limit"] != 6<<30 or info["swap"]:
            raise ValueError("unexpected server or limits")
        (out/"build.json").write_text(json.dumps(info, indent=2)+"\n")
        if local.count() != 0:
            raise ValueError("expected an empty store")
        admin, writer = local.config()["auth"]["principals"]
        subprocess.run([CLIENT, str(local.config()["ingest"]["grpc_port"]), "0", "512"],
                       env=dict(SAVU_WRITER=writer["token"], SAVU_ADMIN=admin["token"]), check=True)
        before = 512
        for target in ([100_000] if pilot else [1_000_000, 10_000_000, 100_000_000]):
            measure(group, out, before, target, 3 if pilot else 60)
            before = target
    finally:
        subprocess.run(["systemctl", "--user", "stop", local.UNIT], check=True)


if __name__ == "__main__":
    os.umask(0o077)
    if len(sys.argv) != 2 or sys.argv[1] not in ("pilot", "full"):
        raise SystemExit("use scale.py pilot|full")
    out = Path(tempfile.mkdtemp(prefix=sys.argv[1]+"-", dir=HERE/"target"))
    print(out, flush=True)
    with tempfile.TemporaryDirectory(dir=HERE/"target") as tmp:
        run(Path(tmp), out, sys.argv[1] == "pilot")
