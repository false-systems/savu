"""Two paid queries on fresh threads, with blocked serial and allocator controls."""
import json
from pathlib import Path
from statistics import median
import sys

from arenas import heaps
from enforce import case
from experiment import cli, emit, forecast


SIZES = {229376: 4096, 458752: 8192}
REPEATS = range(1, 13)
ARMS = [(True, "default"), (True, "one"), (False, "one"), (False, "default")]


def fixture(groups, repeat, concurrent, setting, *, batch=None):
    mode = "par" if concurrent else "seq"
    name = f"g{groups}-r{repeat:02}-{mode}-{setting[:3]}"
    c = case(name, groups, SIZES[groups] if batch is None else batch, "exact")
    budget = 2*c["plan"]["total"]
    c["job"].update(handoff=dict(concurrent=concurrent), budget=budget)
    c.update(grant=dict(budget=budget), repeat=repeat, additional=setting)
    return c


def schedule(binary):
    cases = []
    for repeat in REPEATS:
        for groups in SIZES if repeat % 2 else reversed(SIZES):
            # Each arm occupies each position once per four blocks.
            for index in (0, 1, 3, 2):
                c = fixture(groups, repeat, *ARMS[(index+repeat-1) % 4])
                i = c["job"]["input"]
                if forecast(binary, i) != dict(classification="estimated", plan=c["plan"]):
                    raise ValueError(f"forecast mismatch for {i['id']}")
                cases.append(c)
    return cases


def check(c, out, *, shared_limit=None, second=None, drop_b_first=False):
    j, p = c["job"], c["plan"]
    concurrent = j["handoff"]["concurrent"]
    setting = c["additional"]
    count = heaps(out["allocator"]["xml"])
    if out["allocator"]["setting"] != setting or (setting == "one" and count != 1):
        raise ValueError("allocator intervention not verified")
    # A sustained series can keep the large host while admitting a smaller pair.
    limit = j["budget"] if shared_limit is None else shared_limit
    if (out["concurrent"] != concurrent or out["plan"] != p or not out["optimized"]
            or out["host_limit"] != limit or limit < j["budget"] or j["budget"] != 2*p["total"]):
        raise ValueError("worker, schedule or grant changed")
    runs, elapsed = out["requests"], out["elapsed_ns"]
    if len(runs) != 2 or runs[0]["thread"] == runs[1]["thread"]:
        raise ValueError("expected two distinct workers")
    cases = (c, second if second is not None else c)
    if second is not None and (not concurrent or not second["job"]["handoff"]["concurrent"]
                               or second["additional"] != setting
                               or second["job"]["budget"] != 2*second["plan"]["total"]):
        raise ValueError("invalid second plan")
    full = sum(q["plan"]["total"] for q in cases)
    if full > limit:
        raise ValueError("pair exceeds host budget")
    replies = [q["plan"]["response_bound"] for q in cases]
    failures = []
    remaining = replies[0] if drop_b_first else replies[1]
    if (out["both"], out["remaining"], out["final_reserved"]) != (sum(replies), remaining, 0):
        failures.append("release sequence")
    if out["total_peak"] > limit:
        failures.append("shared allocator peak")
    starts, ends, cpu, service = [], [], [], []
    for index, r in enumerate(runs):
        query = cases[index]
        plan, inputs = query["plan"], query["job"]["input"]
        charge = full if concurrent else plan["total"] + index*replies[0]
        expected = dict(query["capacities"], outcome="complete", engine_limit=plan["engine_pool"],
                        at_factory=charge, work_grant=plan["work"], response_grant=replies[index],
                        response_bytes=16*inputs["domain"])
        for k, v in expected.items():
            if r[k] != v:
                failures.append(f"worker {index} {k}")
        # A peer can drop its work while we encode, retaining its prepaid reply.
        allowed = (full, plan["total"]+replies[1-index]) if concurrent else (charge,)
        if (r["at_output"] not in allowed or r["at_encode"] not in allowed
                or r["at_encode"] > r["at_output"]):
            failures.append(f"worker {index} balance")
        if not 0 < r["work_peak"] <= out["total_peak"]:
            raise ValueError("invalid cumulative work peak")
        steps = r["steps"]
        if (steps["factory"], steps["rows"], steps["executions"], steps["encodes"]) != (
                1, inputs["rows"], 1, 1):
            failures.append(f"worker {index} execution")
        timing = steps["timing"]
        start, end = timing["collect_start_ns"], timing["collect_end_ns"]
        if not (0 <= r["start_ns"] <= start < end <= r["ready_ns"] <= elapsed
                and 0 < timing["cpu_ns"] <= end-start+5_000_000):
            raise ValueError("invalid collect or thread CPU interval")
        starts.append(start)
        ends.append(end)
        cpu.append(timing["cpu_ns"])
        service.append(r["ready_ns"]-r["start_ns"])
    overlap = max(0, min(ends)-max(starts))
    span = max(ends)-min(starts)
    if concurrent:
        if max(r["at_encode"] for r in runs) != full:
            failures.append("early work release")
        if overlap == 0:
            failures.append("no SQL overlap")
    elif runs[0]["ready_ns"] > runs[1]["start_ns"]:
        failures.append("serial overlap")
    return dict(id=j["input"]["id"], groups=j["input"]["domain"], repeat=c["repeat"],
                concurrent=concurrent, setting=setting, arenas=count, failures=failures,
                budget=limit, rust_peak=out["total_peak"], kernel_peak=out["isolation"]["peak"],
                service_ns=service, elapsed_ns=elapsed, queries_per_s=2e9/elapsed,
                overlap_ns=overlap, overlap_share=overlap/min(b-a for a, b in zip(starts, ends)),
                cpu_per_wall=sum(cpu)/span)


