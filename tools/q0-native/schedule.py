"""Run only the five frozen attempts, stopping at the first failed attestation."""

import hashlib
import json
import pathlib
import platform
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
EVIDENCE = ROOT / "docs/evidence/q0-native"
TOOLS = ROOT / "tools/q0-native"
CONTROL_MAX = 4294967296
Q0_MAX = 536870912


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def require(command):
    subprocess.run(command, cwd=ROOT, check=True)


def launch(name, command, limit, case):
    attempt = EVIDENCE / "attempts" / name
    attempt.mkdir()
    with (attempt / "stdout.jsonl").open("xb") as stdout, (attempt / "stderr.log").open("xb") as stderr:
        status = subprocess.run(
            [
                "systemd-run", "--user", "--quiet", "--wait", "--pipe", "--collect",
                f"--unit=savu-q0-native-{name}", f"--property=MemoryMax={limit}",
                "--property=MemorySwapMax=0", "--property=RuntimeMaxSec=300", *command,
            ],
            stdout=stdout, stderr=stderr,
        ).returncode
    (attempt / "process-exit.txt").write_text(f"{status}\n")
    if status != 0:
        raise ValueError(f"{name} exited {status}; the recorded prefix is partial")
    with (attempt / "analysis.json").open("xb") as analysis, (attempt / "checker.stderr").open("xb") as stderr:
        verdict = subprocess.run(
            [
                sys.executable, TOOLS / "check.py", attempt / "stdout.jsonl",
                attempt / "stderr.log", EVIDENCE / "predictions.json", case,
            ],
            stdout=analysis, stderr=stderr,
        ).returncode
    (attempt / "checker-exit.txt").write_text(f"{verdict}\n")
    if verdict != 0:
        raise ValueError(f"{name} direct check failed")
    print(f"{name} completed", flush=True)


def main():
    q0, anchor, file, receipt = map(lambda value: pathlib.Path(value).resolve(), sys.argv[1:])
    require(["sha256sum", "--check", str(EVIDENCE / "freeze.sha256")])
    require(["sykli", "verify", str(receipt), "--contract", "sykli.json", "--commit", "HEAD"])
    predictions = json.loads((EVIDENCE / "predictions.json").read_text())
    if (platform.node(), platform.machine()) != (predictions["host"], predictions["architecture"]):
        raise ValueError("execution host differs from the native freeze")
    for name, binary in (("q0", q0), ("anchor", anchor)):
        if digest(binary) != predictions["native_binaries"][name]:
            raise ValueError(f"{name} executable differs from the freeze")
    (EVIDENCE / "attempts").mkdir()
    for groups in ("1000000", "2000000"):
        launch(f"control-{groups}", [anchor, "anchor", groups, "measure"], CONTROL_MAX, groups)
    for trial in range(1, 4):
        launch(
            f"q0-r{trial}",
            [sys.executable, TOOLS / "cold_exec.py", file, EVIDENCE / "file-identity.json", q0,
             str(predictions["q0"]["rows"])],
            Q0_MAX,
            "q0",
        )
    (EVIDENCE / "attempts" / "schedule-complete.txt").write_text("All five attempts completed once.\n")


if __name__ == "__main__":
    main()
