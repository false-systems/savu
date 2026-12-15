"""Move one 64-pair large burst while preserving the number of each query."""
import json
from pathlib import Path
from statistics import median
import sys

from experiment import cli, emit, forecast
from sustained import MIB, PAIRS, REPEAT_SIZES, check as check_series, fixture as series_fixture


PREFIXES = (16, 32, 48, 64)
PROBES = (81, 97, 113)  # one-based pair numbers
PASSES = (1, 2, 3, 4)
SETTINGS = ("default", "one")
JUMP = 16*MIB


def fixture(prefix, repeat, setting):
    if prefix not in PREFIXES:
        raise ValueError("unexpected burst position")
    c = series_fixture("burst", repeat, setting, dimensions=REPEAT_SIZES)
    for i, query in enumerate(c["queries"]):
        query["job"]["input"]["id"] = f"shift{prefix}-{repeat}-{setting}-{i}"
    c["job"]["handoff"]["sustained"] = dict(shifted=dict(small_before=prefix))
    c["prefix"] = prefix
    return c


def schedule(binary):
    cases = []
    for repeat in PASSES:
        # Balanced four-position order. Each position sees each setting first twice.
        for offset in (0, 1, 3, 2):
            prefix = PREFIXES[(repeat-1+offset) % 4]
            for setting in (SETTINGS if repeat % 2 else SETTINGS[::-1]):
                c = fixture(prefix, repeat, setting)
                for q in c["queries"]:
                    i = q["job"]["input"]
                    if forecast(binary, i) != dict(classification="estimated", plan=q["plan"]):
                        raise ValueError(f"forecast mismatch for {i['id']}")
                cases.append(c)
    return cases


def check(c, out):
    prefix = c["prefix"]
    if prefix not in PREFIXES or c["job"]["handoff"]["sustained"] != dict(
            shifted=dict(small_before=prefix)):
        raise ValueError("invalid shift")
    order = [0]*prefix + [1]*64 + [0]*(64-prefix)
    row = check_series(c, out, expected_indices=order)
    samples = [r["released"] for r in out["rounds"]]
    values = [s["process_anon"] for s in samples]
    # The next pair is indexed by the number of pairs already completed.
    stop = prefix + 64
    returning = stop < PAIRS
    baseline = median(values[prefix-8:prefix])
    jumps = {str(n): values[n-1]-values[n-2] for n in PROBES}
    def delta(field):
        return samples[stop][field]-samples[stop-1][field] if returning else None

    # Fixed windows from the centered study can mix sizes here. Only compare
    # small pairs, and report no return-window metric for the end control.
    for field in ("anonymous_change", "current_change", "live_change", "flat_windows"):
        del row[field]
    row.update(prefix=prefix, first_small=stop+1 if returning else None,
               probe_changes=jumps, return_change=delta("process_anon"),
               current_at_return_change=delta("current"), live_at_return_change=delta("live"),
               baseline=baseline, last_large=values[stop-1],
               first_return=values[stop] if returning else None,
               next_eight=median(values[stop:stop+8])-baseline if returning else None,
               last_eight=median(values[-8:])-baseline if returning else None)
    return row


def compare(rows):
    by_key = {(r["prefix"], r["repeat"], r["setting"]): r for r in rows}
    keys = {(p, n, a) for p in PREFIXES for n in PASSES for a in SETTINGS}
    if set(by_key) != keys or len(rows) != len(keys) or any(r["failures"] for r in rows):
        raise ValueError("need a complete validated schedule")
    if len({r["budget"] for r in rows}) != 1:
        raise ValueError("unmatched host budgets")
    groups = []
    for setting in SETTINGS:
        blocks = []
        for prefix in PREFIXES:
            block = [by_key[prefix, n, setting] for n in PASSES]
            first = prefix+65 if prefix < 64 else None
            if any(r["first_small"] != first for r in block):
                raise ValueError("return position changed")
            hits = {str(p): sum(r["probe_changes"][str(p)] >= JUMP for r in block)
                    for p in PROBES}
            blocks.append(dict(prefix=prefix, first_small=first, jumps=hits,
                               changes=[r["return_change"] for r in block],
                               elevated_next_eight=sum(r["next_eight"] >= JUMP for r in block)
                               if first else None,
                               elevated_last_eight=sum(r["last_eight"] >= JUMP for r in block)
                               if first else None))
        on_target = [b["jumps"][str(b["first_small"])] for b in blocks if b["first_small"]]
        controls = [b["jumps"][str(p)] for b in blocks for p in PROBES if b["first_small"] != p]
        groups.append(dict(setting=setting, blocks=blocks, on_target=sum(on_target),
                           controls=sum(controls), follows_return=min(on_target) >= 3 and max(controls) <= 1))
    return dict(groups=groups, threshold=JUMP, queries=len(rows)*2*PAIRS,
                above_budget=sum(r["first_crossing"] is not None for r in rows))


if __name__ == "__main__":
    if sys.argv[1:2] == ["compare"]:
        emit(compare(json.loads(Path(sys.argv[2]).read_text())))
    else:
        cli(schedule, check)
