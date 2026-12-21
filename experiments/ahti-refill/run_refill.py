"""Set the guard once, then change the scratch charge while both queues run."""
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import socket
import tempfile
import threading
import time
from unittest.mock import patch

from refill import HERE, LOAD, MIB, MOVES, ORDER, SECOND, SIZE
import run_cache
import sustained
from run_sustained import (DRIVER, HZ, N, RECOVERY, ROWS, Dispatcher, affinity, clock, cpu,
                           guard, heavy, host, local, now, point, preflight, read_probe, scale, seed)
from workload import counters


def reading(group):
    current = int((group/"memory.current").read_text())
    m = counters(group,"memory.stat")
    return [now(),current,m["anon"],m["file"],m["shmem"]]


def sample(group,stop):
    rows = []
    while not stop.is_set():
        rows.append(reading(group))
        stop.wait(.005)
    return rows


def command(control,kind,action):
    control.write(f"{kind} {action}\n".encode())
    reply = json.loads(control.readline())
    if reply[:2]!=[kind,action] or reply[-1]!=(SIZE if action=="prime" else 0):
        raise RuntimeError("scratch command failed")
    return reply


def trial(group,pool,channel,worker,control,policy,kind):
    settled = preflight()
    idle = reading(group)
    prime = command(control,kind,"prime")
    time.sleep(1)
    before = dict(scale.snapshot(group),at=now())
    _,_,offset = read_probe(local.TRACE)
    begin = clock()
    first = reading(group)
    stop = threading.Event()
    sampler = pool.submit(sample,group,stop)
    moves = []
    try:
        cpus = [cpu(group)]
        start = now()
        driver = Dispatcher(channel,policy,start)
        sql = pool.submit(driver.serve,sustained.SQL)
        other = pool.submit(driver.serve,sustained.WORKER,worker)
        for seconds,action in MOVES:
            time.sleep(max(0,start+seconds*SECOND-now())/SECOND)
            moves.append(command(control,kind,action))
        time.sleep(max(0,start+LOAD-now())/SECOND)
        cpus.append(cpu(group))
        sql.result()
        other.result()
        drained = now()
        snapshot = dict(scale.snapshot(group),at=now())
        cleanup = command(control,kind,"drop")
        time.sleep(RECOVERY/SECOND)
        last = reading(group)
    finally:
        stop.set()
    finish = clock()
    trace = [first,*(s for s in sampler.result() if first[0]<s[0]<last[0]),last]
    after = dict(scale.snapshot(group),at=now())
    _,_,end = read_probe(local.TRACE,finish[1])
    with local.TRACE.open("rb") as f:
        f.seek(offset)
        probes = []
        for line in f.read(end-offset).splitlines():
            p = list(map(int,line.split(b",")))
            probes.append([p[0],p[1],p[12],p[11],p[5],p[2]])
    return dict(preflight=settled,policy=policy,kind=kind,idle=idle,prime=prime,moves=moves,
                cleanup=cleanup,before=before,after=after,snapshot=snapshot,start=start,
                drained=drained,trace=trace,clocks=[begin,finish],probes=probes,
                cpu=cpus,events=driver.events,jobs=driver.jobs)


def measure(group,channel,worker,out):
    if os.sysconf("SC_CLK_TCK")!=HZ:
        raise RuntimeError("unexpected clock")
    for i in range(8):
        if Path(f"/sys/devices/system/cpu/cpu{i}/topology/thread_siblings_list").read_text().strip()!=f"{i},{i+8}":
            raise RuntimeError("unexpected CPU topology")
    affinity(group,pin=True)
    affinity(group)
    seed()
    files = run_cache.cold_store()
    time.sleep(2)
    if scale.query(*heavy(ROWS))!=200:
        raise RuntimeError("warmup failed")
    time.sleep(18)
    with socket.socket(socket.AF_UNIX) as sock, ThreadPoolExecutor(3) as pool, \
            (out/"trials.jsonl").open("x") as f:
        sock.settimeout(15)
        sock.connect(str(local.INSTANCE/"scratch.sock"))
        with sock.makefile("rwb",buffering=0) as control:
            # One calibration for every trial. No further begin commands.
            idle = reading(group)
            prime = command(control,"ram","prime")
            time.sleep(1)
            window = guard(channel,"begin")
            full = reading(group)
            cleanup = command(control,"ram","drop")
            print(json.dumps(dict(idle=idle,prime=prime,window=window,full=full,
                                  cleanup=cleanup,files=files)),file=f,flush=True)
            for policy,kind in ORDER:
                row = trial(group,pool,channel,worker,control,policy,kind)
                print(json.dumps(row,separators=(",",":")),file=f,flush=True)
                print(policy,kind,*map(len,row["jobs"]),flush=True)
                del row
        if not local.ready() or local.count()!=N:
            raise RuntimeError("final health check failed")
        print(json.dumps(dict(ready=True,count=N,final=scale.snapshot(group))),file=f)


if __name__=="__main__":
    os.umask(0o077)
    os.sched_setaffinity(0,DRIVER)
    target = HERE/"target"
    target.mkdir(exist_ok=True)
    out = Path(tempfile.mkdtemp(prefix="run-",dir=target))
    print(out,flush=True)
    print(preflight(),flush=True)
    with tempfile.TemporaryDirectory(dir=target) as tmp, patch.object(host,"HERE",HERE), \
            patch.object(run_cache,"HERE",HERE), patch.object(host,"measure",measure), \
            patch.object(sustained,"DURATION",LOAD):
        host.run(Path(tmp),out)
    print("completed",out,flush=True)
