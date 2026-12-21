"""Choose the mapping size before asking Savu. Always charge the actual size."""
import json
import sys
import time
from unittest.mock import patch

from sizing import AMOUNTS, FRESH, HERE, MIB, RUNWAY, SECOND, SQL, WORKER, plan
import run_backfill as previous
from run_backfill import trial as timed_trial
from run_writer import driver, guard, now
from run_sustained import change
from sustained import DRAIN, HOLD


class Dispatcher(previous.Dispatcher):
    def __init__(self, channel, policy, start, arm):
        super().__init__(channel, policy, start)
        self.arm = arm
        self.regular = (64 if arm == "small_all" else 128)*MIB

    def extra(self, at):
        if not self.window or not self.events:
            return None
        _, opened, deadline = self.window
        begin, end, _, reply = self.events[-1]
        if (begin < max(opened, deadline-2*SECOND) or deadline-at < RUNWAY
                or at-end > FRESH or reply[:3] != ["wait", SQL, 0] or reply[3] < 64*MIB):
            return None
        room = reply[3]
        if self.arm == "large":
            return 128*MIB if room >= 128*MIB else None
        if self.arm == "adaptive" and room >= 128*MIB:
            return 128*MIB
        return 64*MIB

    def reserve(self, side):
        q = self.queues
        while True:
            with self.lock:
                at = now()
                if not q.waiting[side] or at >= q.end+DRAIN:
                    return None
                amount = self.regular if side == WORKER else AMOUNTS[SQL]
                defer = q.defer(side)
                extra = self.extra(at) if defer and side == WORKER else None
                if extra:
                    self.attempts.append(len(self.events))
                    self.window = None
                    amount = extra
                    defer = False
                reply = (["yield", side] if defer else
                         guard(self.channel, f"reserve {side} {amount}"))
                self.events.append([at, now(), amount, reply])
                if reply[:2] == ["admit", side]:
                    if side == WORKER:
                        self.granted = amount
                    return q.grant(side)
                if reply[0] not in ("yield", "wait") or reply[1] != side:
                    raise RuntimeError("unexpected permit reply")
            time.sleep(.025)

    def serve(self, side, worker=None):
        if side == SQL:
            return super().serve(side)
        while (arrival := self.reserve(side)) is not None:
            dispatch = now()
            load = change(worker, self.granted//MIB)
            result = [load, change(worker, 0, load[2]+HOLD)]
            with self.lock:
                at = now()
                reply = guard(self.channel, f"release {side}")
                done = now()
                if reply[:2] != ["released", side]:
                    raise RuntimeError("lost mapping permit")
                self.events.append([at, done, 0, reply])
                self.jobs[side].append([arrival, dispatch, result, done])
                self.queues.finish(side, done)


def cache(worker, amount):
    worker.write(f"cache {amount}\n".encode())
    reply = json.loads(worker.readline())
    if reply[0] != amount:
        raise RuntimeError("wrong cache response")
    return reply


def trial(group, pool, channel, worker, control, policy, condition):
    sizes, target, arm = condition
    start = driver.reading(group)
    amount = max(0, target-round((start[3]-start[4])/MIB))
    added = cache(worker, amount)
    try:
        def make(channel, policy, start):
            return Dispatcher(channel, policy, start, arm)
        with patch.object(previous, "Dispatcher", make):
            row = timed_trial(group, pool, channel, worker, control, policy, (sizes, "timed"))
    finally:
        removed = cache(worker, -1)
    time.sleep(.25)
    row.update(sizing=arm, cache=dict(target=target, before=start, added=added, removed=removed,
                                     after=driver.reading(group)))
    return row


if __name__ == "__main__":
    if sys.argv[1:] not in (["1"], ["2"]):
        raise SystemExit("choose store 1 or 2")
    with patch.object(previous, "HERE", HERE), patch.object(previous, "WRITER", HERE), \
            patch.object(previous, "plan", plan), patch.object(previous, "trial", trial):
        previous.run(int(sys.argv[1]))
