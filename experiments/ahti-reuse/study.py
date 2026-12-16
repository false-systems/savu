"""Four closed-loop clients, one FIFO and one shared Savu guard."""
from collections import deque
from concurrent.futures import FIRST_COMPLETED, ThreadPoolExecutor, wait
import json
import threading
import time

import os
from pathlib import Path
import socket
import subprocess
import sys
import tempfile

from policy import HEAVY, SMALL, ORDER, decide
from probes import read_probe

HERE = Path(__file__).resolve().parent
SERVER = HERE.parent/"ahti-release/target/probes"
GUARD = HERE.parent/"ahti-queue/target/guard"
sys.path.insert(0, str(HERE.parent/"ahti-queue"))
from workload import N, heavy, host, local, now, point, request, sample, scale, seed

CLIENTS, ROUNDS = 4, 4
QUEUE_US = 45_000_000


def trial(group, pool, channel, arm, block, mix):
    def command(text):
        channel.write((text+"\n").encode())
        reply = channel.readline().decode().split()
        if not reply:
            raise RuntimeError("guard unavailable")
        return [reply[0], *map(int, reply[1:])]

    def snapshot():
        s = scale.snapshot(group)
        s["at"] = now()
        return s

    guarded = arm not in ("one", "two")
    width = {"one":1, "two":2}.get(arm, CLIENTS)
    jobs, events, decisions = [], [], []
    pending = deque()
    active = {}

    def enqueue(client, iteration, at):
        if iteration < ROUNDS:
            pending.append(len(jobs))
            rows = SMALL if mix == "mixed" and client % 2 else HEAVY
            jobs.append(dict(rows=rows, client=client, iteration=iteration, queued=at))

    def done(i):
        job = jobs[i]
        enqueue(job["client"], job["iteration"]+1, now())

    baseline_probe, baseline_wall = read_probe(local.TRACE)
    baseline = [baseline_probe[11], point(group)[2]]
    offset = local.TRACE.stat().st_size
    released_ns = 0
    before = snapshot()
    window = command("begin")
    if window[0] != "begin":
        raise RuntimeError("bad guard handshake")
    stop = threading.Event()
    sampler = pool.submit(sample, group, stop)
    try:
        initial = point(group)
        start = now()
        for client in range(CLIENTS):
            enqueue(client, 0, start)
        while active or pending:
            # Release permits only for HTTP calls that have actually returned.
            finished = sorted((f for f in active if f.done()), key=lambda f:f.result()[1])
            for future in finished:
                i = active.pop(future)
                jobs[i]["reply"] = future.result()
                if guarded:
                    reply = command(f"release {i}")
                    if reply[:2] != ["released", i]:
                        raise RuntimeError("lost permit")
                    released_ns = time.time_ns()
                    events.append([now(), *reply, released_ns])
                done(i)
            blocked = False
            while pending and len(active) < width:
                i = pending[0]
                if now()-jobs[i]["queued"] >= QUEUE_US:
                    jobs[i]["expired"] = now()
                    pending.popleft()
                    done(i)
                    continue
                if guarded:
                    live = [jobs[j]["rows"] for j in active.values()]
                    fresh = released_ns if not live and arm in ("credit", "reuse") else 0
                    probe, wall = read_probe(local.TRACE, fresh)
                    at, current, anon, _ = point(group)
                    amount = decide(arm, jobs[i]["rows"], live, baseline, probe, anon)
                    decisions.append([at, wall, probe, current, anon, amount])
                    if not amount:
                        events.append([now(), "pool", i])
                        blocked = True
                        break
                    reply = command(f"reserve {i} {amount}")
                    events.append([now(), *reply])
                    if reply[0] == "wait":
                        blocked = True
                        break
                    if reply[:2] != ["admit", i]:
                        raise RuntimeError("unexpected grant")
                pending.popleft()
                jobs[i]["dispatch"] = now()
                active[pool.submit(request, jobs[i]["rows"])] = i
            if active:
                wait(active, timeout=.025 if blocked else None, return_when=FIRST_COMPLETED)
            elif blocked:
                time.sleep(.025)
        finish = now()
        last = point(group)
    finally:
        stop.set()
    readings = [initial, *(s for s in sampler.result() if initial[0] < s[0] < last[0]), last]
    after = snapshot()
    read_probe(local.TRACE, time.time_ns())
    with local.TRACE.open("rb") as f:
        f.seek(offset)
        probes = [list(map(int, line.split(b","))) for line in f.read().split(b"\n")[:-1]]
    print(mix, block, arm, "ok", sum(j.get("reply", [0])[-1] == 200 for j in jobs),
          "elapsed", round((finish-start)/1e6, 3), "s, peak growth",
          round((max(s[1] for s in readings)-window[1])/2**20), "MiB", flush=True)
    return dict(block=block, arm=arm, window=window, start=start, finish=finish, jobs=jobs,
                before=before, after=after, events=events, trace=readings, mix=mix,
                baseline=baseline, baseline_probe=baseline_probe, baseline_wall=baseline_wall,
                decisions=decisions, probes=probes)


