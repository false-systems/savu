"""Recompute the admission-cycle results from per-process output and cgroup events."""
import csv
import json
from pathlib import Path
import re
from statistics import median
import sys

CLAIMS = {"N": 7_897_088, "D": 11_567_104}
MODES = ("Direct", "Peak", "Savu")
MIB = 1 << 20
FIELDS = ("mode,mib,rep,order,a,b,peak_a,peak_b,combined,overlap,refused_a,refused_b,"
          "waits_a,waits_b,wait_us_a,wait_us_b,safety_waits,elapsed_us,before,sampled_peak,samples,after,final")


def events(lines):
    pairs = [line.split() for line in lines]
    counters = {k: int(v) for k, v in pairs}
    assert len(counters) == len(pairs)
    for key in ("high", "max", "oom", "oom_kill", "oom_group_kill"):
        assert counters[key] == 0, (key, counters)


def pod(raw, role):
    start = (raw / f"{role}.start").read_text().splitlines()
    end = (raw / f"{role}.end").read_text().splitlines()
    assert re.fullmatch(r"[a-f0-9]{64}  bench", start[0]) and start[0] == end[0]
    assert start[1] == "granted" or start[1].startswith("incomplete hierarchy: ")
    q, period = map(int, start[2].removeprefix("cpu.max ").split())
    assert q == period > 0
    assert start[3:5] == ["memory.max 805306368", "memory.swap.max 0"]
    peaks = []
    for lines in (start[5:], end[1:]):
        current = int(lines[0].removeprefix("memory.current "))
        peak = int(lines[1].removeprefix("memory.peak "))
        assert 0 < current <= peak <= 768 * MIB
        peaks.append(peak)
        events([lines[2].removeprefix("memory.events ")] + lines[3:])
    assert peaks[0] <= peaks[1]
    return {"binary": start[0].split()[0], "pressure_probe": start[1], "peak": peaks[1]}


def trial(raw, mode, limit, rep, pod_peak):
    path = raw / str(limit) / f"{rep}-{mode.lower()}.csv"
    events(path.with_suffix(".events").read_text().splitlines())
    lines = path.read_text().splitlines()
    assert len(lines) == 2 and lines[0] == FIELDS, path
    row, = csv.DictReader(lines)
    assert None not in row
    for field in FIELDS.split(","):
        if field not in ("mode", "a", "b", "order"):
            row[field] = int(row[field])
            assert row[field] >= 0
    assert (row["mode"], row["mib"], row["rep"]) == (mode, limit, rep)
    assert row["order"] == ("ND" if rep % 2 else "DN")
    assert row["final"] == 0 and row["samples"] > 0
    assert 0 < row["before"] <= row["sampled_peak"] <= pod_peak
    assert 0 < row["after"] <= pod_peak
    for owner, key in zip("ab", row["order"]):
        peak = row["peak_" + owner]
        assert peak <= CLAIMS[key]
        if row[owner] == "ok":
            assert peak == CLAIMS[key] and row["refused_" + owner] == 0
        else:
            assert row[owner] == "refused" and mode == "Direct" and row["refused_" + owner] > 0
        assert row["wait_us_" + owner] <= row["elapsed_us"]
        if not row["waits_" + owner]:
            assert not row["wait_us_" + owner]
    assert row["combined"] == max(row["peak_a"], row["peak_b"], row["overlap"])
    assert row["combined"] <= min(limit * MIB, row["peak_a"] + row["peak_b"])
    waits = row["waits_a"] + row["waits_b"]
    if mode != "Savu":
        assert not row["safety_waits"]
        if mode == "Peak" and sum(CLAIMS.values()) > limit * MIB:
            assert row["overlap"] == row["waits_a"] == 0 and row["waits_b"] <= 1
        else:
            assert not waits
    assert row["safety_waits"] <= waits
    return row


def aggregate(rows):
    complete = [r for r in rows if r["a"] == r["b"] == "ok"]
    return {
        "pairs": len(rows),
        "both_ok": len(complete),
        "refused": {key: sum(r[owner] == "refused" for r in rows
                               for owner, value in zip("ab", r["order"]) if key == value)
                    for key in CLAIMS},
        "overlapped": sum(r["overlap"] > 0 for r in rows),
        "waited": sum(bool(r["waits_a"] or r["waits_b"]) for r in rows),
        "waited_for_completion_room": sum(r["safety_waits"] > 0 for r in rows),
        "median_total_wait_ms": median(r["wait_us_a"] + r["wait_us_b"] for r in rows) / 1000,
        "median_complete_ms": median(r["elapsed_us"] for r in complete) / 1000 if complete else None,
        "max_combined": max(r["combined"] for r in rows),
        "median_sampled_peak": median(r["sampled_peak"] for r in rows),
    }


def replay(raw):
    pods = {role: pod(raw, role) for role in ("df", "savu")}
    assert pods["df"]["binary"] == pods["savu"]["binary"]
    cycles = {}
    for limit in (14, 18, 22):
        cycles[limit] = {}
        for mode in MODES:
            high = pods["savu" if mode == "Savu" else "df"]["peak"]
            rows = [trial(raw, mode, limit, rep, high) for rep in range(1, 7)]
            cycles[limit][mode] = aggregate(rows)
    assert len(list(raw.rglob("*.csv"))) == len(list(raw.rglob("*.events"))) == 54
    return {"pods": pods, "cycles": cycles}


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Replay requires Python assertions")
    print(json.dumps(replay(Path(sys.argv[1])), indent=2))
