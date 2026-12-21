"""Reuse the live refill driver with four variable-size pulses per trial."""
import json
import os
from pathlib import Path
import tempfile
from unittest.mock import patch

from margin import HERE, LOAD, MIB, ORDER, SIZE, moves
import run_refill as driver

run_trial = driver.trial


def command(control,kind,action):
    # The shared harness calls prime/drop at calibration and at trial boundaries.
    # Only calibration primes. Trial boundaries verify the file is already empty.
    op = "empty" if kind=="sweep" and action in ("prime","drop") else action
    control.write(f"ram {op}\n".encode())
    reply = json.loads(control.readline())
    expected = int(op)*MIB if op.isdecimal() else 0
    if op=="prime":
        expected = SIZE
    if reply[:2]!=["ram",op] or reply[-1]!=expected:
        raise RuntimeError("unexpected scratch reply")
    return reply


def trial(group,pool,channel,worker,control,policy,sizes):
    with patch.object(driver,"MOVES",moves(sizes)):
        return run_trial(group,pool,channel,worker,control,policy,"sweep")


if __name__=="__main__":
    os.umask(0o077)
    os.sched_setaffinity(0,driver.DRIVER)
    target = HERE/"target"
    target.mkdir(exist_ok=True)
    out = Path(tempfile.mkdtemp(prefix="run-",dir=target))
    print(out,flush=True)
    print(driver.preflight(),flush=True)
    with tempfile.TemporaryDirectory(dir=target) as tmp, patch.object(driver.host,"HERE",HERE), \
            patch.object(driver.run_cache,"HERE",HERE), patch.object(driver.host,"measure",driver.measure), \
            patch.object(driver.sustained,"DURATION",LOAD), patch.object(driver,"ORDER",ORDER), \
            patch.object(driver,"command",command), patch.object(driver,"trial",trial):
        driver.host.run(Path(tmp),out)
    print("completed",out,flush=True)