def measure(group, channel, out):
    seed()
    if scale.query(*heavy(HEAVY)) != 200:
        raise RuntimeError("single-client verification failed")
    time.sleep(18)
    with ThreadPoolExecutor(CLIENTS+1) as pool, (out/"trials.jsonl").open("x") as f:
        for block, arms in enumerate(ORDER, 1):
            # Alternate the panel order so neither workload always runs first.
            for mix in (("heavy", "mixed") if block % 2 else ("mixed", "heavy")):
                for arm in (arms if mix == "heavy" else arms[::-1]):
                    row = trial(group, pool, channel, arm, block, mix)
                    print(json.dumps(row, separators=(",",":")), file=f, flush=True)
                    time.sleep(15)
        if not local.ready() or local.count() != N:
            raise RuntimeError("failed final count")
        print(json.dumps(dict(ready=True, count=N, final=scale.snapshot(group))),file=f)


def run(root, out):
    scale.configure(root)
    local.ENABLE.touch(mode=0o600)
    config = local.CONFIG.read_text().replace("201326592", "67108864").replace("268435456", "536870912")
    local.CONFIG.write_text("checkpoint_interval_secs = 3600\n" +
                            config.replace("[storage]", "[storage]\ncold_flush_interval_secs = 2"))
    # Exec keeps the instrumented Ahti binary as the main process. The guard shares
    # the service's cgroup and can only be reached inside the private directory.
    launch = "import os,subprocess,sys; subprocess.Popen([sys.argv[1]]); os.execv(sys.argv[2],sys.argv[2:])"
    subprocess.run(["systemd-run", "--user", "--collect", "--unit="+local.UNIT,
                    "--working-directory="+str(root), "-p", "MemoryMax=6G", "-p", "MemorySwapMax=0",
                    "-p", "UMask=0077", "-p", "TimeoutStopSec=180s", "-p", "RuntimeMaxSec=45min",
                    "-p", "NoNewPrivileges=yes", "/usr/bin/env", "-i", "PATH=/usr/bin:/bin",
                    "TOKIO_WORKER_THREADS=4", "RUST_LOG=warn", "SAVU_TRACE="+str(local.TRACE),
                    sys.executable, "-B", "-c",
                    launch, str(GUARD), str(SERVER), "serve", "--config", str(local.CONFIG)], check=True)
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
        running = sorted(host.workload.digest(Path(f"/proc/{pid}/exe"))
                         for pid in (group/"cgroup.procs").read_text().split())
        info = dict(revision=scale.REV, server=host.workload.digest(SERVER),
                    guard=host.workload.digest(GUARD), client=host.workload.digest(scale.CLIENT),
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
                measure(group, channel, out)
    finally:
        subprocess.run(["systemctl", "--user", "stop", local.UNIT], check=True)


if __name__ == "__main__":
    os.umask(0o077)
    (HERE/"target").mkdir(exist_ok=True)
    out = Path(tempfile.mkdtemp(prefix="run-", dir=HERE/"target"))
    print(out, flush=True)
    with tempfile.TemporaryDirectory(dir=HERE/"target") as tmp:
        run(Path(tmp), out)
