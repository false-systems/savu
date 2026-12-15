"""Experimental work estimate for the original one-column, push-built MemTable."""
import json
from pathlib import Path
import platform
import subprocess
import sys

from experiment import cli, emit, forecast


def estimate(binary, inputs):
    # The worker uses one full list clone during aggregation. This does
    # not bound temporary planning clones or other operators.
    if platform.machine() != "x86_64" or sys.platform != "linux":
        return {"unknown": "outside measured platform"}
    try:
        base = forecast(binary, inputs)
    except subprocess.CalledProcessError:
        return {"unknown": "unsupported or invalid input"}
    batches = (inputs["rows"] - 1) // inputs["batch_rows"] + 1
    capacity = max(4, 1 << (batches - 1).bit_length())
    metadata = 240*batches + 40*capacity
    grant = base.copy()
    for field in ("work", "total", "budget"):
        grant[field] += metadata
    return dict(model="int64-count-v2", classification="estimated", input=inputs,
                batches=batches, capacity=capacity, additional=metadata, grant=grant,
                v1=base)


def schedule(binary, workload, fixtures):
    # Only join realized keys after every forecast has been computed.
    predictions = [estimate(binary, i) for i in json.loads(Path(workload).read_text())]
    cases = []
    seen = set()
    for p, f in zip(predictions, json.loads(Path(fixtures).read_text()), strict=True):
        if "unknown" in p:
            raise ValueError(p["unknown"])
        i = p.pop("input")
        if f["id"] != i["id"] or i["id"] in seen or not 0 < f["groups"] <= min(
                i["rows"], i["domain"] or i["rows"]):
            raise ValueError("fixture mismatch")
        seen.add(i["id"])
        cases.append(dict(**p, job=dict(input=i, fixture=f, mode="push")))
    if not cases:
        raise ValueError("empty schedule")
    return cases


def misses(grant, metrics):
    pairs = [("work", "work_peak"), ("total", "allocator_peak"),
             ("engine_pool", "engine_peak"), ("result_capacity", "result_capacity"),
             ("response_bound", "response_bytes")]
    return [key for key, field in pairs if metrics[field] > grant[key]]


def check(case, out):
    if out["grant"] != case["grant"]:
        raise ValueError("different grant used")
    m = out["outcome"]["complete"]
    groups = case["job"]["fixture"]["groups"]
    if (m["verified_groups"] != groups or m["response_bytes"] != groups*16
            or m["result_capacity"] < groups*16 or m["final_reserved"] != 0
            or not 0 < m["engine_peak"] <= m["work_peak"] <= m["allocator_peak"]
            or m["elapsed_us"] <= 0 or m["kernel"]["samples"] < 2
            or m["kernel"]["sampled_max"] < m["kernel"]["baseline"]
            or max(m[k] for k in ("result_held", "response_held", "after_drop")) > m["allocator_peak"]):
        raise ValueError("invalid result or missing telemetry")
    return dict(id=case["job"]["input"]["id"], failures=misses(case["grant"], m),
                v1_misses=misses(case["v1"], m), work_peak=m["work_peak"],
                total_peak=m["allocator_peak"], additional=case["additional"],
                v1_work_headroom=case["v1"]["work"]-m["work_peak"],
                work_headroom=case["grant"]["work"]-m["work_peak"],
                total_headroom=case["grant"]["total"]-m["allocator_peak"],
                cgroup_peak=out["isolation"]["peak"])


if __name__ == "__main__":
    if sys.argv[1] == "forecast":
        emit(estimate(sys.argv[2], json.loads(sys.argv[3])))
    else:
        cli(schedule, check)
