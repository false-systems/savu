"""Four closed-loop clients, one FIFO and one shared Savu guard."""
from collections import deque
from concurrent.futures import FIRST_COMPLETED, ThreadPoolExecutor, wait
import json
import threading
import time

from workload import HERE, N, heavy, launch, local, now, point, request, sample, scale, seed

ARMS = ("direct", "one", "two", "savu")
ORDER = [[ARMS[(i+j) % 4] for j in (0, 1, 3, 2)] for i in range(4)] * 2
CLIENTS, ROUNDS = 4, 4
ROWS = 131072
RESERVE = 224 << 20
QUEUE_US = 45_000_000


def trial(group, pool, channel, arm, block):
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

    guarded = arm == "savu"
    width = {"one":1, "two":2}.get(arm, CLIENTS)
    jobs, events = [], []
    pending = deque()
    active = {}

    def enqueue(client, iteration, at):
        if iteration < ROUNDS:
            pending.append(len(jobs))
            jobs.append(dict(client=client, iteration=iteration, queued=at))

    def done(i):
        job = jobs[i]
        enqueue(job["client"], job["iteration"]+1, now())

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
                    events.append([now(), *reply])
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
                    reply = command(f"reserve {i} {RESERVE}")
                    events.append([now(), *reply])
                    if reply[0] == "wait":
                        blocked = True
                        break
                    if reply[:2] != ["admit", i]:
                        raise RuntimeError("unexpected grant")
                pending.popleft()
                jobs[i]["dispatch"] = now()
                active[pool.submit(request, ROWS)] = i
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
    print(block, arm, "ok", sum(j.get("reply", [0])[-1] == 200 for j in jobs),
          "elapsed", round((finish-start)/1e6, 3), "s, peak growth",
          round((max(s[1] for s in readings)-window[1])/2**20), "MiB", flush=True)
    return dict(block=block, arm=arm, window=window, start=start, finish=finish, jobs=jobs,
                before=before, after=after, events=events, trace=readings)


def measure(group, channel, out):
    seed()
    if scale.query(*heavy(ROWS)) != 200:
        raise RuntimeError("single-client verification failed")
    time.sleep(18)
    with ThreadPoolExecutor(CLIENTS+1) as pool, (out/"trials.jsonl").open("x") as f:
        for block, arms in enumerate(ORDER, 1):
            for arm in arms:
                row = trial(group, pool, channel, arm, block)
                print(json.dumps(row, separators=(",",":")), file=f, flush=True)
                time.sleep(15)
        if not local.ready() or local.count() != N:
            raise RuntimeError("failed final count")
        print(json.dumps(dict(ready=True, count=N, final=scale.snapshot(group))),file=f)


if __name__ == "__main__":
    launch("bench", measure, HERE/"target/guard")
