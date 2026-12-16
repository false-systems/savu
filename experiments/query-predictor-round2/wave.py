"""Prospective lifetime forecasts for two waves of sorted Int64 COUNT."""
import json
from pathlib import Path
from statistics import median
import sys

from arenas import heaps
from enforce import case
from experiment import decode, digest, emit, forecast, invoke
from growth import power, pool
from overlap import old_buckets, table

MIB = 1 << 20
SIZES = (223, 224, 225, 447, 448, 449, 895, 896, 897)
PASSES = (1, 2, 3)


def footprint(n, batch, k):
    """Resident input and containers after k batches. All input is built up front."""
    groups = k * batch // 8
    b = old_buckets(groups + 1)
    buffers = 16 * power(groups)
    inputs = 8 * n * batch
    active = inputs + 240*n + 40*power(n) + 8*batch + buffers + table(2*b)
    # At the most recent doubling, both tables coexist. At these thresholds
    # key and count capacities are already b, before the table grows.
    replacement = active - buffers + 16*b + table(b)
    return dict(active=active, high=max(active, replacement), buffers=buffers,
                inputs=inputs, reply=16*groups, engine=pool(groups+1, batch, buffers))


def predict(n, workers, hold):
    if n not in SIZES or workers not in (2, 4) or type(hold) is not bool:
        raise ValueError("outside the frozen design")
    peers = workers-1
    small = footprint(n, 4096, n)
    large = footprint(n, 8192, n)
    half = footprint(n, 8192, (n+1)//2)
    # A worker retains or reuses one small input's worth of pages. Large
    # input construction subsumes its own warm footprint. Count replies
    # throughout the mixed finish and result buffers only while held.
    floor = (4 + workers)*MIB
    residual = peers*small["inputs"]
    replies = peers*small["reply"]
    extra = peers*small["buffers"] if hold else 0
    peer_bytes = residual + replies + extra
    current = floor + large["active"] + peer_bytes
    phases = dict(warm=workers*small["high"],
                  concurrent=half["high"] + peers*small["high"],
                  finish=large["high"] + peer_bytes,
                  delivery=large["inputs"] + large["buffers"] + large["reply"] + residual + replies)
    return dict(floor=floor, retained=residual, replies=replies, overlap=extra,
                current=current, live_growth=large["active"]-footprint(n, 8192, n-1)["active"],
                phases=phases, peak=floor+max(phases.values()),
                independent=floor+large["high"]+peers*small["high"],
                no_reuse=floor+large["high"]+peers*small["high"]+workers*small["inputs"])


def fixture(n, workers, hold, repeat):
    tag = f"wave-{repeat}-{n}-{workers}-{int(hold)}"
    queries = [case(f"{tag}-{i}", n*b//8, b, "exact") for i, b in enumerate((4096, 8192))]
    a, b = queries
    budget = (workers-1)*a["plan"]["total"] + b["plan"]["total"]
    job = dict(a["job"], budget=budget, handoff=dict(workers=workers, hold=hold, large=b["job"]["input"]))
    return dict(job=job, grant=dict(budget=budget), additional="default", batches=n, repeat=repeat,
                queries=queries, prediction=predict(n, workers, hold))


def schedule(binary=None):
    cases = []
    for repeat in PASSES:
        shift = 3*(repeat-1)
        for i, n in enumerate(SIZES[shift:] + SIZES[:shift]):
            for j, workers in enumerate((2, 4) if (i+repeat)%2 else (4, 2)):
                for hold in ((False, True) if (i+j+repeat)%2 else (True, False)):
                    c = fixture(n, workers, hold, repeat)
                    if binary:
                        for q in c["queries"]:
                            if forecast(binary, q["job"]["input"]) != dict(classification="estimated", plan=q["plan"]):
                                raise ValueError("worker disagrees with grant")
                    cases.append(c)
    return cases


def check_trace(marks, n, batch, prior, peak):
    expected = ["admitted", "planned", 0, n-1, n, "collected", "output", "encoded", "work_dropped"]
    last = 0
    for m, k in zip(marks, expected, strict=True):
        stage = "batch" if isinstance(k, int) else k
        count = k if stage == "batch" else 0
        engine = footprint(n, batch, count)["engine"] if count else 0
        if ((m["stage"], m["completed"], m["engine"]) != (stage, count, engine)
                or not last <= m["start_ns"] <= m["end_ns"]
                or not 0 < m["current"] <= m["peak"] or not prior <= m["peak"] <= peak):
            raise ValueError("bad trace or reservation")
        last, prior = m["end_ns"], m["peak"]


def check(c, out):
    n = c["batches"]
    setup = c["job"]["handoff"]
    w, hold = setup["workers"], setup["hold"]
    a, b = c["queries"]
    if (out["workers"] != w or out["hold"] is not hold or not out["optimized"]
            or out["plans"] != [a["plan"], b["plan"]] or out["allocator"]["setting"] != "default"
            or len(out["phases"]) != w or len(out["rounds"]) != 2):
        raise ValueError("wrong wave or worker")
    high = out["isolation"]["peak"]
    prev = rust = 0
    samples = [out["baseline"]]
    for r, qs in zip(out["rounds"], ([a]*w, [b]+[a]*(w-1)), strict=True):
        full = sum(q["plan"]["total"] for q in qs)
        replies = sum(q["plan"]["response_bound"] for q in qs)
        if r["held"]["reserved"] != replies or r["released"]["reserved"]:
            raise ValueError("reply balance")
        samples.extend((r["held"], r["released"]))
        for req, q in zip(r["requests"], qs, strict=True):
            p, s = q["plan"], req["steps"]
            want = dict(q["capacities"], outcome="complete", at_factory=full, engine_limit=p["engine_pool"],
                        work_grant=p["work"], response_grant=p["response_bound"], response_bytes=p["response_bound"])
            if (any(req[k] != v for k, v in want.items())
                    or not replies+p["work"] <= req["at_encode"] <= req["at_output"] <= full
                    or (s["factory"], s["executions"], s["encodes"], s["rows"]) !=
                       (1, 1, 1, q["job"]["input"]["rows"])):
                raise ValueError("query failed admission, capacity or result checks")
    for s in samples:
        if not (0 < s["current"] <= s["peak"] <= high and prev <= s["peak"]
                and rust <= s["rust_peak"] and s["live"] <= s["rust_peak"]):
            raise ValueError("bad cumulative samples")
        prev, rust = s["peak"], s["rust_peak"]
    traces = [t["marks"] for t in out["phases"]]
    for i, marks in enumerate(traces):
        check_trace(marks, n, 4096 if i else 8192, samples[2]["peak"], samples[3]["peak"])
    before, after = traces[0][3:5]
    for marks in traces[1:]:
        if hold:
            valid = marks[-2]["end_ns"] <= before["start_ns"] and marks[-1]["start_ns"] >= after["end_ns"]
        else:
            valid = marks[-1]["end_ns"] <= before["start_ns"]
        if not valid:
            raise ValueError("wrong peer lifetime")
    paid = c["grant"]["budget"] - (0 if hold else (w-1)*a["plan"]["work"])
    if any(out[k][0] != paid or not 0 < out[k][1] <= rust for k in ("before", "after")):
        raise ValueError("wrong grants or live bytes at final batch")
    pred = c["prediction"]
    return dict(id=c["job"]["input"]["id"], repeat=c["repeat"], batches=n, workers=w, hold=hold,
                arenas=heaps(out["allocator"]["xml"]), budget=c["grant"]["budget"], prediction=pred,
                baseline=samples[0]["current"], warm=samples[2]["current"], warm_peak=samples[2]["peak"],
                before=before["current"], current=after["current"], live=out["after"][1],
                live_growth=out["after"][1]-out["before"][1], boundary_peak=after["peak"],
                rust_peak=rust, peak=high, final=samples[-1]["current"])


def errors(values):
    """Signed errors are actual minus forecast. Positive means underprediction."""
    return dict(under=sum(v > 0 for v in values), worst=max(values), median=median(values),
                median_absolute=median(map(abs, values)), mean_absolute=sum(map(abs, values))/len(values))


def summarize(rows):
    differences = {}
    for key in ("live_growth", "current", "peak", "independent", "no_reuse", "budget"):
        observed = key if key in ("live_growth", "current") else "peak"
        differences[key] = errors([r[observed] - (r[key] if key=="budget" else r["prediction"][key])
                                   for r in rows])
    return differences


def compare(rows):
    if len(rows) != len(schedule()):
        raise ValueError("incomplete schedule")
    for r, c in zip(rows, schedule(), strict=True):
        setup = c["job"]["handoff"]
        if ((r["id"], r["repeat"], r["batches"], r["workers"], r["hold"], r["prediction"]) !=
                (c["job"]["input"]["id"], c["repeat"], c["batches"], setup["workers"],
                 setup["hold"], c["prediction"])):
            raise ValueError("wrong case order or model")
    pairs = []
    for a, b in zip(rows[::2], rows[1::2], strict=True):
        normal, held = (b, a) if a["hold"] else (a, b)
        p, q = normal["prediction"], held["prediction"]
        changes = {k: held[k]-normal[k] for k in ("live", "current", "peak", "warm")}
        pairs.append(dict(repeat=a["repeat"], batches=a["batches"], workers=a["workers"],
                          expected=q["overlap"], expected_peak=q["peak"]-p["peak"], **changes))
    contrasts = {}
    for field in ("live", "current", "peak"):
        k = "expected_peak" if field=="peak" else "expected"
        contrasts[field] = dict(model=errors([p[field]-p[k] for p in pairs]),
                                zero=errors([p[field] for p in pairs]),
                                wins=sum(abs(p[field]-p[k]) < abs(p[field]) for p in pairs))
    return dict(services=len(rows), queries=sum(2*r["workers"] for r in rows),
                errors=summarize(rows), contrasts=contrasts, pairs=pairs,
                by_workers={w:summarize([r for r in rows if r["workers"]==w]) for w in (2, 4)})


def read_plan(path):
    raw = Path(path).read_bytes()
    plan = json.loads(raw)
    if plan["cases"] != schedule():
        raise ValueError("predictions changed")
    return plan, dict(binary_sha256=plan["binary_sha256"], predictions_sha256=digest(raw))


def run(binary, path, output):
    plan, header = read_plan(path)
    if digest(Path(binary).read_bytes()) != header["binary_sha256"]:
        raise ValueError("wrong worker build")
    with Path(output).open("x") as f:
        print(json.dumps(header), file=f, flush=True)
        for i, c in enumerate(plan["cases"]):
            if i % (4*len(SIZES)) == 0:
                print("Pass", c["repeat"], file=sys.stderr)
            record = invoke(binary, c)
            print(json.dumps(record), file=f, flush=True)
            check(c, decode(c, record))


def replay(path, observations):
    plan, header = read_plan(path)
    with Path(observations).open() as f:
        if json.loads(next(f)) != header:
            raise ValueError("wrong worker or prediction digest")
        return [check(c, decode(c, json.loads(line))) for c, line in zip(plan["cases"], f, strict=True)]


if __name__ == "__main__":
    cmd, *args = sys.argv[1:]
    if cmd == "predict":
        emit(dict(binary_sha256=digest(Path(args[0]).read_bytes()), cases=schedule(args[0])))
    elif cmd == "run":
        run(*args)
    elif cmd == "check":
        emit(replay(*args))
    elif cmd == "compare":
        emit(compare(json.loads(Path(args[0]).read_text())))
    else:
        raise ValueError("use predict, run, check or compare")
