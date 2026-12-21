"""Pin a separate driver, screen for quiet CPUs and vary suffix sizing only."""
import os
import sys
import time
from unittest.mock import patch

from deficit import HERE, LEAD, MASKS, PAGE, QUIET, SECOND, TRIES, choose, plan, shortage
from run_progressive import baseline, file_command, now, previous
from run_writer import driver
import bench
import design


def screen(group):
    observations = []
    for _ in range(TRIES):
        start = bench.cpu(group)
        time.sleep(1)
        end = bench.cpu(group)
        observations.append([start, end])
        if max(design.background(start, end)) <= QUIET:
            break
    return observations


def step(fill, dispatcher, control, arm):
    due = fill["deadline"]-LEAD
    if fill["opened"] is None or fill["opened"] > due:
        return None
    time.sleep(max(0, due-now())/SECOND)
    with dispatcher.lock:
        at = now()
        if at >= fill["deadline"]:
            return None
        gap = shortage(dispatcher.events, at)
        amount = choose(arm, gap)
        fill["decision"] = [at, len(dispatcher.events), gap, amount]
    # The independent command must never block guard calls or promise memory.
    return file_command(control, f"trim{amount}", fill["target"]-amount)


def trial(group, pool, channel, worker, control, policy, condition):
    sizes, target, arm = condition

    class Writer(previous.Writer):
        def fill(self, control, size):
            fill = super().fill(control, size)
            fill["step"] = step(fill, self.dispatcher, control, arm)
            return fill

    observations = screen(group)
    with patch.object(previous, "Writer", Writer):
        row = baseline.trial(group, pool, channel, worker, control, policy, (sizes, target, 0))
    row.update(release_policy=arm, cpu_screen=observations)
    print("CPU screen samples", len(observations), "load competition %",
          [round(v, 1) for v in design.background(*row["cpu"])], flush=True)
    return row


if __name__ == "__main__":
    if sys.argv[1:] not in (["1"], ["2"]) or os.sysconf("SC_PAGE_SIZE") != PAGE:
        raise SystemExit("choose store 1 or 2 on a host with 4 KiB pages")
    with patch.object(previous, "HERE", HERE), patch.object(previous, "WRITER", HERE), \
            patch.object(previous, "plan", plan), patch.object(previous, "trial", trial), \
            patch.object(driver, "DRIVER", MASKS[1]), patch.object(bench, "DRIVER", MASKS[1]), \
            patch.object(bench, "MASKS", MASKS), patch.object(design, "MASKS", MASKS), \
            patch.object(driver.host, "MASKS", MASKS):
        previous.run(int(sys.argv[1]))
