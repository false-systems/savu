"""Matched FIFO bursts with one independent allocator in the same cgroup."""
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

from plan import CLIENTS, HORIZON, JOBS, ROWS, SCENARIOS, SWITCH, schedule

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent/"ahti-size"))
from bench import DRIVER, HZ, MASKS, affinity, cpu, study
from design import background
from study import (GUARD, SERVER, N, heavy, host, local, now, point, read_probe, request,
                   sample, scale, seed)
from policy import HEAVY, PHYSICAL, decide


def preflight():
    # Let unrelated host work drain before seeding or starting another burst.
    # The independent worker applies the experimental pressure only afterwards.
    start = now()
    while True:
        def pressure(resource, kind):
            lines = Path("/proc/pressure", resource).read_text().splitlines()
            return float(next(line for line in lines if line.startswith(kind+" ")).split()[1].split("=")[1])

        free = next(int(line.split()[1]) for line in Path("/proc/meminfo").read_text().splitlines()
                    if line.startswith("MemAvailable:"))
        cpu_some = pressure("cpu", "some")
        memory_full = pressure("memory", "full")
        if memory_full <= 3 and free >= 4*1024*1024:
            return dict(wait_us=now()-start, available_kib=free, cpu_some=cpu_some, memory_full=memory_full)
        if now()-start >= 900_000_000:
            raise RuntimeError("sustained host pressure")
        time.sleep(3)


def guard(channel, text):
    channel.write((text+"\n").encode())
    kind, *values = channel.readline().decode().split()
    return [kind, *map(int,values)]


def change(worker, amount, at=0):
    time.sleep(max(0, at-now())/1e6)
    worker.write(f"{amount}\n".encode())
    return json.loads(worker.readline())


def trial(group, pool, channel, worker, block, case, arm):
    initial, next_size = SCENARIOS[case]
    before = dict(scale.snapshot(group), at=now())
    base, wall, offset = read_probe(local.TRACE)
    baseline = [base[11], point(group)[2]]
    window = guard(channel, "begin")
    if window[0] != "begin" or window[1] > 3 << 30:
        raise RuntimeError("unexpected charge before pressure")
    first = point(group)
    stop = threading.Event()
    sampler = pool.submit(sample, group, stop)
    try:
        moves = [change(worker, initial)]
        loaded = point(group)
        a = cpu(group)
        start = now()
        deadline = start+HORIZON
        transition = None
        if next_size is not None:
            transition = pool.submit(change, worker, next_size, start+SWITCH)
        attempts, jobs = [], []
        released_ns = 0
        # A heavy call weighs 144 MiB in a 256 MiB pool. All three policies
        # therefore run at most one. Closed-loop clients rejoin in FIFO order.
        while len(jobs) < JOBS and now() < deadline:
            i = len(jobs)
            arrival = start if i < CLIENTS else jobs[i-CLIENTS]["done"]
            if arm != "size":
                telemetry = None
                amount = PHYSICAL[ROWS]
                if arm == "reuse":
                    probe, read_ns, _ = read_probe(local.TRACE, released_ns)
                    anon = point(group)[2]
                    telemetry = [probe, read_ns, anon]
                    amount = decide("reuse", ROWS, [], baseline, probe, anon)
                check_at = now()
                if check_at >= deadline:
                    break
                reply = guard(channel, f"reserve {i} {amount}") if amount else ["pool", i]
                attempts.append([i,check_at,now(),amount,telemetry,reply])
                if reply[0] in ("wait","pool"):
                    time.sleep(min(.025, max(0,deadline-now())/1e6))
                    continue
                if reply != ["admit", i, amount]:
                    raise RuntimeError("bad reservation")
            dispatch = now()
            result = request(ROWS)
            release = None
            if arm != "size":
                release = guard(channel, f"release {i}")
                released_ns = time.time_ns()
                if release != ["released",i,0]:
                    raise RuntimeError("bad release")
            jobs.append(dict(queued=arrival, dispatch=dispatch, reply=result,
                             release=release, released_ns=released_ns, done=now()))
        finish = now()
        b = cpu(group)
        if transition:
            moves.append(transition.result())
        last = point(group)
    finally:
        stop.set()
    trace = [first, *(s for s in sampler.result() if first[0]<s[0]<last[0]), last]
    unload = change(worker, 0)
    after = dict(scale.snapshot(group), at=now())
    read_probe(local.TRACE, time.time_ns())
    with local.TRACE.open("rb") as f:
        f.seek(offset)
        probes = [list(map(int, line.split(b","))) for line in f.read().split(b"\n")[:-1]]
    peak = (max(loaded[1], max(s[1] for s in trace))-window[1])/2**20
    print(block, case, arm, len(jobs), "calls", round((finish-start)/1e6,3), "s",
          round(peak,1), "MiB, competing CPU %", round(max(background(a,b)),1), flush=True)
    return dict(block=block, case=case, arm=arm, start=start, finish=finish, window=window,
                before=before, after=after, baseline=baseline, baseline_probe=base,
                baseline_wall=wall, probes=probes, trace=trace, moves=moves, loaded=loaded,
                unload=unload, cpu=[a,b], attempts=attempts, jobs=jobs)


