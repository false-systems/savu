"""Drive one isolated server. Replay uses only numeric samples and outcomes."""
import csv
import hashlib
import json
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import sys
import threading
import time

import local

COLUMNS = ("start_ns end_ns slots collecting appends pool limit rust bound allocated resident "
           "held current peak charge debt").split()
DISTINCT = "SELECT COUNT(DISTINCT payload) AS n FROM occurrence"
PHASES = ("single", "double", "slow", "ingest")
INCREMENT = 4096


def query():
    return local.scalar(DISTINCT)


def together(first, second):
    barrier = threading.Barrier(2, timeout=10)
    def run(f):
        barrier.wait()
        return f()
    with ThreadPoolExecutor(2) as pool:
        a, b = pool.submit(run, first), pool.submit(run, second)
        return a.result(), b.result()


def exercise(mode, rows):
    event = dict(mode=mode, rows=rows, start_ns=time.time_ns())
    if mode == "single":
        event["results"] = [query()]
    elif mode == "double":
        event["results"] = list(together(query, query))
    elif mode == "slow":
        pair = local.request("SELECT payload FROM occurrence LIMIT 32768", slow=True)
        try:
            event["pause_ns"] = time.time_ns()
            time.sleep(0.25)
            event["results"] = [query()]
            event["resume_ns"] = time.time_ns()
            body = local.read(pair)
            if body["row_count"] != len(body["rows"]) or not all("payload" in r for r in body["rows"]):
                raise ValueError("incomplete response")
            event["delivered"] = body["row_count"]
        finally:
            pair[0].close()
    elif mode == "ingest":
        seen, _ = together(query, lambda: local.append(rows, INCREMENT))
        event["results"] = [seen]
    else:
        raise ValueError(mode)
    event["end_ns"] = time.time_ns()
    time.sleep(0.2)
    event["settled_ns"] = time.time_ns()
    event["after"] = local.count()
    return event


