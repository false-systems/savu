"""Keep immediate sizing and vary only the lifetime of the scratch suffix."""
import sys
import time
from unittest.mock import patch

from progressive import HERE, LEAD, MIB, SECOND, plan
import run_patience as baseline
from run_patience import previous
from run_writer import file_command, now


def step_if_ready(fill, control, amount):
    due = fill["deadline"]-LEAD
    if fill["opened"] is None or fill["opened"] > due:
        return None
    time.sleep(max(0, due-now())/SECOND)
    return file_command(control, f"step{amount}", fill["target"]-amount*MIB)


def trial(group, pool, channel, worker, control, policy, condition):
    sizes, target, amount = condition

    class Writer(previous.Writer):
        def fill(self, control, size):
            fill = super().fill(control, size)
            fill["step"] = step_if_ready(fill, control, amount)
            return fill

    with patch.object(previous, "Writer", Writer):
        row = baseline.trial(group, pool, channel, worker, control, policy, (sizes, target, 0))
    row["step_mib"] = amount
    return row


if __name__ == "__main__":
    if sys.argv[1:] not in (["1"], ["2"]):
        raise SystemExit("choose store 1 or 2")
    with patch.object(previous, "HERE", HERE), patch.object(previous, "WRITER", HERE), \
            patch.object(previous, "plan", plan), patch.object(previous, "trial", trial):
        previous.run(int(sys.argv[1]))
