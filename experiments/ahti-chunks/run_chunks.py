"""Drive the cooperative harness with one or three lifetime-scoped grants."""
import os
from pathlib import Path
import tempfile
import time
from unittest.mock import patch

from chunks import ARMS, portions, schedule
import run_coop as coop
from cooperation import MIB, WORKER
from run_pressure import change, local, now, read_probe


class ChunkDispatcher(coop.Dispatcher):
    def allocate(self, worker):
        due = self.start + ARMS[self.arm][0]
        time.sleep(max(0, due-now())/1e6)
        moves = []
        for amount, hold in portions(self.arm):
            if not self.acquire(WORKER, amount):
                break
            load = change(worker, amount//MIB)
            free = change(worker, 0, load[2]+hold)
            self.release(WORKER)
            moves.extend((load, free))
        return moves


def clock():
    return [time.monotonic_ns(), time.time_ns(), time.monotonic_ns()]


def capture(trial):
    def measured(group, pool, channel, worker, block, arm):
        _, _, offset = read_probe(local.TRACE)
        first = clock()
        with patch.object(coop, "SWITCH", ARMS[arm][0]):
            row = trial(group, pool, channel, worker, block, arm)
        last = clock()
        _, _, end = read_probe(local.TRACE, last[1])
        with local.TRACE.open("rb") as f:
            f.seek(offset)
            probes = [list(map(int, line.split(b","))) for line in f.read(end-offset).splitlines()]
        return dict(row, clocks=[first,last], probes=probes)
    return measured


if __name__ == "__main__":
    os.umask(0o077)
    os.sched_setaffinity(0, coop.DRIVER)
    target = Path(__file__).resolve().parent/"target"
    target.mkdir(exist_ok=True)
    out = Path(tempfile.mkdtemp(prefix="run-", dir=target))
    print(out, flush=True)
    print("preflight", coop.preflight(), flush=True)
    # Keep the archived dispatcher, cgroup setup and SQL loop unchanged.
    with tempfile.TemporaryDirectory(dir=target) as tmp, \
            patch.object(coop.host, "measure", coop.measure), \
            patch.object(coop, "schedule", schedule), \
            patch.object(coop, "Dispatcher", ChunkDispatcher), \
            patch.object(coop, "trial", capture(coop.trial)):
        coop.host.run(Path(tmp), out)
