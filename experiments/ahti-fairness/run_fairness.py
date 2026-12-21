"""Vary only turn selection, worker arrival and allocation size."""
import os
import tempfile
import time
from pathlib import Path
from unittest.mock import patch

from fairness import ARMS, HERE, Turns, schedule
from cooperation import TIMEOUT
import chunks
import run_chunks
from run_chunks import coop
from run_pressure import guard, now


class Dispatcher(run_chunks.ChunkDispatcher):
    def __init__(self, channel, arm, start):
        super().__init__(channel, arm, start)
        self.turns = Turns(arm, start)

    def command(self, at, i, amount):
        if amount and self.turns.defer(i, at):
            reply = ["yield", i]
        else:
            text = f"reserve {i} {amount}" if amount else f"release {i}"
            reply = guard(self.channel, text)
        end = now()
        if reply[1] != i or reply[0] not in (("admit","yield","wait") if amount else ("released",)):
            raise RuntimeError("unexpected permit reply")
        self.events.append([at,end,amount,reply])
        self.turns.record(reply, end)
        return reply[0]

    def acquire(self, i, amount):
        while True:
            with self.lock:
                at = now()
                if at >= self.start + TIMEOUT:
                    return False
                if self.command(at, i, amount) == "admit":
                    return True
            time.sleep(.025)

    def release(self, i):
        with self.lock:
            self.command(now(), i, 0)


if __name__ == "__main__":
    os.umask(0o077)
    os.sched_setaffinity(0, coop.DRIVER)
    target = HERE/"target"
    target.mkdir(exist_ok=True)
    out = Path(tempfile.mkdtemp(prefix="run-", dir=target))
    print(out, flush=True)
    print("preflight", coop.preflight(), flush=True)
    # The archived launcher resolves worker.py relative to its own directory.
    # This study's worker accepts 64, 128 and 192 MiB mappings.
    with tempfile.TemporaryDirectory(dir=target) as tmp, \
            patch.object(coop.host, "HERE", HERE), \
            patch.object(coop.host, "measure", coop.measure), \
            patch.dict(chunks.ARMS, ARMS), \
            patch.object(coop, "schedule", schedule), \
            patch.object(coop, "Dispatcher", Dispatcher), \
            patch.object(coop, "trial", run_chunks.capture(coop.trial)):
        coop.host.run(Path(tmp), out)
    print("completed", out, flush=True)
