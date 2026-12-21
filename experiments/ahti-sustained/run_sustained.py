"""Run three fixed-duration SQL/worker windows, then drain and observe idle charge."""
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import tempfile
import threading
import time
from unittest.mock import patch

from sustained import (AMOUNTS, CHUNK, DRAIN, HERE, HOLD, MIB, POLICIES,
                       Queues, RECOVERY, ROWS, SECOND, SQL, WORKER)
from fairness import HERE as WORKER_DIR
import run_pressure as host
from run_pressure import (DRIVER, HZ, N, affinity, change, cpu, guard, heavy, local,
                          now, point, preflight, read_probe, request, sample, scale, seed)


class Dispatcher:
    def __init__(self, channel, policy, start):
        self.queues = Queues(policy,start)
        self.lock = threading.Lock()
        self.channel = channel
        self.events = []
        self.jobs = [[],[]]

    def reserve(self, side):
        q = self.queues
        while True:
            with self.lock:
                at = now()
                if not q.waiting[side] or at >= q.end+DRAIN:
                    return None
                amount = AMOUNTS[side]
                reply = (["yield",side] if q.defer(side) else
                         guard(self.channel,f"reserve {side} {amount}"))
                self.events.append([at,now(),amount,reply])
                if reply[:2] == ["admit",side]:
                    return q.grant(side)
                if reply[0] not in ("yield","wait") or reply[1] != side:
                    raise RuntimeError("unexpected permit reply")
            time.sleep(.025)

    def serve(self, side, worker=None):
        while (arrival := self.reserve(side)) is not None:
            dispatch = now()
            if side == SQL:
                result = request(ROWS)
            else:
                load = change(worker, CHUNK//MIB)
                result = [load,change(worker,0,load[2]+HOLD)]
            with self.lock:
                at = now()
                reply = guard(self.channel,f"release {side}")
                done = now()
                if reply[:2] != ["released",side]:
                    raise RuntimeError("lost permit")
                self.events.append([at,done,0,reply])
                self.jobs[side].append([arrival,dispatch,result,done])
                self.queues.finish(side,done)


def clock():
    return [time.monotonic_ns(), time.time_ns(), time.monotonic_ns()]


def trial(group, pool, channel, worker, policy, progress):
    before = dict(scale.snapshot(group),at=now())
    _, _, offset = read_probe(local.TRACE)
    begin = clock()
    window = guard(channel,"begin")
    if window[0] != "begin" or window[1] > 3<<30:
        raise RuntimeError("unexpected initial charge")
    first = point(group)
    stop = threading.Event()
    sampler = pool.submit(sample,group,stop)
    try:
        cpus = [cpu(group)]
        start = now()
        driver = Dispatcher(channel,policy,start)
        sql = pool.submit(driver.serve,SQL)
        other = pool.submit(driver.serve,WORKER,worker)
        next_tick = start
        while next_tick < driver.queues.end:
            next_tick += 30*SECOND
            time.sleep(max(0,next_tick-now())/SECOND)
            for future in (sql,other):
                if future.done():
                    future.result()
            cpus.append(cpu(group))
            reading = point(group)
            print(policy,(next_tick-start)//SECOND,*map(len,driver.jobs),
                  round((reading[1]-window[1])/MIB,2),file=progress,flush=True)
        sql.result()
        other.result()
        drained = now()
        snapshot = dict(scale.snapshot(group),at=now())
        time.sleep(RECOVERY/SECOND)
        last = point(group)
    finally:
        stop.set()
    finish = clock()
    trace = [first,*(s for s in sampler.result() if first[0]<s[0]<last[0]),last]
    after = dict(scale.snapshot(group),at=now())
    _, _, end = read_probe(local.TRACE,finish[1])
    with local.TRACE.open("rb") as f:
        f.seek(offset)
        probes = []
        for line in f.read(end-offset).splitlines():
            p = list(map(int,line.split(b",")))
            probes.append([p[0],p[1],p[12],p[11],p[5],p[2]])
    return dict(policy=policy,window=window,before=before,after=after,snapshot=snapshot,
                start=start,drained=drained,trace=trace,clocks=[begin,finish],probes=probes,
                cpu=cpus,events=driver.events,jobs=driver.jobs)


def measure(group,channel,worker,out):
    if os.sysconf("SC_CLK_TCK") != HZ:
        raise RuntimeError("unexpected clock")
    for i in range(8):
        if Path(f"/sys/devices/system/cpu/cpu{i}/topology/thread_siblings_list").read_text().strip() != f"{i},{i+8}":
            raise RuntimeError("unexpected CPU topology")
    affinity(group,pin=True)
    affinity(group)
    seed()
    if scale.query(*heavy(ROWS)) != 200:
        raise RuntimeError("warmup failed")
    time.sleep(18)
    with ThreadPoolExecutor(3) as pool, (out/"progress").open("x") as progress, \
            (out/"trials.jsonl").open("x") as f:
        for policy in POLICIES:
            settled = preflight()
            row = trial(group,pool,channel,worker,policy,progress)
            row["preflight"] = settled
            print(json.dumps(row,separators=(",",":")),file=f,flush=True)
            del row
        if not local.ready() or local.count() != N:
            raise RuntimeError("final health check failed")
        print(json.dumps(dict(ready=True,count=N,final=scale.snapshot(group))),file=f)


if __name__ == "__main__":
    os.umask(0o077)
    os.sched_setaffinity(0,DRIVER)
    target = HERE/"target"
    target.mkdir(exist_ok=True)
    out = Path(tempfile.mkdtemp(prefix="run-",dir=target))
    print(out,flush=True)
    print("preflight",preflight(),flush=True)
    with tempfile.TemporaryDirectory(dir=target) as tmp, \
            patch.object(host,"HERE",WORKER_DIR), patch.object(host,"measure",measure):
        host.run(Path(tmp),out)
    print("completed",out,flush=True)
