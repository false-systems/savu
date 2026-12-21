"""Bracket each synchronous append while testing four admission margins."""
import os
from pathlib import Path
import tempfile
from unittest.mock import patch

from allowance import HERE, LOAD, PLAN, WRITER, budget
import run_materialized as previous
from run_writer import driver, file_command, guard, now


def snapshot(group):
    start = now()
    current = int((group / "memory.current").read_text())
    stat = driver.counters(group, "memory.stat")
    return [start, now(), current, stat["anon"], stat["file"], stat["shmem"], stat["kernel"]]


class MeasuredWriter(previous.ObservedWriter):
    def fill(self, control, size):
        samples = []

        def append(control, action, expected):
            before = snapshot(self.group)
            reply = file_command(control, action, expected)
            samples.append([before, snapshot(self.group)])
            return reply

        with patch.object(previous, "file_command", append):
            result = super().fill(control, size)
        result["brackets"] = samples
        return result


def trial(group, pool, channel, worker, control, policy, condition):
    sizes, extra = condition
    expected = budget(extra)
    reply = guard(channel, f"budget {expected[1]}")
    if reply != expected:
        raise RuntimeError("guard allowance mismatch")
    with patch.object(previous, "ObservedWriter", MeasuredWriter):
        row = previous.trial(group, pool, channel, worker, control, policy, sizes)
    row["budget"] = reply
    return row


if __name__=="__main__":
    os.umask(0o077)
    os.sched_setaffinity(0,driver.DRIVER)
    target = HERE/"target"
    target.mkdir(exist_ok=True)
    out = Path(tempfile.mkdtemp(prefix="run-",dir=target))
    print(out,flush=True)
    print(driver.preflight(),flush=True)
    with tempfile.TemporaryDirectory(dir=target) as tmp, patch.object(driver.host,"HERE",WRITER), \
            patch.object(driver.run_cache,"HERE",HERE), patch.object(driver.host,"measure",driver.measure), \
            patch.object(driver.sustained,"DURATION",LOAD), patch.object(driver,"ORDER",PLAN), \
            patch.object(driver.host,"GUARD",target/"guard"), patch.object(driver,"trial",trial):
        driver.host.run(Path(tmp),out)
    print("completed",out,flush=True)
