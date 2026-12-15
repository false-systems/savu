"""Find where cumulative Linux peaks separate, indexed by aggregate input batches."""
import json
from pathlib import Path
from statistics import median
import sys

from experiment import cli, emit, forecast, digest, invoke, validate
from growth import power
from release_order import ARMS, ORDERS, STOP, fixture
from release_repeat import check as check_held, dimensions, separation
from sustained import MIB, PAIRS

SIZES = (447, 448)
PASSES = (1, 2, 3)
GAP = 4*MIB


def schedule(binary):
    cases = []
    for repeat in PASSES:
        for i, (arm, first) in enumerate((("LS", "A"), ("SL", "B"), ("LS", "B"), ("SL", "A"))):
            for n in (SIZES if (i+repeat) % 2 else SIZES[::-1]):
                for traced in ((False, True) if (i+repeat+n) % 2 else (True, False)):
                    c = fixture(arm, repeat, "default", first, dimensions=dimensions(n),
                                tag=f"phase{n}-{int(traced)}")
                    c["batches"] = n
                    c["job"]["handoff"].update(sample_held=True, trace_batches=traced)
                    for q in c["queries"]:
                        inputs = q["job"]["input"]
                        if forecast(binary, inputs) != dict(classification="estimated", plan=q["plan"]):
                            raise ValueError(f"forecast mismatch for {inputs['id']}")
                    cases.append(c)
    return cases