def measure(group, channel, worker, out):
    if HEAVY != ROWS or os.sysconf("SC_CLK_TCK") != HZ:
        raise RuntimeError("unexpected query or clock")
    for i in range(8):
        if Path(f"/sys/devices/system/cpu/cpu{i}/topology/thread_siblings_list").read_text().strip() != f"{i},{i+8}":
            raise RuntimeError("unexpected CPU topology")
    affinity(group, pin=True)
    affinity(group)
    seed()
    if scale.query(*heavy(ROWS)) != 200:
        raise RuntimeError("warmup failed")
    time.sleep(18)
    with ThreadPoolExecutor(2) as pool, (out/"trials.jsonl").open("x") as f:
        for block, case, arm in schedule():
            settled = preflight()
            row = trial(group, pool, channel, worker, block, case, arm)
            row["preflight"] = settled
            print(json.dumps(row, separators=(",",":")), file=f, flush=True)
            time.sleep(15)
        if not local.ready() or local.count() != N:
            raise RuntimeError("final health check failed")
        print(json.dumps(dict(ready=True, count=N, final=scale.snapshot(group))),file=f)


def run(root, out):
    scale.configure(root)
    local.ENABLE.touch(mode=0o600)
    config = local.CONFIG.read_text().replace("201326592", "67108864").replace("268435456", "536870912")
    local.CONFIG.write_text("checkpoint_interval_secs = 3600\n" +
                            config.replace("[storage]", "[storage]\ncold_flush_interval_secs = 2"))
    # Exec keeps the instrumented Ahti binary as the main process. The guard shares
    # the service's cgroup and can only be reached inside the private directory.
    launch = ("import os,subprocess,sys; subprocess.Popen([sys.argv[1]]); "
              "subprocess.Popen([sys.executable,'-B',sys.argv[2]]); os.execv(sys.argv[3],sys.argv[3:])")
    subprocess.run(["systemd-run", "--user", "--collect", "--unit="+local.UNIT,
                    "--working-directory="+str(root), "-p", "MemoryMax=6G", "-p", "MemorySwapMax=0",
                    "-p", "UMask=0077", "-p", "TimeoutStopSec=180s", "-p", "RuntimeMaxSec=45min",
                    "-p", "NoNewPrivileges=yes", "/usr/bin/env", "-i", "PATH=/usr/bin:/bin",
                    "TOKIO_WORKER_THREADS=4", "RUST_LOG=warn", "SAVU_TRACE="+str(local.TRACE),
                    sys.executable, "-B", "-c",
                    launch, str(GUARD), str(HERE/"worker.py"), str(SERVER), "serve", "--config", str(local.CONFIG)], check=True)
    try:
        for _ in range(120):
            if local.ready() and (root/"guard.sock").is_socket() and (root/"pressure.sock").is_socket():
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
        info = dict(worker=host.workload.digest(HERE/"worker.py"), masks=MASKS, hz=HZ,
                    revision=scale.REV, server=host.workload.digest(SERVER),
                    guard=host.workload.digest(GUARD), client=host.workload.digest(scale.CLIENT),
                    limit=int((group/"memory.max").read_text()), swap=int((group/"memory.swap.max").read_text()),
                    linux=os.uname().release, start_utc=time.strftime("%FT%TZ", time.gmtime()))
        if running != sorted([info["server"], info["guard"], host.workload.digest(Path(sys.executable))]) or info["limit"] != 6<<30 or info["swap"]:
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
                with socket.socket(socket.AF_UNIX) as pressure:
                    pressure.settimeout(10)
                    pressure.connect(str(root/"pressure.sock"))
                    with pressure.makefile("rwb", buffering=0) as worker:
                        measure(group, channel, worker, out)
    finally:
        subprocess.run(["systemctl", "--user", "stop", local.UNIT], check=True)


if __name__ == "__main__":
    os.umask(0o077)
    os.sched_setaffinity(0, DRIVER)
    (HERE/"target").mkdir(exist_ok=True)
    out = Path(tempfile.mkdtemp(prefix="run-", dir=HERE/"target"))
    print(out, flush=True)
    print("preflight", preflight(), flush=True)
    with tempfile.TemporaryDirectory(dir=HERE/"target") as tmp:
        run(Path(tmp), out)
