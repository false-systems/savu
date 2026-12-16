"""Follow-up with all four slots held, plus two-reader controls."""
import json
import os
from pathlib import Path
import signal
import sys

from drive import calibrate, interrupted, local, path_for, run
from evaluate import check_trace, counts, replay

ORDER = (("adaptive", "5", "10"), ("5", "10", "adaptive"), ("10", "adaptive", "5"))


def summarize(services):
    out = {}
    for arm in ORDER[0]:
        group = [s for s in services if s["arm"] == arm]
        windows = [w for s in group for w in s["windows"]]
        out[arm] = dict(cpu_s=sum(s["cpu_s"] for s in group), sampler_s=sum(s["sampler_s"] for s in group))
        for readers in (2, 4):
            held = [w for w in windows if w["readers"] == readers]
            out[arm][readers] = dict(visibility=counts(held),
                crossed=sum(w["high"] for w in held), fast=sum(w["fast"] for w in held),
                idle_again=sum(w["idle_again"] for w in held),
                all_slots_seen=sum(w["max_slots"] >= readers for w in held),
                min_peak_pool_mib=min(w["max_pool"] for w in held)/local.MIB,
                max_peak_pool_mib=max(w["max_pool"] for w in held)/local.MIB)
    return out


def evaluate(root, live):
    build = json.loads((root/"build.json").read_text())
    calibrate.check(json.loads((root/"calibration.json").read_text()))
    dst = root/"pressure"
    if live:
        dst.mkdir(exist_ok=True)
    services = []
    last = 0
    for block, order in enumerate(ORDER, 1):
        for arm in order:
            path = path_for(dst, block, arm)
            if live:
                if path.exists():
                    raise FileExistsError(path)
                r = run(build, block, arm, stress=True)
                with path.open("x") as f:
                    print(json.dumps(r, separators=(",",":")), file=f)
            else:
                r = json.loads(path.read_text())
            service = replay(r, block, arm, build, last, stress=True)
            samples = check_trace(r, 18)
            last = r["end_ns"]
            for n, (w, e) in enumerate(zip(service["windows"], r["events"], strict=True)):
                pause = [s for s in samples if e["pause_ns"] <= s["start_ns"] and s["end_ns"] <= e["resume_ns"]]
                end = r["events"][n+1]["start_ns"] if n+1 < len(r["events"]) else r["end_ns"]
                gap = [s for s in samples if e["end_ns"] <= s["start_ns"] and s["end_ns"] <= end]
                w.update(readers=e["readers"], pause_ms=e["pause_ms"],
                         high=any(s["pool"]*2 >= s["limit"] for s in pause),
                         fast=any(s["wait"] == 5 for s in pause),
                         idle_again=any(s["next"] == 50 and not s["slots"] for s in gap))
            services.append(service)
            if live:
                print("  pool MiB", [round(w["max_pool"]/local.MIB) for w in service["windows"]], flush=True)
    return dict(summary=summarize(services), runs=services)


if __name__ == "__main__":
    os.umask(0o077)
    signal.signal(signal.SIGTERM, interrupted)
    action, directory = sys.argv[1:]
    if action not in ("run", "report"):
        raise SystemExit("use run or report and the study directory")
    result = evaluate(Path(directory), action == "run")
    if action == "report":
        print(json.dumps(result, indent=2))
