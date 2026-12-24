"""Validate the paired reservation matrix without predicting which query wins."""
import csv
from collections import Counter
import json
from pathlib import Path
import re
import sys

MIB = 1 << 20
CASES = [
    ("Solo", 9, "-", "N"), ("Solo", 9, "-", "D"),
    ("Serial", 18, "N", "N"), ("Serial", 18, "N", "D"),
    ("Held", 18, "N", "N"), ("Held", 18, "N", "D"),
    ("Held", 26, "N", "D"),
    ("Race", 18, "N", "D"), ("Race", 18, "D", "N"),
]


def require(condition, message):
    if not condition:
        raise ValueError(message)


def validate(rows):
    cases = [(r["mode"], int(r["mib"]), r["peer"], r["target"]) for r in rows]
    require(cases == CASES, "missing, reordered or extra cases")
    for r, (mode, mib, _, _) in zip(rows, cases):
        for who in ("peer", "target"):
            status = r[who + "_result"]
            refusals = int(r[who + "_refusals"])
            absent = mode == "Solo" and who == "peer"
            allowed = {"none"} if absent else {"ok", "refused"}
            require(status in allowed, "invalid query outcome")
            require(refusals >= 0 and (status == "refused") == (refusals > 0),
                    "refusal counter disagrees with outcome")
            peak = int(r[who + "_peak"])
            require(peak >= 0 and (not absent or peak == 0), "invalid owner peak")
            require(status != "ok" or peak > 0, "missing successful reservation")
        a, b = int(r["peer_peak"]), int(r["target_peak"])
        peak, overlap, held = int(r["peak"]), int(r["overlap_peak"]), int(r["held"])
        require(max(a, b) <= peak <= min(mib * MIB, a + b), "impossible pool peak")
        require(0 <= overlap <= peak and int(r["final"]) == 0, "overlap or leak")
        require(peak == max(a, b, overlap), "unexplained peak")
        if mode in {"Solo", "Serial"}:
            require(overlap == 0, "control unexpectedly overlapped")
        if mode == "Held":
            require(7 * MIB <= held <= a and b > 0 and overlap == held + b,
                    "peer did not cover target peak")
        else:
            require(held == 0, "unexpected pause")
    require(rows[4]["held"] == rows[5]["held"], "held pair has different budgets")


def check_unit(path):
    metrics = {}
    for line in path.read_text().splitlines():
        key, *values = line.split()
        require(key not in metrics, "duplicate cgroup counter")
        metrics[key] = list(map(int, values))
    quota, period = metrics["cpu.max"]
    require(quota == period and quota > 0, "unexpected CPU quota")
    require(metrics["memory.max"] == [768 * MIB] and metrics["memory.swap.max"] == [0],
            "wrong cgroup limits")
    peak, = metrics["memory.peak"]
    require(peak > 0, "missing cgroup peak")
    for key in ["max", "oom", "oom_kill"]:
        require(metrics[key] == [0], f"unexpected memory event {key}")
    return peak


def summarise(directory, version):
    by_case = {"/".join(map(str, case)): Counter() for case in CASES}
    peaks = []
    hashes = set()
    for i in range(1, 4):
        base = directory / f"{version}-{i}"
        digest = base.with_suffix(".sha256").read_text().strip()
        require(re.fullmatch("[0-9a-f]{64}", digest), "bad executable hash")
        transfer = base.with_suffix(".digest")
        if transfer.exists():
            require(transfer.read_text().split() == [digest, version], "pod digest mismatch")
        hashes.add(digest)
        peaks.append(check_unit(base.with_suffix(".cgroup")))
        with base.with_suffix(".csv").open(newline="") as src:
            rows = list(csv.DictReader(src))
        validate(rows)
        for key, row in zip(by_case, rows):
            outcome = row["peer_result"] + "/" + row["target_result"]
            by_case[key][outcome] += 1
            if row["mode"] == "Race" and int(row["overlap_peak"]) > 0:
                by_case[key]["observed_overlap"] += 1
    require(len(hashes) == 1, "binary changed between rounds")
    return {"cases": by_case, "cgroup_peak_bytes": peaks, "binary_sha256": hashes.pop()}


if __name__ == "__main__":
    root = Path(sys.argv[1])
    result = {v: summarise(root, v) for v in ("pinned", "upstream")}
    if len(sys.argv) == 3:
        host = json.loads(Path(sys.argv[2]).read_text())
        for version in result:
            require(result[version]["binary_sha256"] == host[version]["binary_sha256"],
                    "pod and host executables differ")
            for i in range(1, 4):
                require((root / f"{version}-{i}.digest").is_file(), "missing pod digest")
    print(json.dumps(result, indent=2))
