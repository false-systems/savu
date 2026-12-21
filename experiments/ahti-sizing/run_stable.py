"""Repeat the sizing comparison while holding a separate memfd through recovery."""
import time
from unittest.mock import patch

from stable_plan import HERE, PLAN, STABLE, shift
from run_sizing import Dispatcher, MIB, cache, driver, previous, timed_trial


def settle(group, expected):
    for _ in range(100):
        p = driver.reading(group)
        if p[4] == expected:
            return p
        time.sleep(.025)
    raise RuntimeError("background shmem did not settle")


def trial(group, pool, channel, worker, control, policy, condition):
    sizes, amount, arm = condition
    start = settle(group, 0)
    added = cache(worker, amount)
    offset = amount*MIB

    def make(channel, policy, start):
        return Dispatcher(channel, policy, start, arm)

    def adjust(read, index):
        def sample(group):
            p = read(group)
            if p[index] < offset:
                raise RuntimeError("background charge missing")
            p[index] -= offset
            return p
        return sample

    try:
        full = settle(group, offset)
        # Only the writer's shmem comparison needs the known baseline removed.
        # The guard and the service counters see the full resident charge.
        with patch.object(previous, "Dispatcher", make), \
                patch.object(driver, "reading", adjust(driver.reading, 4)), \
                patch.object(previous.base, "snapshot", adjust(previous.base.snapshot, 5)):
            row = timed_trial(group, pool, channel, worker, control, policy, (sizes, "timed"))
    finally:
        removed = cache(worker, -1)
    shift(row, offset)  # archive raw counters
    row.update(sizing=arm, cache=dict(target=amount, before=start, full=full, added=added,
                                     removed=removed, after=settle(group, 0)))
    return row


if __name__ == "__main__":
    with patch.object(previous, "HERE", HERE), patch.object(previous, "WRITER", STABLE), \
            patch.object(previous, "plan", lambda _: PLAN), patch.object(previous, "trial", trial):
        previous.run(3)