def levels(n, batch):
    # Every full batch adds batch/8 new keys. The final duplicate can grow
    # the table. Both value buffers double on these power-of-two increments.
    result = [0]
    for k in range(1, n+1):
        groups = k*batch//8
        buckets = power((8*(groups+1)+6)//7)
        result.append(14*buckets + 8*batch + 16*power(groups))
    return result


def labels(n):
    return ["admitted", "planned", *range(n+1), "collected", "output", "encoded", "work_dropped"]


def verify_marks(marks, req, n, batch, prior, held):
    expected = labels(n)
    if len(marks) != len(expected):
        raise ValueError("incomplete batch trace")
    times = req["steps"]["timing"]
    start, end = times["collect_start_ns"], times["collect_end_ns"]
    last, peak = req["start_ns"], prior["kernel_peak"]
    reservations = levels(n, batch)
    for label, m in zip(expected, marks):
        boundary = isinstance(label, int)
        stage = "batch" if boundary else label
        if (m["stage"] != stage or m["completed"] != (label if boundary else 0)
                or m["engine"] != (reservations[label] if boundary else 0)):
            raise ValueError("unexpected batch or engine reservation")
        low, high = (start, end) if boundary else (
            (req["start_ns"], start) if stage in ("admitted", "planned") else (end, req["ready_ns"]))
        if (not max(last, low) <= m["start_ns"] <= m["end_ns"] <= high
                or not peak <= m["peak"] <= held["kernel_peak"]
                or not 0 < m["current"] <= m["peak"]):
            raise ValueError("invalid phase clock or memory counter")
        last, peak = m["end_ns"], m["peak"]
    if reservations[-1] != req["engine_peak"]:
        raise ValueError("mismatched final reservation")


def check(c, out):
    row = check_held(c, out)
    traced, n = c["job"]["handoff"]["trace_batches"], c["batches"]
    if n not in SIZES or row["setting"] != "default" or len(out["phases"]) != 2:
        raise ValueError("invalid phase experiment")
    prior = out["rounds"][STOP-2]["released"]
    probe = out["rounds"][STOP-1]
    row.update(traced=traced, prior_peak=prior["kernel_peak"])
    for worker, role in enumerate(row["arm"]):
        marks = out["phases"][worker]["marks"]
        if not traced:
            if marks:
                raise ValueError("instrumented control")
            continue
        req = probe["requests"][worker]
        verify_marks(marks, req, n, 8192 if role == "L" else 4096, prior, out["held"])
        row[role] = {field: [m[field] for m in marks] for field in ("peak", "current")}
        row[role]["read_ns"] = sum(m["end_ns"]-m["start_ns"] for m in marks)
        row[role]["collect_ns"] = (req["steps"]["timing"]["collect_end_ns"]
                                   - req["steps"]["timing"]["collect_start_ns"])
    return row


def trajectory(rows, role, n):
    split = [r[role]["peak"] for r in rows if r["timing"] == "split"]
    delayed = [r[role]["peak"] for r in rows if r["timing"] == "delayed"]
    if not split or not delayed:
        return None
    gaps = [min(a)-max(b) for a, b in zip(zip(*split), zip(*delayed))]
    # A single transient gap while the peer is executing is insufficient.
    start = 1+max((i for i, v in enumerate(gaps) if v < GAP), default=-1)
    return dict(first_stable=labels(n)[start] if start < len(gaps) else None,
                gaps=gaps)


def compare(rows):
    by_key = {(r["batches"], r["repeat"], r["arm"], r["first"], r["traced"]): r for r in rows}
    keys = {(n, p, a, f, t) for n in SIZES for p in PASSES for a in ARMS for f in ORDERS
            for t in (False, True)}
    if set(by_key) != keys or len(rows) != len(keys) or any(r["failures"] for r in rows):
        raise ValueError("need a complete validated schedule")
    groups = []
    for n in SIZES:
        selected = [r for r in rows if r["batches"] == n]
        if len({r["budget"] for r in selected}) != 1:
            raise ValueError("unmatched host budgets")
        for traced in (False, True):
            block = [r for r in selected if r["traced"] == traced]
            summary = dict(batches=n, traced=traced, held=separation(block, "held_peak"),
                           counts={t: sum(r["timing"] == t for r in block)
                                   for t in ("split", "delayed", "other")},
                           median_last_eight=median(r["last_eight"] for r in block))
            if traced:
                summary["labels"] = labels(n)
                for role in ("S", "L"):
                    summary[role] = trajectory(block, role, n)
                summary["paired_tail_changes"] = [
                    r["last_eight"]-by_key[n, r["repeat"], r["arm"], r["first"], False]["last_eight"]
                    for r in block]
            groups.append(summary)
    return dict(groups=groups, queries=len(rows)*2*PAIRS,
                above_budget=sum(r["first_crossing"] is not None for r in rows))


def run_pass(binary, path, observations, repeat, *, make_cases=schedule, inspect=check):
    """Bound each invocation to one pass, without replacing earlier records."""
    raw = Path(path).read_bytes()
    cases = json.loads(raw)
    n = int(repeat)
    if n not in PASSES or cases != make_cases(binary):
        raise ValueError("wrong pass or changed schedule")
    header = dict(predictions_sha256=digest(raw), binary_sha256=digest(Path(binary).read_bytes()))
    output = Path(observations)
    if n > 1:
        prior, *done = map(json.loads, output.read_bytes().splitlines())
        expected = [c for c in cases if c["repeat"] < n]
        if (prior != header or len(done) != len(expected)
                or any(validate(c, r, inspect).get("invalid") for c, r in zip(expected, done))):
            raise ValueError("invalid or incomplete prefix")
    with output.open("x" if n == 1 else "a") as f:
        if n == 1:
            print(json.dumps(header), file=f, flush=True)
        for i, c in enumerate(cases):
            if c["repeat"] != n:
                continue
            print(c["job"]["input"]["id"], file=sys.stderr)
            record = invoke(binary, c)
            print(json.dumps(record), file=f, flush=True)
            verdict = validate(c, record, inspect)
            if verdict.get("invalid") or (i == 0 and verdict["failures"]):
                raise SystemExit("invalid attempt or failed control")


if __name__ == "__main__":
    if sys.argv[1:2] == ["pass"]:
        run_pass(*sys.argv[2:])
    elif sys.argv[1:2] == ["compare"]:
        emit(compare(json.loads(Path(sys.argv[2]).read_text())))
    else:
        cli(schedule, check)
