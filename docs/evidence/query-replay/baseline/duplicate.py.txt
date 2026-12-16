"""Follow-up to overlap.py. The engine can reserve for a duplicate key."""
import json
from pathlib import Path
import sys

from experiment import cli, emit, validate
from growth import exact, limits, pool, power
from overlap import blind, check as old_check, old_buckets, revise, table
from v2 import estimate


def corrected(inputs, v2):
    """Use one possible extra hash entry, without adding an output group."""
    cap, batch = v2["group_cap"], inputs["batch_rows"]
    blind(inputs, v2)  # enforce the same supported experimental dimensions
    ceiling = limits(inputs["rows"], batch, inputs["domain"])
    b = old_buckets(cap + 1)
    ceiling["pool_bytes"] = pool(cap+1, batch, ceiling["result_bytes"])
    return revise(v2, batch, b, 2*(7*b//8-1), ceiling["result_bytes"],
                  ceiling["pool_bytes"]), ceiling


def model(job, v2):
    """Exact only for these fixtures. Each batch ends on a repeated key."""
    inputs = job["input"]
    batch = inputs["batch_rows"]
    groups = job["groups"]
    first = job["first"]
    step = batch//8
    if (groups < 65536 or groups*8 != inputs["rows"] or
            not step <= first <= 2*step or groups > v2["group_cap"]):
        raise ValueError("outside eight-copy design")
    arrivals = [first] + [min(groups, n+step) for n in range(step, groups, step)]
    pred = exact(arrivals, batch)
    b = old_buckets(groups+1)
    crossing = next(i for i, g in enumerate(arrivals) if g >= 7*b//8)
    counts, resizes, events, callbacks = [], [], [], {}
    count = 0
    for i, seen in enumerate(arrivals):
        if seen > count:
            count = max(4, seen, 2*count)
            resizes.append(i)
        counts.append(count)
        size = pool(seen+1, batch, 8*(power(max(128, seen))+count))
        if not events or size != events[-1]:
            callbacks[i] = len(events)
            events.append(size)
    pred["reservations"] = events
    prior = counts[crossing-1]
    near = min(resizes, key=lambda i: abs(i-crossing))
    witness = dict(b=b, batch=crossing+1, count_batch=near+1,
                   table_callback=callbacks[crossing], count_callback=callbacks[near],
                   prior_bytes=8*prior, next_bytes=8*counts[near],
                   key_bytes=8*b, old_bytes=table(b), new_bytes=table(2*b))
    buffers = pred["key_bytes"]+pred["count_bytes"]
    history = revise(v2, batch, b, prior, buffers, events[-1])
    estimate_only, ceiling = corrected(inputs, v2)
    return dict(job=job, grant=blind(inputs, v2), v2=v2, exact=pred, witness=witness,
                history=history, corrected=estimate_only, limits=ceiling)


def schedule(binary):
    cases = []
    for name, g, n, first in [
        ("reference", 749991, 8192, 1024),
        ("resize-before", 749991, 8192, 1787),
        ("resize-same", 749991, 8192, 1788),
        ("resize-after", 749991, 8192, 1793),
        ("edge-minus", 229375, 4096, 895),
        ("edge-equal", 229376, 4096, 895),
        ("edge-plus", 229377, 4096, 895),
        ("small-equal", 114688, 2048, 448),
    ]:
        i = dict(id=name, rows=8*g, batch_rows=n, domain=g,
                 shape="int64_count", budget_pct=100, strict=False)
        v2 = estimate(binary, i)["grant"]
        cases.append(model(dict(input=i, groups=g, first=first), v2))
    return cases


def check(case, out):
    # Keep the original binary and physical admission decisions. Separate its
    # misses from those of the new forecast on the very same trace.
    row = old_check(case, out)
    failures = row["failures"]
    row["original_pool_headroom"] = case["grant"]["engine_pool"] - max(out["trace"]["reservations"])
    row["original_misses"] = (["pool"] if row["original_pool_headroom"] < 0 else [])
    for part in ("work", "total"):
        previous = "blind_" + part
        row["original_"+part+"_headroom"] = row.pop(previous+"_headroom")
        if previous in failures:
            row["original_misses"].append(part)
            failures.remove(previous)
        delta = case["corrected"][part] - row[part+"_peak"]
        row["corrected_"+part+"_headroom"] = delta
        if delta < 0:
            failures.append("corrected_"+part)
    return row


def replay(root):
    """Retrospective analysis only. Never change the original verdict."""
    cases = json.loads((root / "predictions.json").read_text())
    lines = (root / "observations.jsonl").read_text().splitlines()[1:]
    return [validate(model(c["job"], c["v2"]), json.loads(line), check)
            for c, line in zip(cases, lines, strict=True)]


if __name__ == "__main__":
    if sys.argv[1] == "retrospective":
        emit(replay(Path(sys.argv[2])))
    elif sys.argv[1] == "forecast":
        binary, raw = sys.argv[2:]
        inputs = json.loads(raw)
        v2 = estimate(binary, inputs)
        if "unknown" in v2:
            emit(v2)
        else:
            grant, ceiling = corrected(inputs, v2["grant"])
            emit(dict(classification="estimated", grant=grant, limits=ceiling))
    else:
        cli(schedule, check)
