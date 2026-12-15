"""Change either worker's query at pair 96 and measure the return at 97."""
import json
from pathlib import Path
from statistics import median
import sys

from burst_length import STOP, measure_return
from burst_position import JUMP, PASSES, SETTINGS
from experiment import cli, emit, forecast
from sustained import PAIRS, REPEAT_SIZES, check as check_series, fixture as series_fixture

ARMS = ("SS", "LS", "SL", "LL")


def fixture(arm, repeat, setting, *, dimensions=REPEAT_SIZES):
    if arm not in ARMS:
        raise ValueError("invalid worker assignment")
    c = series_fixture("burst", repeat, setting, dimensions=dimensions)
    for i, query in enumerate(c["queries"]):
        query["job"]["input"]["id"] = f"probe-{arm}-{repeat}-{setting}-{i}"
    c["job"]["handoff"]["sustained"] = dict(probe=dict(large=[x == "L" for x in arm]))
    c["arm"] = arm
    return c


def schedule(binary):
    cases = []
    for repeat in PASSES:
        for offset in (0, 1, 3, 2):
            arm = ARMS[(repeat-1+offset) % len(ARMS)]
            for setting in (SETTINGS if repeat % 2 else SETTINGS[::-1]):
                c = fixture(arm, repeat, setting)
                for q in c["queries"]:
                    i = q["job"]["input"]
                    if forecast(binary, i) != dict(classification="estimated", plan=q["plan"]):
                        raise ValueError(f"forecast mismatch for {i['id']}")
                cases.append(c)
    return cases


def check(c, out, *, drop_b_first=None):
    arm = c["arm"]
    probe = dict(large=[x == "L" for x in arm])
    if drop_b_first is not None:
        probe["drop_b_first"] = drop_b_first
        if any("drop_b_first" not in r for r in out["rounds"]):
            raise ValueError("missing release order")
    if arm not in ARMS or c["job"]["handoff"]["sustained"] != dict(probe=probe):
        raise ValueError("invalid probe")
    order = [[0, 0] for _ in range(PAIRS)]
    order[STOP-1] = [int(x == "L") for x in arm]
    if any("indices" not in r for r in out["rounds"]):
        raise ValueError("missing worker assignments")
    row = check_series(c, out, expected_indices=order, reverse_at=STOP-1 if drop_b_first else None)
    measure_return(row, out)
    probe = out["rounds"][STOP-1]
    row.update(arm=arm, probe_grant=probe["requests"][0]["at_factory"],
               probe_replies=probe["both"], probe_remaining=probe["remaining"],
               probe_live_step=out["rounds"][STOP]["released"]["live"]-probe["released"]["live"])
    return row


def compare(rows):
    by_key = {(r["arm"], r["repeat"], r["setting"]): r for r in rows}
    keys = {(arm, n, a) for arm in ARMS for n in PASSES for a in SETTINGS}
    if set(by_key) != keys or len(rows) != len(keys) or any(r["failures"] for r in rows):
        raise ValueError("need a complete validated schedule")
    if len({r["budget"] for r in rows}) != 1:
        raise ValueError("unmatched host budgets")
    groups = []
    for setting in SETTINGS:
        blocks = {}
        for arm in ARMS:
            block = [by_key[arm, n, setting] for n in PASSES]
            blocks[arm] = dict(
                median_step=median(r["step"] for r in block),
                median_last_eight=median(r["last_eight"] for r in block),
                counts=[dict(threshold=t, jumps=sum(r["step"] >= t for r in block),
                             sustained=sum(min(r["first_eight"], r["last_eight"]) >= t
                                           for r in block)) for t in (JUMP//2, JUMP)])
        # Matched contrasts, in pass order. Positive means a larger rise for A.
        a_minus_b = {field: [by_key["LS", n, setting][field]-by_key["SL", n, setting][field]
                             for n in PASSES] for field in ("step", "last_eight")}
        groups.append(dict(setting=setting, blocks=blocks, a_minus_b=a_minus_b))
    return dict(groups=groups, queries=len(rows)*2*PAIRS,
                above_budget=sum(r["first_crossing"] is not None for r in rows))


if __name__ == "__main__":
    if sys.argv[1:2] == ["compare"]:
        emit(compare(json.loads(Path(sys.argv[2]).read_text())))
    else:
        cli(schedule, check)
