"""Verify the frozen IOx study without compiling a database or rerunning SQL."""
import csv
import hashlib
import json
from pathlib import Path
import subprocess
import sys

ARCHIVE = Path(__file__).resolve().parents[2] / "docs/evidence/iox-pool"
MANIFEST = "2425076f4d2f45fabed567e36e133980dd7796a0f115edf453da7596f04fb82b"


def require(condition, message):
    if not condition:
        raise ValueError(message)


def verify_files(root):
    manifest = (root / "manifest.sha256").read_bytes()
    require(hashlib.sha256(manifest).hexdigest() == MANIFEST, "changed study manifest")
    for line in manifest.decode().splitlines():
        digest, name = line.split("  ", 1)
        actual = hashlib.sha256((root / name).read_bytes()).hexdigest()
        require(actual == digest, f"changed study file: {name}")


def replay_pairs(root, fork):
    source, summary = ("fork.csv", "fork-summary.json") if fork else ("results.csv", "summary.json")
    args = [sys.executable, "-I", "-B", "check.py", source]
    if fork:
        args.append("--fork")
    output = subprocess.check_output(args, cwd=root)
    require(output == (root / summary).read_bytes(), f"summary mismatch: {source}")
    return json.loads(output)


def check_controls(root):
    # The second calibration followed the schedule change. Both ran only solo queries.
    calibration = (root / "calibration.csv").read_bytes()
    require(calibration == (root / "first-calibration.csv").read_bytes(), "calibrations differ")
    with (root / "calibration.csv").open(newline="") as src:
        rows = list(csv.DictReader(src))
    require(len(rows) == 2, "expected two solo queries per calibration")
    for row, key, peak in zip(rows, "ND", (7_897_152, 11_567_168)):
        require((row["mode"], row["mib"], row["target"], row["target_result"]) ==
                ("Solo", "64", key, "ok"), f"unexpected calibration: {key}")
        require(int(row["peak"]) == int(row["target_peak"]) == peak and row["final"] == "0",
                f"calibration accounting differs: {key}")

    # This control replays the release request sizes on the fork, without SQL.
    with (root / "reserve.csv").open(newline="") as src:
        requests = list(csv.DictReader(src))
    slots = [7_307_263, 7_307_264, 7_307_265, 7 * 2**20]
    require([int(r["slot"]) for r in requests] == slots, "unexpected reservation sweep")
    for row, slot in zip(requests, slots):
        available = 18 * 2**20 - slot
        fits = 11_567_104 <= available
        # A refused increment keeps the previous reservation intact.
        live = 11_567_104 if fits else 7_897_088
        require(int(row["request"]) == 11_567_104 and int(row["available"]) == available
                and row["granted"] == str(fits).lower() and int(row["central"]) == live - slot,
                f"reservation control differs at {slot} bytes")


def main():
    verify_files(ARCHIVE)
    check_controls(ARCHIVE)
    for fork, label in [(False, "DataFusion 55.2.0"), (True, "IOx fork 52.5.0")]:
        result = replay_pairs(ARCHIVE, fork)
        print(f"{label}  {result['pairs']} pairs verified")


if __name__ == "__main__":
    main()
