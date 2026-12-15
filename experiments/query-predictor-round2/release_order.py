"""Hold dispatch fixed and reverse the two unequal replies only at pair 96."""
import json
from pathlib import Path
from statistics import median
import sys

from burst_length import STOP
from sustained import PAIRS, REPEAT_SIZES
from burst_position import JUMP, PASSES, SETTINGS
from experiment import cli, emit, forecast
from single_worker import check as check_probe, fixture as probe_fixture

ARMS = ("LS", "SL")
ORDERS = ("A", "B")
HALF = JUMP // 2


def fixture(arm, repeat, setting, first, *, dimensions=REPEAT_SIZES, tag="release"):
    if arm not in ARMS or first not in ORDERS:
        raise ValueError("expected a mixed pair and a release order")
    c = probe_fixture(arm, repeat, setting, dimensions=dimensions)
    for i, query in enumerate(c["queries"]):
        query["job"]["input"]["id"] = f"{tag}-{arm}-{first}-{repeat}-{setting}-{i}"
    c["job"]["handoff"]["sustained"]["probe"]["drop_b_first"] = first == "B"
    c["first"] = first
    return c


def schedule(binary, *, dimensions=REPEAT_SIZES, tag="release"):
    cases = []
    blocks = [(arm, setting) for arm in ARMS for setting in SETTINGS]
    for repeat in PASSES:
        for offset in (0, 1, 3, 2):
            arm, setting = blocks[(repeat-1+offset) % len(blocks)]
            # Keep each A/B contrast adjacent. Each order leads twice per block.
            for first in (ORDERS if repeat in (1, 4) else ORDERS[::-1]):
                c = fixture(arm, repeat, setting, first, dimensions=dimensions, tag=tag)
                for q in c["queries"]:
                    i = q["job"]["input"]
                    if forecast(binary, i) != dict(classification="estimated", plan=q["plan"]):
                        raise ValueError(f"forecast mismatch for {i['id']}")
                cases.append(c)
    return cases


def check(c, out):
    first, arm = c["first"], c["arm"]
    if first not in ORDERS or arm not in ARMS:
        raise ValueError("invalid intervention")
    row = check_probe(c, out, drop_b_first=first == "B")
    before = out["rounds"][STOP-2]["released"]
    row.update(first=first, large_first=arm[ORDERS.index(first)] == "L",
               early=row["pair96"]-before["process_anon"],
               early_live=out["rounds"][STOP-1]["released"]["live"]-before["live"])
    return row


def compare(rows):
    by_key = {(r["arm"], r["repeat"], r["setting"], r["first"]): r for r in rows}
    keys = {(a, n, s, f) for a in ARMS for n in PASSES for s in SETTINGS for f in ORDERS}
    if set(by_key) != keys or len(rows) != len(keys) or any(r["failures"] for r in rows):
        raise ValueError("need a complete validated schedule")
    if len({r["budget"] for r in rows}) != 1:
        raise ValueError("unmatched host budgets")
    groups = []
    for setting in SETTINGS:
        blocks = []
        for arm in ARMS:
            paired = {}
            for first in ORDERS:
                block = [by_key[arm, n, setting, first] for n in PASSES]
                large_first = arm[ORDERS.index(first)] == "L"
                if any(r["large_first"] != large_first for r in block):
                    raise ValueError("release label changed")
                paired[large_first] = block
            counts = []
            for large_first, block in paired.items():
                counts.append(dict(large_first=large_first,
                                   split=sum(min(r["early"], r["step"]) >= HALF for r in block),
                                   delayed=sum(abs(r["early"]) < HALF and r["step"] >= JUMP
                                               for r in block),
                                   sustained=sum(min(r["first_eight"], r["last_eight"]) >= JUMP
                                                 for r in block),
                                   median_early=median(r["early"] for r in block),
                                   median_step=median(r["step"] for r in block),
                                   median_last_eight=median(r["last_eight"] for r in block)))
            contrasts = {k: [l[k]-s[k] for l, s in zip(paired[True], paired[False])]
                         for k in ("early", "step", "last_eight")}
            blocks.append(dict(arm=arm, orders=counts, large_first_minus_small_first=contrasts))
        groups.append(dict(setting=setting, blocks=blocks))
    return dict(groups=groups, queries=len(rows)*2*PAIRS,
                above_budget=sum(r["first_crossing"] is not None for r in rows))


if __name__ == "__main__":
    if sys.argv[1:2] == ["compare"]:
        emit(compare(json.loads(Path(sys.argv[2]).read_text())))
    else:
        cli(schedule, check)