def compare(rows):
    by_key = {(r["groups"], r["repeat"], r["concurrent"], r["setting"]): r for r in rows}
    keys = {(g, n, *arm) for g in SIZES for n in REPEATS for arm in ARMS}
    if set(by_key) != keys or len(rows) != len(keys) or any(r["failures"] for r in rows):
        raise ValueError("need a complete validated schedule")
    summaries, contrasts = [], []
    for g in SIZES:
        for concurrent, setting in ARMS:
            records = [by_key[g, n, concurrent, setting] for n in REPEATS]
            summaries.append(dict(
                groups=g, concurrent=concurrent, setting=setting,
                processes=len(records), arenas=sorted({r["arenas"] for r in records}),
                budget=records[0]["budget"],
                median_qps=median(r["queries_per_s"] for r in records),
                median_service_ms=median(v for r in records for v in r["service_ns"])/1e6,
                median_pair_ms=median(r["elapsed_ns"] for r in records)/1e6,
                median_rust_peak=median(r["rust_peak"] for r in records),
                median_kernel_peak=median(r["kernel_peak"] for r in records),
                max_kernel_peak=max(r["kernel_peak"] for r in records),
                above_budget=sum(r["kernel_peak"] > r["budget"] for r in records),
                min_overlap=min(r["overlap_share"] for r in records),
                min_cpu_per_wall=min(r["cpu_per_wall"] for r in records)))
        for name, a, b in [
                ("parallel_vs_serial_default", ARMS[0], ARMS[3]),
                ("parallel_vs_serial_one", ARMS[1], ARMS[2]),
                ("one_vs_default_parallel", ARMS[1], ARMS[0]),
                ("one_vs_default_serial", ARMS[2], ARMS[3])]:
            pairs = [(by_key[(g, n, *a)], by_key[(g, n, *b)]) for n in REPEATS]
            if any(x["budget"] != y["budget"] for x, y in pairs):
                raise ValueError("mismatched budgets")
            ratios = [x["queries_per_s"]/y["queries_per_s"] for x, y in pairs]
            contrasts.append(dict(
                groups=g, comparison=name, median_throughput_ratio=median(ratios),
                faster=sum(q > 1 for q in ratios),
                median_service_ratio=median(sum(x["service_ns"])/sum(y["service_ns"])
                                            for x, y in pairs),
                median_kernel_delta=median(x["kernel_peak"]-y["kernel_peak"] for x, y in pairs)))
    return dict(summaries=summaries, contrasts=contrasts)


if __name__ == "__main__":
    if sys.argv[1:2] == ["compare"]:
        emit(compare(json.loads(Path(sys.argv[2]).read_text())))
    else:
        cli(schedule, check)
