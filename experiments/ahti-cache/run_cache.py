"""Compare scheduling with the same initial cache and a controlled change before load."""
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import tempfile
import time
from unittest.mock import patch

from cache_plan import HERE, LOAD, MIB, SIZE, schedule
import sustained
import run_sustained as load
from run_sustained import (DRIVER, HZ, N, ROWS, affinity, heavy, host, local, now, point,
                           preflight, scale, seed)


def command(worker, action):
    worker.write((action+"\n").encode())
    reply = json.loads(worker.readline())
    if reply[0]!=action or reply[3]!=(SIZE if action=="prime" else 0):
        raise RuntimeError("cache command failed")
    return reply


def cold_store():
    # Advise only regular files in this newly seeded, disposable data directory.
    # No global cache operation and no access to the user's persistent Ahti store.
    data = local.INSTANCE/"data"
    if not data.is_dir() or data.is_symlink() or data.parent.parent != HERE/"target":
        raise RuntimeError("unexpected test store")
    files = 0
    for path in data.rglob("*"):
        if path.is_file() and not path.is_symlink() and path.resolve().is_relative_to(data):
            with path.open("rb") as f:
                os.fsync(f.fileno())
                os.posix_fadvise(f.fileno(),0,0,os.POSIX_FADV_DONTNEED)
                files += 1
    return files


def trial(group,pool,channel,worker,policy,action,progress):
    settled = preflight()
    cache = dict(before=point(group), prime=command(worker,"prime"))
    cache["primed"] = point(group)
    cache["action"] = action
    if action=="before":
        cache["drop"] = command(worker,"drop")
    # The sustained harness calls cpu() once after 'begin' and the first
    # sample, immediately before starting the dispatch threads.
    def before_load(group):
        if "loaded" not in cache:
            if action=="after":
                cache["drop"] = command(worker,"drop")
            time.sleep(1)
            cache["loaded"] = point(group)
        return host.cpu(group)

    with patch.object(load,"cpu",before_load),patch.object(sustained,"DURATION",LOAD):
        row = load.trial(group,pool,channel,worker,policy,progress)
    cache["empty"] = point(group)
    print(policy, action, "file MiB", *(round(cache[key][3]/MIB,1)
          for key in ("before","primed","loaded","empty")),file=progress,flush=True)
    return dict(row,cache=cache,preflight=settled)


def measure(group,channel,worker,out):
    block = int(out.name)
    if os.sysconf("SC_CLK_TCK") != HZ:
        raise RuntimeError("unexpected clock")
    for i in range(8):
        if Path(f"/sys/devices/system/cpu/cpu{i}/topology/thread_siblings_list").read_text().strip() != f"{i},{i+8}":
            raise RuntimeError("unexpected CPU topology")
    affinity(group,pin=True)
    affinity(group)
    seed()
    initial = point(group)
    files = cold_store()
    time.sleep(2)
    cold = point(group)
    if scale.query(*heavy(ROWS))!=200:
        raise RuntimeError("warmup failed")
    time.sleep(18)
    with ThreadPoolExecutor(3) as pool, (out/"progress").open("x") as progress, \
            (out/"trials.jsonl").open("x") as f:
        print(json.dumps(dict(block=block,initial=initial,cold=cold,files=files)),file=f,flush=True)
        for policy,action in schedule(block):
            row = trial(group,pool,channel,worker,policy,action,progress)
            print(json.dumps(row,separators=(",",":")),file=f,flush=True)
        if not local.ready() or local.count()!=N:
            raise RuntimeError("final health check failed")
        print(json.dumps(dict(ready=True,count=N,final=scale.snapshot(group))),file=f)


if __name__ == "__main__":
    os.umask(0o077)
    os.sched_setaffinity(0,DRIVER)
    target = HERE/"target"
    target.mkdir(exist_ok=True)
    results = Path(tempfile.mkdtemp(prefix="run-",dir=target))
    print(results,flush=True)
    for block in range(1,5):
        out = results/str(block)
        out.mkdir()
        print(block,preflight(),flush=True)
        with tempfile.TemporaryDirectory(dir=target) as tmp, \
                patch.object(host,"HERE",HERE), patch.object(host,"measure",measure):
            host.run(Path(tmp),out)
    print("completed",results,flush=True)
