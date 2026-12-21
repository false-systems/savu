"""Wait for a larger mapping within one stall. Never reserve on a stale signal."""
import sys
from unittest.mock import patch

from patience import FALLBACK, HERE, MIB, plan
import run_stable as stable
from run_stable import previous, STABLE


class Dispatcher(stable.Dispatcher):
    def __init__(self, channel, policy, start, wait):
        super().__init__(channel, policy, start, "adaptive")
        self.wait_us = wait*1000
        self.first = None

    def extra(self, at):
        size = super().extra(at)
        if not size:
            return None
        deadline = self.window[2]
        if self.first is None or self.first[0] != deadline:
            self.first = (deadline, at, len(self.events))
        _, begin, index = self.first
        if any(e[3][0] == "admit" for e in self.events[index:]):
            return None
        if size == 128*MIB or at >= min(begin+self.wait_us, deadline-FALLBACK):
            return size
        return None


def trial(group, pool, channel, worker, control, policy, condition):
    sizes, target, wait = condition
    # Top up existing file memory using non-swappable shmem. Record both
    # observations to check how closely the total charge held its target.
    base = stable.settle(group, 0)
    amount = max(0, target-round(base[3]/MIB))
    with patch.object(stable, "Dispatcher", Dispatcher):
        row = stable.trial(group, pool, channel, worker, control, policy, (sizes, amount, wait))
    row.update(calibration=base, target_mib=target, wait_ms=wait, sizing="adaptive")
    return row


if __name__ == "__main__":
    if sys.argv[1:] not in (["1"], ["2"]):
        raise SystemExit("choose store 1 or 2")
    with patch.object(previous, "HERE", HERE), patch.object(previous, "WRITER", STABLE), \
            patch.object(previous, "plan", plan), patch.object(previous, "trial", trial):
        previous.run(int(sys.argv[1]))
