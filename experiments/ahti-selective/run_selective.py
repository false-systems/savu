"""Test selective waiting on fresh Ahti stores using the shared guard."""
import sys
from unittest.mock import patch

from selective import HERE, THRESHOLD, WAITS, patience, plan
import run_patience as baseline
from run_patience import previous, STABLE


class Dispatcher(baseline.Dispatcher):
    def extra(self, at):
        before = self.first
        request = super().extra(at)
        # The parent records a new stall only on its first eligible turn.
        # Below the threshold use that turn, even if the timer would wait.
        if self.first != before and self.events[-1][3][3] < THRESHOLD:
            return 64*patience.MIB
        return request


def trial(group, pool, channel, worker, control, policy, condition):
    sizes, target, mode = condition
    dispatcher = Dispatcher if mode == "selective" else baseline.Dispatcher
    with patch.object(baseline, "Dispatcher", dispatcher):
        row = baseline.trial(group, pool, channel, worker, control, policy,
                             (sizes, target, WAITS[mode]))
    row["mode"] = mode
    return row


if __name__ == "__main__":
    if sys.argv[1:] not in (["1"], ["2"]):
        raise SystemExit("choose store 1 or 2")
    with patch.object(previous, "HERE", HERE), patch.object(previous, "WRITER", STABLE), \
            patch.object(previous, "plan", plan), patch.object(previous, "trial", trial):
        previous.run(int(sys.argv[1]))
