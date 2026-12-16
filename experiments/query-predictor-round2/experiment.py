"""Generate predictions, isolate each worker and replay the recorded checks."""
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys


def digest(data):
    return hashlib.sha256(data).hexdigest()


def emit(value):
    print(json.dumps(value, indent=2))


def forecast(binary, inputs):
    return json.loads(subprocess.check_output([binary, "forecast", json.dumps(inputs)]))


def job(name, rows, batch, groups, order, mode="push", domain=None):
    inputs = dict(id=name, rows=rows, batch_rows=batch, domain=domain,
                  shape="int64_count", budget_pct=100, strict=False)
    return dict(input=inputs, fixture=dict(id=name, groups=groups, order=order), mode=mode)


def schedule(binary):
    cases = []
    for count, mode in [(1024, "push"), (1023, "push"), (1025, "push"),
                        (2048, "push"), (2049, "push"), (1025, "exact"),
                        (1025, "hold"), (1025, "early"), (1025, "sorted")]:
        order = "sorted" if mode == "sorted" else "cyclic"
        work = job(f"{mode}-{count}", count * 1024, 1024, 40000, order,
                   "push" if mode == "sorted" else mode, 40000)
        cap = count if mode == "exact" else 1 << (count - 1).bit_length()
        copy = 56 * count
        extra = int(mode in ("early", "hold"))
        held = int(mode == "hold")
        built = 184 * count + 40 * cap
        cases.append(dict(job=work, grant=forecast(binary, work["input"]),
                          batch_capacity=cap, plan_capacity=count, built_metadata=built,
                          one_clone=built+copy, clone_delta=extra*copy,
                          poll_metadata=built+(1+held)*copy,
                          owners=dict(built=1, cloned=1+extra, registered=1+extra,
                                      planned=2+extra, opened=2+extra, before_poll=2+held,
                                      collected=1+held, released=1, context_dropped=0)))
    return cases


