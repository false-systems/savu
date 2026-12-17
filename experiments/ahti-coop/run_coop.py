"""Share one Savu guard between a SQL queue and a separate mapping process."""
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import tempfile
import threading
import time
from unittest.mock import patch

from cooperation import (CLIENTS, HOLD, HORIZON, JOBS, MAPPING, MIB, QUERY, ROWS,
                         SWITCH, TIMEOUT, WORKER, give_way, schedule)
import run_pressure as host
from run_pressure import (DRIVER, HZ, N, affinity, change, cpu, guard, heavy, local,
                          now, point, preflight, request, sample, scale, seed)


class Dispatcher:
    """Serialize guard commands only. HTTP and mapping run outside the lock."""

    def __init__(self, channel, arm, start):
        self.channel = channel
        self.arm = arm
        self.start = start
        self.lock = threading.Lock()
        self.events = []
        self.admitted = False

    def acquire(self, i, amount):
        while True:
            with self.lock:
                at = now()
                if at >= self.start + TIMEOUT:
                    return False
                if i != WORKER and give_way(self.arm, at, self.start+SWITCH, self.admitted):
                    reply = ["yield", i]
                else:
                    reply = guard(self.channel, f"reserve {i} {amount}")
                self.events.append([at, now(), amount, reply])
                if reply[:2] == ["admit", i]:
                    if i == WORKER:
                        self.admitted = True
                    return True
                if reply[0] not in ("wait", "yield") or reply[1] != i:
                    raise RuntimeError("unexpected guard response")
            time.sleep(.025)

    def release(self, i):
        with self.lock:
            at = now()
            reply = guard(self.channel, f"release {i}")
            self.events.append([at, now(), 0, reply])
            if reply[:2] != ["released", i]:
                raise RuntimeError("lost permit")

    def allocate(self, worker):
        time.sleep(max(0, self.start+SWITCH-now())/1e6)
        guarded = self.arm != "independent"
        if guarded and not self.acquire(WORKER, MAPPING):
            return []
        mapping = change(worker, MAPPING//MIB)
        # Keep the original pressure through the five-second observation.
        end = max(self.start+HORIZON, mapping[2]+HOLD)
        unload = change(worker, 0, end)
        if guarded:
            self.release(WORKER)
        return [mapping, unload]


def trial(group, pool, channel, worker, block, arm):
    before = dict(scale.snapshot(group), at=now())
    window = guard(channel, "begin")
    if window[0] != "begin" or window[1] > 3 << 30:
        raise RuntimeError("unexpected charge before pressure")
    first = point(group)
    stop = threading.Event()
    sampler = pool.submit(sample, group, stop)
    try:
        a = cpu(group)
        start = now()
        queue = Dispatcher(channel, arm, start)
        allocation = pool.submit(queue.allocate, worker)
        jobs = []
        for i in range(JOBS):
            queued = start if i < CLIENTS else jobs[i-CLIENTS]["done"]
            if not queue.acquire(i, QUERY):
                break
            dispatch = now()
            reply = request(ROWS)
            queue.release(i)
            jobs.append(dict(queued=queued, dispatch=dispatch, reply=reply, done=now()))
        moves = allocation.result()
        finish = now()
        b = cpu(group)
        last = point(group)
    finally:
        stop.set()
    trace = [first, *(s for s in sampler.result() if first[0]<s[0]<last[0]), last]
    after = dict(scale.snapshot(group), at=now())
    peak = (max(s[1] for s in trace)-window[1])/MIB
    delay = (moves[0][1]-start-SWITCH)/1e6 if moves else None
    print(block, arm, len(jobs), "queries, worker delay", delay, "s,",
          round((finish-start)/1e6,3), "s total,", round(peak,1), "MiB", flush=True)
    return dict(block=block, arm=arm, start=start, finish=finish, window=window,
                before=before, after=after, trace=trace, moves=moves, cpu=[a,b],
                events=queue.events, jobs=jobs)


def measure(group, channel, worker, out):
    if os.sysconf("SC_CLK_TCK") != HZ:
        raise RuntimeError("unexpected clock")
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
        for block, arm in schedule():
            settled = preflight()
            row = trial(group, pool, channel, worker, block, arm)
            row["preflight"] = settled
            print(json.dumps(row, separators=(",",":")), file=f, flush=True)
            time.sleep(15)
        if not local.ready() or local.count() != N:
            raise RuntimeError("final health check failed")
        print(json.dumps(dict(ready=True, count=N, final=scale.snapshot(group))),file=f)


if __name__ == "__main__":
    os.umask(0o077)
    os.sched_setaffinity(0, DRIVER)
    target = Path(__file__).resolve().parent/"target"
    target.mkdir(exist_ok=True)
    out = Path(tempfile.mkdtemp(prefix="run-", dir=target))
    print(out, flush=True)
    print("preflight", preflight(), flush=True)
    # Reuse the pressure study's service setup and cleanup without changing
    # its archived sources or the worker executable.
    with tempfile.TemporaryDirectory(dir=target) as tmp, patch.object(host, "measure", measure):
        host.run(Path(tmp), out)
