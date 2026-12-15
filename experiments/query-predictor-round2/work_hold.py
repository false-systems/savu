"""Delay the small worker's work release through the large worker's batch 224."""
import json
from pathlib import Path
from statistics import median
import sys

from execution_phases import (PASSES, SIZES, check as check_phases, run_pass,
                              trajectory)
from experiment import cli, emit, forecast
from release_order import ARMS, ORDERS, STOP, fixture
from release_repeat import dimensions, separation
from sustained import PAIRS

BOUNDARY = 224


def schedule(binary):
    cases = []
    for repeat in PASSES:
        for i, (arm, first) in enumerate((("LS", "A"), ("SL", "B"), ("LS", "B"), ("SL", "A"))):
            for n in (SIZES if (i+repeat) % 2 else SIZES[::-1]):
                for hold in ((False, True) if (i+repeat+n) % 2 == 0 else (True, False)):
                    c = fixture(arm, repeat, "default", first, dimensions=dimensions(n),
                                tag=f"hold{n}-{int(hold)}")
                    c["batches"] = n
                    c["job"]["handoff"].update(sample_held=True, trace_batches=True,
                                                 hold_small_work=hold)
                    for q in c["queries"]:
                        inputs = q["job"]["input"]
                        if forecast(binary, inputs) != dict(classification="estimated", plan=q["plan"]):
                            raise ValueError(f"forecast mismatch for {inputs['id']}")
                    cases.append(c)
    return cases


def release(small, large, hold):
    encoded, before, dropped = small[-3:]
    boundary = large[BOUNDARY+2]
    if (before["stage"] != "before_drop" or before["completed"] or before["engine"]
            or not encoded["end_ns"] <= before["start_ns"] <= before["end_ns"] <= dropped["start_ns"]
            or not 0 < before["current"] <= before["peak"]
            or not encoded["peak"] <= before["peak"] <= dropped["peak"]):
        raise ValueError("invalid small work release sample")
    if hold and before["start_ns"] < boundary["end_ns"]:
        raise ValueError("work released before large boundary")
    return dict(hold=hold, encoded_before=encoded["end_ns"] < boundary["start_ns"],
                dropped_before=dropped["end_ns"] < boundary["start_ns"],
                wait_ns=before["start_ns"]-encoded["end_ns"],
                offset_ns=before["start_ns"]-boundary["end_ns"],
                drop_ns=dropped["end_ns"]-before["start_ns"],
                drop_change=dropped["current"]-before["current"],
                current224=boundary["current"], peak224=boundary["peak"],
                growth224=boundary["peak"]-large[BOUNDARY+1]["peak"])


def check(c, out):
    setup = c["job"]["handoff"]
    hold = setup["hold_small_work"]
    if (type(hold) is not bool or out["hold_small_work"] is not hold
            or setup["trace_batches"] is not True or c["arm"] not in ARMS
            or len(out["phases"]) != 2):
        raise ValueError("wrong release intervention")
    small, large = (out["phases"][c["arm"].index(role)]["marks"] for role in "SL")
    if len(small) != c["batches"]+8 or len(large) != c["batches"]+7:
        raise ValueError("incomplete worker traces")
    # Validate the extra sample separately and retain every original trace check.
    phases = list(out["phases"])
    phases[c["arm"].index("S")] = dict(marks=small[:-2]+small[-1:])
    row = check_phases(c, dict(out, phases=phases))
    row.update(release(small, large, hold))
    probe = out["rounds"][STOP-1]
    row["pair_ns"] = probe["elapsed_ns"]
    row["grant_before_drop"] = probe["requests"][c["arm"].index("S")]["at_encode"]
    row["both_paid"] = row["grant_before_drop"] == row["probe_grant"]
    return row


def compare(rows):
    by_key = {(r["batches"], r["repeat"], r["arm"], r["first"], r["hold"]): r for r in rows}
    keys = {(n, p, a, f, h) for n in SIZES for p in PASSES for a in ARMS for f in ORDERS
            for h in (False, True)}
    if set(by_key) != keys or len(rows) != len(keys) or any(r["failures"] for r in rows):
        raise ValueError("need a complete validated schedule")
    groups, pairs = [], []
    for n in SIZES:
        selected = [r for r in rows if r["batches"] == n]
        if len({r["budget"] for r in selected}) != 1:
            raise ValueError("unmatched host budgets")
        for hold in (False, True):
            block = [r for r in selected if r["hold"] == hold]
            curve = trajectory(block, "L", n)
            groups.append(dict(
                batches=n, hold=hold,
                counts={t: sum(r["timing"] == t for r in block) for t in ("split", "delayed", "other")},
                checks={k: sum(r[k] for r in block) for k in ("both_paid", "encoded_before", "dropped_before")},
                first_stable=curve["first_stable"] if curve else None,
                peak224=separation(block, "peak224"), held=separation(block, "held_peak"),
                medians={k: median(r[k] for r in block) for k in
                         ("current224", "peak224", "growth224", "held_peak", "last_eight", "wait_ns", "pair_ns")}))
        deltas = []
        for r in selected:
            if r["hold"]:
                a = by_key[n, r["repeat"], r["arm"], r["first"], False]
                changes = {k: r[k]-a[k] for k in
                           ("current224", "peak224", "growth224", "held_peak", "last_eight", "pair_ns")}
                deltas.append(dict(normal=a["id"], held=r["id"], changes=changes))
        pairs.append(dict(batches=n, deltas=deltas,
                          median_change={k: median(d["changes"][k] for d in deltas)
                                         for k in deltas[0]["changes"]}))
    return dict(groups=groups, pairs=pairs, queries=len(rows)*2*PAIRS,
                above_budget=sum(r["first_crossing"] is not None for r in rows))


if __name__ == "__main__":
    if sys.argv[1:2] == ["pass"]:
        run_pass(*sys.argv[2:], make_cases=schedule, inspect=check)
    elif sys.argv[1:2] == ["compare"]:
        emit(compare(json.loads(Path(sys.argv[2]).read_text())))
    else:
        cli(schedule, check)
