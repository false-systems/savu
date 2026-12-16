"""Pin only the disposable service and this driver. Keep all attempted pairs."""
from collections import deque
from concurrent.futures import FIRST_COMPLETED, ThreadPoolExecutor, wait
import json
import os
from pathlib import Path
import sys
import tempfile
import threading
import time
from unittest.mock import patch

from design import ATTEMPTS, DRIVER, HZ, MASKS, MAX_BUSY, SERVER, background, schedule

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent/"ahti-reuse"))
import study
from policy import HEAVY, SMALL, LOGICAL, MIB
from study import N, heavy, local, now, point, read_probe, request, sample, scale, seed


def affinity(group, pin=False):
    result = []
    for tid in (group/"cgroup.threads").read_text().split():
        try:
            if pin:
                os.sched_setaffinity(int(tid), SERVER)
            if os.sched_getaffinity(int(tid)) != set(SERVER):
                raise RuntimeError("incorrect service affinity")
            result.append(int(tid))
        except ProcessLookupError:
            continue
    if len(result) < 2 or os.sched_getaffinity(0) != set(DRIVER):
        raise RuntimeError("missing threads or incorrect driver affinity")
    return len(result)


def cpu(group):
    lines = Path("/proc/stat").read_text().splitlines()
    ticks = []
    for mask in MASKS:
        t = [list(map(int, lines[cpu+1].split()[1:9])) for cpu in mask]
        ticks.append([sum(map(sum, t)), sum(sum(r)-r[3]-r[4] for r in t)])
    usage = scale.counters(group, "cpu.stat")
    return dict(at=now(), ticks=ticks, owned_us=[usage["usage_usec"], time.process_time_ns()//1000],
                throttled=usage.get("nr_throttled", 0), threads=affinity(group))


def quiet(group):
    for _ in range(120):
        start = cpu(group)
        time.sleep(1)
        end = cpu(group)
        if max(background(start, end)) <= MAX_BUSY:
            return [start, end]
    raise RuntimeError("host remained busy for two minutes")


def size_trial(group, pool, channel, block, mix):
    # The helper's begin reading supplies the same comparison threshold.
    # No memory or sampler reading participates in the size-only decision.
    jobs, events = [], []
    pending = deque()
    active = {}

    def enqueue(client, iteration, at):
        if iteration < study.ROUNDS:
            pending.append(len(jobs))
            rows = SMALL if mix == "mixed" and client % 2 else HEAVY
            jobs.append(dict(rows=rows, client=client, iteration=iteration, queued=at))

    def advance(i):
        job = jobs[i]
        enqueue(job["client"], job["iteration"]+1, now())

    baseline_probe, baseline_wall = read_probe(local.TRACE)
    baseline = [baseline_probe[11], point(group)[2]]
    offset = local.TRACE.stat().st_size
    before = dict(scale.snapshot(group), at=now())
    channel.write(b"begin\n")
    mode, initial_charge, allowance = channel.readline().split()
    window = [mode.decode(), int(initial_charge), int(allowance)]
    stop = threading.Event()
    sampler = pool.submit(sample, group, stop)
    try:
        initial = point(group)
        start = now()
        for client in range(study.CLIENTS):
            enqueue(client, 0, start)
        while active or pending:
            finished = sorted((f for f in active if f.done()), key=lambda f:f.result()[1])
            for future in finished:
                i = active.pop(future)
                jobs[i]["reply"] = future.result()
                events.append([now(), "released", i])
                advance(i)
            while pending:
                i = pending[0]
                if now()-jobs[i]["queued"] >= study.QUEUE_US:
                    jobs[i]["expired"] = now()
                    pending.popleft()
                    advance(i)
                    continue
                promised = sum(LOGICAL[jobs[j]["rows"]] for j in active.values())
                if promised + LOGICAL[jobs[i]["rows"]] > 256*MIB:
                    events.append([now(), "pool", i])
                    break
                pending.popleft()
                jobs[i]["dispatch"] = now()
                events.append([jobs[i]["dispatch"], "admit", i])
                active[pool.submit(request, jobs[i]["rows"])] = i
            if active:
                wait(active, timeout=.025 if pending else None, return_when=FIRST_COMPLETED)
        finish = now()
        last = point(group)
    finally:
        stop.set()
    readings = [initial, *(s for s in sampler.result() if initial[0] < s[0] < last[0]), last]
    after = dict(scale.snapshot(group), at=now())
    read_probe(local.TRACE, time.time_ns())
    with local.TRACE.open("rb") as f:
        f.seek(offset)
        probes = [list(map(int, line.split(b","))) for line in f.read().split(b"\n")[:-1]]
    return dict(block=block, arm="size", window=window, start=start, finish=finish, jobs=jobs,
                before=before, after=after, events=events, trace=readings, mix=mix,
                baseline=baseline, baseline_probe=baseline_probe, baseline_wall=baseline_wall,
                decisions=[], probes=probes)


def measure(group, channel, out):
    if os.sysconf("SC_CLK_TCK") != HZ:
        raise RuntimeError("unexpected clock tick rate")
    siblings = [Path(f"/sys/devices/system/cpu/cpu{i}/topology/thread_siblings_list").read_text().strip()
                for i in range(8)]
    if siblings != [f"{i},{i+8}" for i in range(8)]:
        raise RuntimeError("unexpected CPU topology")
    affinity(group, pin=True)
    affinity(group)
    meta = dict(siblings=siblings, masks=MASKS, hz=HZ, limit_pct=MAX_BUSY)
    (out/"cpu.json").write_text(json.dumps(meta, indent=2)+"\n")
    seed()
    if scale.query(*heavy(HEAVY)) != 200:
        raise RuntimeError("warmup failed")
    time.sleep(18)
    with ThreadPoolExecutor(study.CLIENTS+1) as pool, (out/"trials.jsonl").open("x") as f:
        for block, mix, order in schedule():
            for attempt in range(1, ATTEMPTS+1):
                clean = True
                for arm in order:
                    pre = quiet(group)
                    a = cpu(group)
                    if arm == "size":
                        row = size_trial(group, pool, channel, block, mix)
                    else:
                        row = study.trial(group, pool, channel, arm, block, mix)
                    b = cpu(group)
                    noise = max(background(a,b))
                    clean &= noise <= MAX_BUSY and a["throttled"] == b["throttled"]
                    row.update(attempt=attempt, quiet=pre, cpu=[a,b])
                    print(json.dumps(row, separators=(",",":")), file=f, flush=True)
                    print(block, mix, arm, attempt, round((row["finish"]-row["start"])/1e6,3),
                          "s, competing CPU %", round(noise,2), flush=True)
                    time.sleep(15)
                if clean:
                    break
        if not local.ready() or local.count() != N:
            raise RuntimeError("final health check failed")
        print(json.dumps(dict(ready=True, count=N, final=scale.snapshot(group))), file=f)


if __name__ == "__main__":
    os.umask(0o077)
    os.sched_setaffinity(0, DRIVER)
    (HERE/"target").mkdir(exist_ok=True)
    out = Path(tempfile.mkdtemp(prefix="run-", dir=HERE/"target"))
    print(out, flush=True)
    with tempfile.TemporaryDirectory(dir=HERE/"target") as tmp, patch.object(study, "measure", measure):
        study.run(Path(tmp), out)
