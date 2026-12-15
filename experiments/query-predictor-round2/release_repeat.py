"""Repeat the release-order study around the full-table boundary."""
import json
from pathlib import Path
import sys

from experiment import cli, emit
from release_order import (HALF, JUMP, STOP, check as check_order,
                           compare as compare_order, schedule as order_schedule)

BATCHES = (320, 447, 448)


def dimensions(n):
    if n not in BATCHES:
        raise ValueError("unexpected batch count")
    return {n*512: 4096, n*1024: 8192}


def schedule(binary):
    studies = {}
    for n in BATCHES:
        cases = order_schedule(binary, dimensions=dimensions(n), tag=f"b{n}")
        for c in cases:
            c["batches"] = n
            c["job"]["handoff"]["sample_held"] = True
        studies[n] = cases
    # Retain each original A/B comparison and rotate which size goes first.
    result = []
    for i in range(0, len(studies[BATCHES[0]]), 2):
        for j in range(len(BATCHES)):
            n = BATCHES[(i//2+j) % len(BATCHES)]
            result.extend(studies[n][i:i+2])
    return result


def check(c, out):
    n = c["batches"]
    inputs = [q["job"]["input"] for q in c["queries"]]
    if ([(i["domain"], i["batch_rows"]) for i in inputs] != list(dimensions(n).items())
            or any(i["rows"] != n*i["batch_rows"] for i in inputs)
            or not c["job"]["handoff"].get("sample_held")):
        raise ValueError("size or observation changed")
    row = check_order(c, out)
    prior = out["rounds"][STOP-2]["released"]
    after = out["rounds"][STOP-1]["released"]
    held = out.get("held")
    if (not held or held["reserved"] != row["probe_replies"]
            or held["reserved"] != sum(q["plan"]["response_bound"] for q in c["queries"])
            or not 0 < held["process_anon"] or not 0 < held["current"] <= held["kernel_peak"]
            or not prior["kernel_peak"] <= held["kernel_peak"] <= after["kernel_peak"]
            or not prior["total_peak"] <= held["total_peak"] <= after["total_peak"]
            or held["live"] > held["total_peak"]):
        raise ValueError("invalid pre-release sample")
    if min(row["early"], row["step"]) >= HALF:
        timing = "split"
    elif abs(row["early"]) < HALF and row["step"] >= JUMP:
        timing = "delayed"
    else:
        timing = "other"
    row.update(batches=n, timing=timing, held_peak=held["kernel_peak"],
               held_anon=held["process_anon"], held_current=held["current"],
               held_live=held["live"], peak96=after["kernel_peak"],
               held_growth=held["process_anon"]-prior["process_anon"],
               release_change=after["process_anon"]-held["process_anon"])
    return row


def separation(rows, field):
    # A missing class gives no comparison, even if every observed peak is high.
    ranges = {}
    for timing in ("split", "delayed", "other"):
        values = [r[field] for r in rows if r["timing"] == timing]
        ranges[timing] = [min(values), max(values)] if values else None
    gap = None
    if ranges["split"] and ranges["delayed"]:
        gap = ranges["split"][0]-ranges["delayed"][1]
    return dict(ranges=ranges, gap=gap)


def compare(rows):
    if {r["batches"] for r in rows} != set(BATCHES):
        raise ValueError("incomplete or unexpected sizes")
    results = []
    for n in BATCHES:
        study = [r for r in rows if r["batches"] == n]
        result = compare_order(study)
        for group in result["groups"]:
            block = [r for r in study if r["setting"] == group["setting"]]
            group["counts"] = {t: sum(r["timing"] == t for r in block)
                               for t in ("split", "delayed", "other")}
            for field in ("held_peak", "held_anon", "held_current", "peak96", "kernel_peak"):
                group[field] = separation(block, field)
            group["peak_set_before_release"] = sum(r["held_peak"] == r["kernel_peak"]
                                                    for r in block)
        results.append(dict(batches=n, budget=study[0]["budget"], **result))
    return dict(studies=results, queries=sum(s["queries"] for s in results),
                above_budget=sum(s["above_budget"] for s in results))


if __name__ == "__main__":
    if sys.argv[1:2] == ["compare"]:
        emit(compare(json.loads(Path(sys.argv[2]).read_text())))
    else:
        cli(schedule, check)
