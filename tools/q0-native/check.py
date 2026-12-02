"""Direct checks and observational summaries for the frozen case S schedule."""

import json
import pathlib
import sys


def records(path):
    with path.open() as stream:
        return [json.loads(line) for line in stream if line.startswith("{")]


def only(log, kind):
    found = [record for record in log if record.get("kind") == kind]
    if len(found) != 1:
        raise ValueError(f"{kind}: expected one record, found {len(found)}")
    return found[0]


def check_control(log, diagnostics, prediction):
    result = only(log, "boundary_result")
    held = only(log, "result_held")
    configuration = only(diagnostics, "boundary_configuration")
    expected = {
        "shape": "anchor",
        "groups": prediction["groups"],
        "rows": 16_000_000,
        "batch": 8192,
        "target_partitions": 1,
        "temporary_files": False,
        "measured": True,
    }
    if any(configuration[key] != value for key, value in expected.items()):
        raise ValueError(f"anchor fixture changed: {configuration}")
    if result["shape"] != "anchor" or result["outcome"] != "correct" or result["groups"] != prediction["groups"]:
        raise ValueError("anchor count/key validation did not complete as expected")
    events = [
        item for item in log
        if item.get("kind") == "pool_effect_reading"
        and item.get("consumer") == "SingleHashAggregateStream[0]"
    ]
    baseline = only_value(events, "Register")["pool_before"]
    if events[-1]["operation"] != "Unregister" or any(item["operation"] == "Refused" for item in events):
        raise ValueError("expected registration lifetime without refusal")
    only_value(events, "Unregister")
    growth = [item for item in events if item["operation"] == "TryGrow"]
    bridge = [
        item for item in growth
        if item["pool_before"] - baseline == prediction["before_growth"]
        and item["bytes"] == prediction["growth_request"]
        and item["pool_after"] - item["pool_before"] == item["bytes"]
    ]
    result = {
        "groups": prediction["groups"],
        "growth_point_matches": len(bridge) == 1,
        "peak_query": max(item["pool_after"] - baseline for item in events),
        "held_bytes": held["output_buffer_bytes"],
        "whole_process_verdict": "undecided",
    }
    if (
        baseline != prediction["input_baseline"]
        or held["pool_reserved"] != baseline
        or not result["growth_point_matches"]
        or result["peak_query"] != prediction["peak_query"]
        or result["held_bytes"] != prediction["held_bytes"]
    ):
        raise ValueError(f"anchor direct check failed: {result}")
    metrics = only(log, "operator_metrics")["operators"]
    if any(metric["value"] != 0 for item in metrics for metric in item["metrics"] if metric["name"].startswith("spill")):
        raise ValueError("anchor unexpectedly spilled")
    readings = [item for item in log if item.get("kind") == "memory_sample"]
    bases = [item for item in readings if item.get("phase") == "baseline"]
    samples = [item for item in readings if item.get("phase") == "sample"]
    if len(bases) == 1 and samples:
        native_baseline = bases[0]
        if all(isinstance(item.get("allocator_bytes"), int) for item in [native_baseline, *samples]):
            witness = max(samples, key=lambda item: item["allocator_bytes"])
            x = witness["allocator_bytes"] - native_baseline["allocator_bytes"]
            interval = witness["allocator_error_bound"] + native_baseline["allocator_error_bound"]
            result["largest_observed_allocator_delta"] = x
            result["counter_interval_for_that_delta"] = [x - interval, x + interval]
    return result


def only_value(events, operation):
    matches = [item for item in events if item["operation"] == operation]
    if len(matches) != 1:
        raise ValueError(f"expected exactly one anchor {operation}")
    return matches[0]


def check_query(log, prediction):
    cache = only(log, "file_cache")
    result = only(log, "result")
    effects = only(log, "pool_effects")
    io = only(log, "object_store_reads")
    plan = only(log, "plan")["physical_plan"]
    expected_effects = {
        "active": False,
        "registrations": 1,
        "unregistrations": 1,
        "zero_growth": prediction["batches"],
        "positive_growth": 0,
        "infallible_grows": 0,
        "refused": 0,
        "shrinks": 0,
        "invalid": False,
        "reserved": 0,
    }
    if (
        cache["resident_pages"] != 0
        or io["invalid"]
        or io["unobserved_gets"] != 0
        or io["ranges"] != prediction["ranges"]
        or result["rows"] != 1
        or result["value"] != prediction["rows"]
        or result["value_bytes"] != 8
        or result["capacity"] != 8
        or any(effects[key] != value for key, value in expected_effects.items())
        or "PlaceholderRowExec" in plan
    ):
        raise ValueError(f"case S direct check failed: {result}, {effects}, {io}, cache {cache}")
    observations = [item for item in log if item.get("kind") == "memory_observation"]
    baseline = [item for item in observations if item["phase"] == "before_registration"]
    if len(baseline) != 1:
        raise ValueError("expected one before-registration baseline")
    baseline = baseline[0]
    observations = observations[observations.index(baseline):]
    nominal = max(observations, key=lambda item: item["allocator_bytes"])
    change = nominal["allocator_bytes"] - baseline["allocator_bytes"]
    uncertainty = nominal["allocator_error_bound"] + baseline["allocator_error_bound"]
    return {
        "result": result,
        "cache": cache,
        "effects": effects,
        "reads": io["ranges"],
        "observations": len(observations),
        "largest_observed_allocator_delta": change,
        "counter_interval_for_that_delta": [change - uncertainty, change + uncertainty],
        "largest_observed_cgroup_current": max(item["memory_current"] for item in observations),
        "whole_process_verdict": "undecided",
        "memory_events": only(log, "memory_events")["events"],
    }


if __name__ == "__main__":
    output, diagnostics, predictions, case = sys.argv[1:]
    spec = json.loads(pathlib.Path(predictions).read_text())
    log = records(pathlib.Path(output))
    if case == "q0":
        result = check_query(log, spec["q0"])
    else:
        result = check_control(log, records(pathlib.Path(diagnostics)), spec["controls"][case])
    print(json.dumps(result, indent=2))
