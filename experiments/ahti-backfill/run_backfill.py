"""Make at most one fresh mapping request in place of a yield per completed file."""
import os
from pathlib import Path
import sys
import tempfile
import time
from unittest.mock import patch

from backfill import (ALLOWANCE, AMOUNTS, CHUNK, FRESH, HERE, LOAD, RUNWAY,
                      SECOND, SQL, WORKER, WRITER, plan)
import run_allowance as base
import run_writer
from run_writer import driver, guard, now
from sustained import DRAIN


class Dispatcher(run_writer.Dispatcher):
    def __init__(self, channel, policy, start):
        super().__init__(channel, policy, start)
        self.window = None
        self.attempts = []

    def eligible(self, at):
        if not self.window or not self.events:
            return False
        arm, opened, deadline = self.window
        if arm == "strict" or at >= deadline:
            return False
        if arm == "timed":
            opened = max(opened, deadline-2*SECOND)
            if deadline-at < RUNWAY:
                return False
        # The immediately preceding refusal can only invite a fresh call.
        # It never grants permission to start a mapping.
        begin, end, _, reply = self.events[-1]
        return (begin >= opened and at-end <= FRESH and reply[:3] == ["wait", SQL, 0]
                and reply[3] >= AMOUNTS[WORKER])

    def reserve(self, side):
        q = self.queues
        while True:
            with self.lock:
                at = now()
                if not q.waiting[side] or at >= q.end+DRAIN:
                    return None
                amount = AMOUNTS[side]
                defer = q.defer(side)
                if defer and side == WORKER and self.eligible(at):
                    self.attempts.append(len(self.events))
                    self.window = None  # a refusal also consumes the one attempt
                    defer = False
                reply = (["yield", side] if defer else
                         guard(self.channel, f"reserve {side} {amount}"))
                self.events.append([at, now(), amount, reply])
                if reply[:2] == ["admit", side]:
                    return q.grant(side)
                if reply[0] not in ("yield", "wait") or reply[1] != side:
                    raise RuntimeError("unexpected permit reply")
            time.sleep(.025)


class Writer(base.MeasuredWriter):
    def __init__(self, group, arm):
        super().__init__(group)
        self.arm = arm

    def fill(self, control, size):
        fill = super().fill(control, size)
        fill["opened"] = None
        if len(fill["writes"])*CHUNK == size and not self.live:
            with self.dispatcher.lock:
                fill["opened"] = now()
                self.dispatcher.window = (self.arm, fill["opened"], fill["deadline"])
        return fill


def trial(group, pool, channel, worker, control, policy, condition):
    sizes, arm = condition
    writer = Writer(group, arm)
    with patch.object(run_writer, "Dispatcher", Dispatcher), \
            patch.object(base, "MeasuredWriter", lambda group: writer):
        row = base.trial(group, pool, channel, worker, control, policy, (sizes, 1))
    row.update(arm=arm, attempts=writer.dispatcher.attempts)
    return row


def run(store):
    os.umask(0o077)
    os.sched_setaffinity(0, driver.DRIVER)
    target = HERE / "target"
    target.mkdir(exist_ok=True)
    out = Path(tempfile.mkdtemp(prefix=f"store{store}-", dir=target))
    print(out, flush=True)
    print(driver.preflight(), flush=True)
    with tempfile.TemporaryDirectory(dir=target) as tmp, patch.object(driver.host, "HERE", WRITER), \
            patch.object(driver.run_cache, "HERE", HERE), patch.object(driver.host, "measure", driver.measure), \
            patch.object(driver.sustained, "DURATION", LOAD), patch.object(driver, "ORDER", plan(store)), \
            patch.object(driver.host, "GUARD", ALLOWANCE / "target/guard"), patch.object(driver, "trial", trial):
        driver.host.run(Path(tmp), out)
    print("completed", out, flush=True)


if __name__ == "__main__":
    if sys.argv[1:] not in (["1"], ["2"]):
        raise SystemExit("choose store 1 or 2")
    run(int(sys.argv[1]))
