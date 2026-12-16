"""Compare three dispatch policies and a small guarded lookup on the same host."""
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import socket
import subprocess
import sys
import tempfile
import threading
import time

HERE = Path(__file__).resolve().parent
GUARD = HERE/"target/guard"
sys.path.insert(0, str(HERE.parent/"ahti-creep"))
from measure import N, scale, local, counters, workload, ALLOCATOR

ARMS = ("immediate", "guard", "fixed", "lookup")
ORDER = [[ARMS[(i+j) % 4] for j in (0, 1, 3, 2)] for i in range(4)] * 2


def experiment(group, channel, out):
    scale.METRICS.update(ALLOCATOR)
    clock = time.monotonic_ns()

    def now():
        return (time.monotonic_ns()-clock)//1000

    def command(name):
        channel.write((name+"\n").encode())
        line = channel.readline().decode().split()
        if not line:
            raise RuntimeError("guard unavailable")
        return [line[0], *map(int, line[1:])]

    def snapshot():
        result = scale.snapshot(group)
        result["at"] = now()
        return result

    def point():
        start = now()
        current = int((group/"memory.current").read_text())
        mem = counters(group, "memory.stat")
        return [start, now(), current, mem["anon"], mem["file"]]

    def sample(stop):
        readings = []
        while not stop.is_set():
            readings.append(point())
            stop.wait(.005)
        return readings

    def wait_until(end, seconds):
        remaining = seconds-(now()-end)/1e6
        if remaining > 0:
            time.sleep(remaining)

    def dispatch(pool, policy):
        attempts = []
        guarded = policy in ("guard", "lookup")
        sql = scale.point(N-1) if policy == "lookup" else (scale.DISTINCT, N)
        if guarded:
            deadline = now()+25_000_000
            while True:
                obs = point()
                reply = command("point" if policy == "lookup" else "heavy")
                attempts.append([obs, reply, now()])
                if reply[0] == "admit":
                    break
                if reply[0] != "wait":
                    raise RuntimeError("unexpected response")
                if now() >= deadline:
                    return dict(attempts=attempts, timeout=True)
                time.sleep(.1)
        stop = threading.Event()
        trace = pool.submit(sample, stop)
        try:
            before = point()
            start = now()
            code = scale.query(*sql)
            end = now()
            after = point()
        finally:
            stop.set()
        release = command("release") if guarded else None
        return dict(attempts=attempts, before=before, start=start, code=code, end=end,
                    after=after, release=release, released_at=now(), trace=trace.result())

    admin, writer = local.config()["auth"]["principals"]
    load = subprocess.check_output(
        [scale.CLIENT, str(local.config()["ingest"]["grpc_port"]), "0", str(N)],
        env=dict(SAVU_WRITER=writer["token"], SAVU_ADMIN=admin["token"]), text=True, timeout=600)
    if sum(int(line.split()[1]) for line in load.splitlines()) != N or local.count() != N:
        raise RuntimeError("seed mismatch")
    print("verified seed", N, flush=True)
    time.sleep(20)
    with ThreadPoolExecutor(1) as pool, (out/"trials.jsonl").open("x") as log:
        for block, arms in enumerate(ORDER, 1):
            for arm in arms:
                baseline = snapshot()
                window = command("begin")
                first = dispatch(pool, "guard")
                if first.get("timeout") or first["code"] != 507:
                    raise RuntimeError("unexpected first query")
                response = snapshot()
                if arm == "fixed":
                    wait_until(first["end"], 15)
                second = dispatch(pool, arm)
                post = snapshot()
                end = second.get("end", post["at"])
                wait_until(end, 15)
                settled = snapshot()
                row = dict(block=block, arm=arm, baseline=baseline, window=window, first=first,
                           response=response, second=second, post=post, settled=settled)
                print(json.dumps(row, separators=(",", ":")), file=log, flush=True)
                print(block, arm, second.get("code", "timeout"),
                      "gap s", round((second.get("start", end)-first["end"])/1e6, 3),
                      "attempts", len(second["attempts"]), flush=True)
                wait_until(end, 18)
        if not local.ready() or local.count() != N:
            raise RuntimeError("final health check failed")
        print(json.dumps(dict(ready=True, count=N, final=snapshot())), file=log)


def run(root, out):
    scale.configure(root)
    config = local.CONFIG.read_text().replace("201326592", "67108864").replace("268435456", "536870912")
    local.CONFIG.write_text("checkpoint_interval_secs = 3600\n" +
                            config.replace("[storage]", "[storage]\ncold_flush_interval_secs = 2"))
    # Exec keeps the plain Ahti binary as the main process. The guard shares
    # the service's cgroup and can only be reached inside the private directory.
    launch = "import os,subprocess,sys; subprocess.Popen([sys.argv[1]]); os.execv(sys.argv[2],sys.argv[2:])"
    subprocess.run(["systemd-run", "--user", "--collect", "--unit="+local.UNIT,
                    "--working-directory="+str(root), "-p", "MemoryMax=6G", "-p", "MemorySwapMax=0",
                    "-p", "UMask=0077", "-p", "TimeoutStopSec=180s", "-p", "RuntimeMaxSec=45min",
                    "-p", "NoNewPrivileges=yes", "/usr/bin/env", "-i", "PATH=/usr/bin:/bin",
                    "TOKIO_WORKER_THREADS=4", "RUST_LOG=warn", sys.executable, "-B", "-c",
                    launch, str(GUARD), str(scale.SERVER), "serve", "--config", str(local.CONFIG)], check=True)
    try:
        for _ in range(120):
            if local.ready() and (root/"guard.sock").is_socket():
                break
            time.sleep(.25)
        else:
            raise RuntimeError("readiness timeout")
        cg = subprocess.check_output(["systemctl", "--user", "show", local.UNIT, "-p",
                                      "ControlGroup", "--value"], text=True).strip()
        if not cg.endswith("/"+local.UNIT):
            raise ValueError("unexpected service")
        group = Path("/sys/fs/cgroup")/cg.lstrip("/")
        running = sorted(workload.digest(Path(f"/proc/{pid}/exe"))
                         for pid in (group/"cgroup.procs").read_text().split())
        info = dict(revision=scale.REV, server=workload.digest(scale.SERVER),
                    guard=workload.digest(GUARD), client=workload.digest(scale.CLIENT),
                    limit=int((group/"memory.max").read_text()), swap=int((group/"memory.swap.max").read_text()),
                    linux=os.uname().release, start_utc=time.strftime("%FT%TZ", time.gmtime()))
        if running != sorted([info["server"], info["guard"]]) or info["limit"] != 6<<30 or info["swap"]:
            raise ValueError("unexpected cgroup, executable or limits")
        (out/"build.json").write_text(json.dumps(info, indent=2)+"\n")
        if local.count() != 0:
            raise RuntimeError("expected an empty store")
        with socket.socket(socket.AF_UNIX) as sock:
            sock.settimeout(5)
            sock.connect(str(root/"guard.sock"))
            with sock.makefile("rwb", buffering=0) as channel:
                channel.write(b"begin\n")
                if not channel.readline().startswith(b"begin "):
                    raise RuntimeError("guard could not read cgroup")
                experiment(group, channel, out)
    finally:
        subprocess.run(["systemctl", "--user", "stop", local.UNIT], check=True)


if __name__ == "__main__":
    os.umask(0o077)
    out = Path(tempfile.mkdtemp(prefix="run-", dir=HERE/"target"))
    print(out, flush=True)
    with tempfile.TemporaryDirectory(dir=HERE/"target") as tmp:
        run(Path(tmp), out)
