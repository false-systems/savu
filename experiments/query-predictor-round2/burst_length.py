"""Vary the number of large pairs immediately before small pair 97."""
import json
from pathlib import Path
from statistics import median
import sys

from burst_position import JUMP, PASSES, SETTINGS
from experiment import cli, emit, forecast
from sustained import PAIRS, REPEAT_SIZES, check as check_series, fixture as series_fixture

LENGTHS = (0, 1, 2, 4, 8, 16, 32, 64)
STOP = 96  # number of pairs completed before the probe


def fixture(length, repeat, setting):
    if length not in LENGTHS:
        raise ValueError("unexpected burst length")
    # Keep both plans and the same large host even for the small-only control.
    c = series_fixture("burst", repeat, setting, dimensions=REPEAT_SIZES)
    for i, query in enumerate(c["queries"]):
        query["job"]["input"]["id"] = f"length{length}-{repeat}-{setting}-{i}"
    c["job"]["handoff"]["sustained"] = dict(length=dict(large_pairs=length))
    c["length"] = length
    return c


def schedule(binary):
    cases = []
    mixed = (4, 32, 1, 8, 64, 0, 16, 2)
    for repeat, order in zip(PASSES, (LENGTHS, LENGTHS[::-1], mixed, mixed[::-1])):
        for length in order:
            for setting in (SETTINGS if repeat % 2 else SETTINGS[::-1]):
                c = fixture(length, repeat, setting)
                for q in c["queries"]:
                    i = q["job"]["input"]
                    if forecast(binary, i) != dict(classification="estimated", plan=q["plan"]):
                        raise ValueError(f"forecast mismatch for {i['id']}")
                cases.append(c)
    return cases


def check(c, out):
    length = c["length"]
    if length not in LENGTHS or c["job"]["handoff"]["sustained"] != dict(
            length=dict(large_pairs=length)):
        raise ValueError("invalid length")
    order = [0]*(STOP-length) + [1]*length + [0]*(PAIRS-STOP)
    row = check_series(c, out, expected_indices=order)
    row["length"] = length
    measure_return(row, out)
    return row


def measure_return(row, out):
    for field in ("anonymous_change", "current_change", "live_change", "flat_windows"):
        del row[field]
    samples = [r["released"] for r in out["rounds"]]
    # The same small pairs (25–32) precede every intervention.
    start = STOP-max(LENGTHS)
    before = samples[start-8:start]
    baseline = median(s["process_anon"] for s in before)
    live = median(s["live"] for s in before)
    tail = [s["process_anon"]-baseline for s in samples[STOP:]]
    row.update(baseline=baseline, pair96=samples[STOP-1]["process_anon"],
               step=samples[STOP]["process_anon"]-samples[STOP-1]["process_anon"],
               first_eight=median(tail[:8]), last_eight=median(tail[-8:]),
               tail_min=min(tail), tail_max=max(tail),
               max_live_drift=max(abs(s["live"]-live) for s in samples[STOP:]))


def compare(rows):
    by_key = {(r["length"], r["repeat"], r["setting"]): r for r in rows}
    keys = {(l, n, a) for l in LENGTHS for n in PASSES for a in SETTINGS}
    if set(by_key) != keys or len(rows) != len(keys) or any(r["failures"] for r in rows):
        raise ValueError("need a complete validated schedule")
    if len({r["budget"] for r in rows}) != 1:
        raise ValueError("unmatched host budgets")
    groups = []
    for setting in SETTINGS:
        blocks = []
        for length in LENGTHS:
            block = [by_key[length, n, setting] for n in PASSES]
            blocks.append(dict(length=length,
                               jumps=sum(r["step"] >= JUMP for r in block),
                               sustained=sum(min(r["first_eight"], r["last_eight"]) >= JUMP
                                             for r in block),
                               median_step=median(r["step"] for r in block),
                               median_last_eight=median(r["last_eight"] for r in block)))

        def shortest(field):
            if blocks[0][field] > 1:
                return None
            return next((b["length"] for b in blocks[1:] if b[field] >= 3), None)

        groups.append(dict(setting=setting, blocks=blocks, shortest_jump=shortest("jumps"),
                           shortest_sustained=shortest("sustained")))
    return dict(groups=groups, threshold=JUMP, queries=len(rows)*2*PAIRS,
                above_budget=sum(r["first_crossing"] is not None for r in rows))


if __name__ == "__main__":
    if sys.argv[1:2] == ["compare"]:
        emit(compare(json.loads(Path(sys.argv[2]).read_text())))
    else:
        cli(schedule, check)