def digest(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def run(out, fixed=False):
    group = local.group()
    if not local.ready():
        raise RuntimeError("not ready")
    pid = int((group/"cgroup.procs").read_text().strip())
    binary = digest(Path(f"/proc/{pid}/exe"))
    if binary != digest(local.TARGET/"ahti"):
        raise ValueError("worker changed")
    out.mkdir(parents=True, exist_ok=False)
    initial = local.count()
    if not 65536 <= initial <= 130000 or query() != initial:
        raise ValueError("seed required or unexpected rows")
    offset = local.TRACE.stat().st_size
    rows = initial
    with (out/"events.jsonl").open("x") as f:
        print(json.dumps(dict(fixed=fixed, server_sha256=binary, load_sha256=digest(local.TARGET/"savu_load"),
                              initial=initial, limit=int((group/"memory.max").read_text()),
                              swap=int((group/"memory.swap.max").read_text()))), file=f, flush=True)
        local.ENABLE.touch(exist_ok=False)
        try:
            time.sleep(0.4)
            if local.TRACE.stat().st_size <= offset:
                raise RuntimeError("missing Savu measurements")
            for repeat in range(1, 4):
                for mode in (("double",) if fixed else PHASES):
                    time.sleep(0.2)
                    event = exercise(mode, rows)
                    event["repeat"] = repeat
                    print(json.dumps(event), file=f, flush=True)
                    print(repeat, mode, event["after"], flush=True)
                    rows = event["after"]
        finally:
            local.ENABLE.unlink(missing_ok=True)
            time.sleep(0.1)
            with local.TRACE.open("rb") as src:
                src.seek(offset)
                (out/"samples.csv").write_bytes((",".join(COLUMNS)+"\n").encode() + src.read())
        metrics = {k:int(v) for k,v in (line.split() for line in (group/"memory.events").read_text().splitlines())}
        print(json.dumps(dict(events=metrics, ready=local.ready())), file=f)


def check(out):
    header, *events, footer = map(json.loads, (out/"events.jsonl").read_text().splitlines())
    if (header["limit"] != 1024*local.MIB or header["swap"] or not footer["ready"]
            or footer["events"]["oom_kill"] or footer["events"]["oom"]):
        raise ValueError("limits or readiness")
    with (out/"samples.csv").open() as f:
        samples = [{k:int(v) for k,v in r.items()} for r in csv.DictReader(f)]
    last = peak = 0
    for s in samples:
        if (not last <= s["start_ns"] <= s["end_ns"] or s["limit"] != 256*local.MIB
                or not 0 <= s["pool"] <= s["limit"] or not 0 <= s["slots"] <= 4
                or not 0 < s["current"] <= s["peak"] or peak > s["peak"]
                or s["debt"] != max(0, s["charge"]-max(s["pool"],s["rust"]))):
            raise ValueError("invalid sampler record")
        last, peak = s["end_ns"], s["peak"]
    result = []
    rows = header["initial"]
    modes = ("double",) if header.get("fixed", False) else PHASES
    for i, (mode, e) in enumerate(zip(modes*3, events, strict=True)):
        after = rows + (INCREMENT if mode=="ingest" else 0)
        if (mode != e["mode"] or e["repeat"] != i//len(modes)+1 or rows != e["rows"] or e["after"] != after
                or len(e["results"]) != (2 if mode=="double" else 1)
                or not all(rows <= v <= after for v in e["results"])):
            raise ValueError("wrong query outcome")
        rows = after
        active = [s for s in samples if e["start_ns"] <= s["start_ns"] and s["end_ns"] <= e["end_ns"]]
        idle = [s for s in samples if e["end_ns"] <= s["start_ns"] and s["end_ns"] <= e["settled_ns"]]
        if not active or not idle or any(idle[-1][k] for k in ("pool","slots","collecting","appends")):
            raise ValueError("missing samples or leaked grants")
        if mode == "slow":
            if e["delivered"] != 32768 or not e["start_ns"] < e["pause_ns"] < e["resume_ns"] < e["end_ns"]:
                raise ValueError("slow reader output")
            active = [s for s in active if e["pause_ns"] <= s["start_ns"] and s["end_ns"] <= e["resume_ns"]]
        def overlap(s):
            if mode == "double":
                return s["collecting"] >= 2
            if mode == "slow":
                return s["slots"] >= 2 and s["collecting"] > 0
            if mode == "ingest":
                return s["appends"] > 0 and s["collecting"] > 0
            return s["collecting"] > 0
        hits = sum(map(overlap, active))
        held = [s for s in active if mode == "slow" and s["end_ns"] <= e["pause_ns"] + 240_000_000]
        if mode == "slow" and (not held or any(s["slots"] != 1 or not s["pool"] for s in held)):
            raise ValueError("no charged response before the second request")
        # Simultaneous dispatch may still serialize on the host. Preserve
        # those attempts and expose zero overlap instead of retrying.
        if not active:
            raise ValueError("no measurements in window")
        result.append(dict(repeat=e["repeat"], mode=mode, samples=len(active), overlap=hits,
                           paused_min_pool=min((s["pool"] for s in held), default=None),
                           two_slots=sum(s["slots"] >= 2 for s in active),
                           maxima={k:max(s[k] for s in active) for k in
                                   ("pool","rust","bound","allocated","resident","current","debt","held","slots","collecting","appends")},
                           settled_current=idle[-1]["current"], settled_pool=idle[-1]["pool"]))
    return dict(initial=header["initial"], final=rows, samples=len(samples), peak=peak,
                highest_current_sample=max(samples, key=lambda s: s["current"]),
                unconfirmed=[[r["repeat"],r["mode"]] for r in result if not r["overlap"]], phases=result)


if __name__ == "__main__":
    cmd, path = sys.argv[1:]
    if cmd in ("run", "fixed"):
        run(Path(path), fixed=cmd == "fixed")
    elif cmd == "check":
        print(json.dumps(check(Path(path)), indent=2))
    else:
        raise SystemExit("use run DIR, fixed DIR or check DIR")