def limit(case):
    return (64 << 20) + ((case["grant"]["budget"] + 65535) // 65536) * 65536


def invoke(binary, case):
    cmd = ["systemd-run", "--user", "--quiet", "--wait", "--collect", "--pipe",
           "-p", "MemorySwapMax=0", "-p", "RuntimeMaxSec=300",
           "-p", f"MemoryMax={limit(case)}", binary]
    if "additional" in case:
        cmd.extend(["measure", json.dumps(case["job"]), str(case["additional"])])
    else:
        cmd.extend(["trace", json.dumps(case["job"])])
    result = subprocess.run(cmd, capture_output=True, text=True)
    return dict(id=case["job"]["input"]["id"], exit=result.returncode,
                stdout=result.stdout, stderr=result.stderr)


def decode(case, record):
    if record["id"] != case["job"]["input"]["id"] or record["exit"] != 0:
        raise ValueError("worker failed or out of order")
    out = json.loads(record["stdout"])
    k = out["isolation"]
    if k["max"] != limit(case) or k["swap_max"] != 0 or k["oom_kill"] != 0 or k["peak"] <= 0:
        raise ValueError("bad isolation evidence")
    return out


def evaluate(case, out):
    t = out["trace"]
    failures = []
    built = t["built_bytes"] - case["grant"]["input"]
    for field in ("clone_delta", "plan_capacity", "batch_capacity"):
        if t[field] != case[field]:
            failures.append(field)
    if built != case["built_metadata"] or t["drop_delta"] != -case["clone_delta"]:
        failures.append("construction or release")
    if t["copy_remaining"] != 0:
        failures.append("copy release")
    if built + t["copy_bytes"] != case["one_clone"]:
        failures.append("one_clone")
    if built + t["copy_bytes"] + (t["clone_delta"] if case["job"]["mode"] == "hold" else 0) != case["poll_metadata"]:
        failures.append("component arithmetic")
    stages = t["stages"]
    if [r["stage"] for r in stages] != list(case["owners"]):
        raise ValueError("missing or reordered stages")
    high = 0
    for s in stages:
        want = case["owners"][s["stage"]]
        if s["min_refs"] != want or s["max_refs"] != want:
            failures.append(s["stage"])
        if not high <= s["high_water"] <= t["work_peak"] or s["live"] > s["high_water"]:
            failures.append("inconsistent peak")
        high = s["high_water"]
    growth = t["growth"]
    g = growth["witness"]
    if not g or growth["requests"] <= 0 or not 0 < growth["reserved"] <= t["engine_peak"]:
        raise ValueError("missing growth")
    if t["response_bytes"] != 16*case["job"]["fixture"]["groups"] or t["final_reserved"] != 0:
        failures.append("delivery")
    if not 0 < g["high_water"] <= t["work_peak"] <= t["total_peak"]:
        failures.append("growth peak")
    return dict(id=case["job"]["input"]["id"], failures=failures, built_metadata=built,
                one_clone=built+t["copy_bytes"], callback_refs=[g["min_refs"], g["max_refs"]],
                callback_saw_work_peak=g["high_water"] == t["work_peak"],
                engine_peak=t["engine_peak"], work_peak=t["work_peak"],
                work_headroom=case["grant"]["work"]-t["work_peak"],
                total_headroom=case["grant"]["total"]-t["total_peak"])


def validate(case, record, checker):
    try:
        return checker(case, decode(case, record))
    except (ValueError, KeyError, TypeError) as err:
        return dict(id=case["job"]["input"]["id"], failures=[str(err)], invalid=True)


def legacy_worker(path):
    """The original list-only schedules pinned the worker in environment.txt."""
    directory = Path(path).parent
    if directory.name == "v2" and directory.parent.name == "query-predictor-round2":
        directory = directory.parent  # The holdout shared the ownership worker.
    environment = directory / "environment.txt"
    if not environment.is_file():
        raise ValueError("missing worker environment for legacy predictions")
    hashes = re.findall(r"^([0-9a-f]{64})  (?:savu-ownership|growth|overlap|enforce)$",
                        environment.read_text(), re.MULTILINE)
    if len(hashes) != 1:
        raise ValueError("expected one worker digest in environment.txt")
    return hashes[0]


def read_plan(path, binary=None):
    raw = Path(path).read_bytes()
    plan = json.loads(raw)
    if isinstance(plan, list):
        cases, worker = plan, legacy_worker(path)
    elif isinstance(plan, dict):
        cases, worker = plan.get("cases"), plan.get("binary_sha256")
    else:
        raise ValueError("invalid predictions")
    if (not isinstance(cases, list) or not cases or not isinstance(worker, str)
            or not re.fullmatch("[0-9a-f]{64}", worker)):
        raise ValueError("invalid predictions or worker digest")
    if binary is not None and digest(Path(binary).read_bytes()) != worker:
        raise ValueError("wrong worker for predictions")
    return cases, dict(predictions_sha256=digest(raw), binary_sha256=worker)


def read_attempts(path, observations):
    cases, expected = read_plan(path)
    header, *attempts = map(json.loads, Path(observations).read_text().splitlines())
    if header != expected or len(cases) != len(attempts):
        raise ValueError("wrong worker, predictions or incomplete schedule")
    return zip(cases, attempts, strict=True)


def cli(predict, checker):
    command, *args = sys.argv[1:]
    if command == "predict":
        emit(dict(binary_sha256=digest(Path(args[0]).read_bytes()), cases=predict(*args)))
        return
    if command == "run":
        binary, path, *fixtures = args
        cases, header = read_plan(path, binary)
        if cases != predict(binary, *fixtures):
            raise ValueError("predictions changed")
        print(json.dumps(header), flush=True)
        for index, case in enumerate(cases):
            print(case["job"]["input"]["id"], file=sys.stderr)
            record = invoke(binary, case)
            print(json.dumps(record), flush=True)
            verdict = validate(case, record, checker)
            if verdict.get("invalid") or (index == 0 and verdict["failures"]):
                raise SystemExit("invalid attempt or failed control")
        return
    if command == "check":
        path, observations = args
        results = [validate(c, r, checker) for c, r in read_attempts(path, observations)]
        emit(results)
        if any(r["failures"] for r in results):
            raise SystemExit(1)
        return
    raise ValueError("use predict, run or check")


if __name__ == "__main__":
    cli(schedule, evaluate)
