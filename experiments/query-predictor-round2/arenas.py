"""Measure the change in the mixed versus fresh peak gap under one glibc arena."""
import json
from pathlib import Path
import sys
import xml.etree.ElementTree as ET

from experiment import cli, emit, forecast
from retention import MIB, THREADS, check as check_retention, fixture


def arm(groups, repeat, mode, setting):
    c = fixture(groups, repeat, mode)
    c["job"]["input"]["id"] += "-" + setting[:3]
    # The common runner passes "additional" as the measure subcommand's last argument.
    c["additional"] = setting
    return c


def schedule(binary):
    cases = []
    order = ("mixed", "fresh", "main", "reuse")
    for repeat in (1, 2):
        for groups in (229376, 458752):
            for mode in order if repeat == 1 else reversed(order):
                for setting in (("one", "default") if repeat == 1 else ("default", "one")):
                    c = arm(groups, repeat, mode, setting)
                    i = c["job"]["input"]
                    if forecast(binary, i) != dict(classification="estimated", plan=c["plan"]):
                        raise ValueError(f"forecast mismatch for {i['id']}")
                    cases.append(c)
    return cases


def heaps(xml):
    try:
        root = ET.fromstring(xml)
    except ET.ParseError as error:
        raise ValueError("invalid malloc_info XML") from error
    if root.tag != "malloc" or root.get("version") != "1":
        raise ValueError("unknown malloc_info format")
    entries = root.findall("heap")
    if not entries or any(h.get("nr") != str(i) for i, h in enumerate(entries)):
        raise ValueError("invalid heap sequence")
    return len(entries)


def check(c, out):
    row = check_retention(c, out)
    allocator = out["allocator"]
    setting = allocator["setting"]
    count = heaps(allocator["xml"])
    if setting != c["additional"] or (setting == "one" and count != 1):
        raise ValueError("arena intervention not verified")
    start = out["samples"][0]["process_anon"]
    row.update(setting=setting, arenas=count,
               idle_growth=row["anon_before"]-start, residual=row["anon_after"]-start,
               over_budget=row["kernel_peak"]-row["budget"])
    return row


def compare(rows):
    by_key = {(r["groups"], r["repeat"], r["mode"], r["setting"]): r for r in rows}
    keys = {(g, n, m, a) for g in (229376, 458752) for n in (1, 2)
            for m in THREADS for a in ("default", "one")}
    if set(by_key) != keys or len(rows) != len(keys) or any(r["failures"] for r in rows):
        raise ValueError("need a complete validated schedule")
    blocks = []
    for groups in (229376, 458752):
        for repeat in (1, 2):
            default = {m: by_key[groups, repeat, m, "default"] for m in THREADS}
            one = {m: by_key[groups, repeat, m, "one"] for m in THREADS}
            if len({r["budget"] for r in [*default.values(), *one.values()]}) != 1:
                raise ValueError("unmatched budgets")
            gap = default["mixed"]["kernel_peak"] - default["fresh"]["kernel_peak"]
            capped = one["mixed"]["kernel_peak"] - one["fresh"]["kernel_peak"]
            saved = {m: default[m]["kernel_peak"] - one[m]["kernel_peak"] for m in THREADS}
            blocks.append(dict(groups=groups, repeat=repeat,
                               default_arenas={m: r["arenas"] for m, r in default.items()},
                               default_gap=gap, one_gap=capped, gap_reduction=gap-capped,
                               peak_reduction=saved,
                               reproduced=gap >= 4*MIB, small_gap=abs(capped) < 4*MIB,
                               mixed_improved=saved["mixed"] >= 4*MIB,
                               main_stable=abs(saved["main"]) < 4*MIB))
    return dict(blocks=blocks, above_budget={a: sum(r["over_budget"] > 0 for r in rows
                                                 if r["setting"] == a)
                                            for a in ("default", "one")})


if __name__ == "__main__":
    if sys.argv[1:2] == ["compare"]:
        emit(compare(json.loads(Path(sys.argv[2]).read_text())))
    else:
        cli(schedule, check)
