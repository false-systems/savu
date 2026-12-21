"""Run a balanced, single-waiter comparison in private Ahti services."""
import os
from pathlib import Path
import sys
import tempfile
import threading
import time
from unittest.mock import patch

from recheck import (CHUNK, FILE, HERE, INTERVAL, MASKS, MIB, PAGE, QUERY, QUIET,
                     RETRY, RUNWAY, SECOND, SQL, WORKER, WORKER_DIR, background_mib, budget,
                     decide, plan)
from run_deficit import bench, design, driver, file_command, now, previous
from run_sizing import cache
from run_stable import settle
from run_sustained import change, guard, request


def until(at):
    time.sleep(max(0, at-now())/SECOND)


def publish(group, control, call, base):
    writes = []
    for i in range(FILE//CHUNK):
        if call(2, CHUNK)[0] != "admit":
            raise RuntimeError("scratch append refused")
        length = (i+1)*CHUNK
        command = file_command(control, "append", length)
        first = settle(group, base+length)
        until(first[0]+INTERVAL)
        second = settle(group, base+length)
        call(2, 0)
        writes.append([command, first, second])
    return writes


def run_window(group, pool, channel, worker, control, arm, gap, hold):
    events = []

    def call(side, size):
        at = now()
        cmd = f"reserve {side} {size}" if size else f"release {side}"
        reply = guard(channel, cmd)
        events.append([at, now(), size, reply])
        if reply[1] != side or reply[0] not in (("admit", "wait") if size else ("released",)):
            raise RuntimeError("invalid permit response")
        return reply

    base = settle(group, 0)
    added = cache(worker, background_mib(base[1], gap))
    offset = added[0]*MIB
    settle(group, offset)
    running = threading.Event()
    sampler = pool.submit(driver.sample, group, running)
    try:
        writes = publish(group, control, call, offset)
        mapping = []
        if hold:
            if call(WORKER, CHUNK)[0] != "admit":
                raise RuntimeError("worker refused")
            mapping.append(change(worker, CHUNK//MIB))
        cpu = [bench.cpu(group)]
        start = now()
        deadline = start+SECOND
        # The cutoff stays independent of SQL execution and retries.
        control_lock = threading.Lock()

        def drop():
            until(deadline)
            with control_lock:
                result = file_command(control, "release")
            cpu.append(bench.cpu(group))
            return result

        cleanup = pool.submit(drop)
        pending = bool(hold)
        decision = None
        first = True
        while True:
            if now() > deadline+5*SECOND:
                raise RuntimeError("SQL did not drain")
            returned = pending and now() >= start+hold*1000
            if returned:
                mapping.append(change(worker, 0))
                call(WORKER, 0)
                pending = False
            reply = call(SQL, QUERY)
            if reply[0] == "admit":
                if pending:
                    raise RuntimeError("initial pressure too low for the controlled trial")
                break
            if (first and not pending) or returned:
                with control_lock:
                    at = now()
                    if deadline-at >= RUNWAY:
                        amount = decide(arm, reply, returned, deadline-at)
                        cmd = file_command(control, f"trim{amount}", FILE-amount)
                        decision = [len(events)-1, at, amount, cmd]
            first = False
            wake = events[-1][1]+RETRY
            until(min(wake, start+hold*1000) if pending else wake)
        answer = request(driver.ROWS)
        call(SQL, 0)
        drop_cmd = cleanup.result()
        settle(group, offset)
    finally:
        running.set()
        trace = sampler.result()
    removed = cache(worker, -1)
    settle(group, 0)
    if answer[2] != 200:
        raise RuntimeError("incorrect SQL response")
    return dict(arm=arm, gap=gap, hold=hold, base=base, added=added, removed=removed,
                writes=writes, mapping=mapping, start=start, events=events, decision=decision,
                cpu=cpu, drop=drop_cmd, answer=answer, trace=trace)


def block(group, pool, channel, worker, control, policy, condition):
    gap, hold, arms = condition
    screen = []
    for _ in range(8):
        a = bench.cpu(group)
        time.sleep(1)
        b = bench.cpu(group)
        screen.append([a, b])
        if max(design.background(a, b)) <= QUIET:
            break
    before = driver.scale.snapshot(group)
    windows = []
    for arm in arms:
        windows.append(run_window(group, pool, channel, worker, control, arm, gap, hold))
    after = driver.scale.snapshot(group)
    print("finishes", [w["events"][-1][1]-w["start"] for w in windows],
          "busy %", [round(max(design.background(*w["cpu"]))) for w in windows], flush=True)
    return dict(before=before, after=after, screen=screen, windows=windows,
                jobs=[[w["answer"] for w in windows], [w["mapping"] for w in windows if w["mapping"]]])


def run(store):
    os.umask(0o077)
    os.sched_setaffinity(0, MASKS[1])
    target = HERE/"target"
    target.mkdir(exist_ok=True)
    out = Path(tempfile.mkdtemp(prefix=f"store{store}-", dir=target))
    print(out, driver.preflight(), flush=True)
    # Reuse the refill harness's seeding, calibration and final store checks.
    def trial(group, pool, channel, worker, control, policy, condition):
        margin = guard(channel, f"budget {MIB}")
        if margin != budget(1):
            raise RuntimeError("wrong guard margin")
        return dict(block(group, pool, channel, worker, control, policy, condition), budget=margin)
    with tempfile.TemporaryDirectory(dir=target) as tmp, patch.object(driver.host, "HERE", WORKER_DIR), \
            patch.object(driver.run_cache, "HERE", HERE), patch.object(driver.host, "measure", driver.measure), \
            patch.object(driver, "ORDER", [("recheck", c) for c in plan(store)]), \
            patch.object(driver.host, "GUARD", previous.ALLOWANCE/"target/guard"), \
            patch.object(driver, "trial", trial), patch.object(bench, "DRIVER", MASKS[1]), \
            patch.object(bench, "MASKS", MASKS), patch.object(design, "MASKS", MASKS), \
            patch.object(driver.host, "MASKS", MASKS):
        driver.host.run(Path(tmp), out)
    print("completed", out, flush=True)


if __name__ == "__main__":
    if sys.argv[1:] not in (["1"], ["2"]) or os.sysconf("SC_PAGE_SIZE") != PAGE:
        raise SystemExit("choose store 1 or 2 on a host with 4 KiB pages")
    run(int(sys.argv[1]))
