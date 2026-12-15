"""Measure memory after every paid pair on the same host and workers."""
import json
from pathlib import Path
from statistics import median
import sys

from experiment import cli, emit, forecast
from parallel import SIZES, check as check_pair, fixture as pair_fixture

# The repeat keeps the batch sizes and uses 384 full batches instead of 448.
REPEAT_SIZES = {196608: 4096, 393216: 8192}
PAIRS = 128
MIB = 1 << 20
PATTERNS = ("small", "large", "alternating", "burst")


def indices(pattern):
    if pattern == "alternating":
        return [0, 1] * 64
    if pattern == "burst":
        return [0]*32 + [1]*64 + [0]*32
    return [0]*PAIRS


def fixture(pattern, repeat, setting, *, dimensions=SIZES):
    sizes = sorted(dimensions)
    if pattern in ("small", "large"):
        sizes = [sizes[int(pattern == "large")]]
    queries = [pair_fixture(g, repeat, True, setting, batch=dimensions[g]) for g in sizes]
    tag = f"{pattern}-{repeat}-{setting}"
    if dimensions == REPEAT_SIZES:
        tag = "b384-" + tag
    for i, query in enumerate(queries):
        query["job"]["input"]["id"] = f"{tag}-{i}"
    budget = max(q["job"]["budget"] for q in queries)
    setup = dict(sustained="steady" if len(queries) == 1 else pattern,
                 larger=queries[1]["job"]["input"] if len(queries) == 2 else None)
    job = dict(queries[0]["job"], handoff=setup, budget=budget)
    return dict(job=job, grant=dict(budget=budget), queries=queries,
                pattern=pattern, repeat=repeat, additional=setting)


def schedule(binary, *, study_repeat=False):
    dimensions = REPEAT_SIZES if study_repeat else SIZES
    orders = [PATTERNS, PATTERNS[::-1]]
    if study_repeat:
        orders.append(("alternating", "burst", "small", "large"))
    cases = []
    for repeat, order in enumerate(orders, 1):
        for position, pattern in enumerate(order):
            one_first = repeat == 2 or (repeat == 3 and position % 2 == 1)
            for setting in (("one", "default") if one_first else ("default", "one")):
                c = fixture(pattern, repeat, setting, dimensions=dimensions)
                for q in c["queries"]:
                    i = q["job"]["input"]
                    if forecast(binary, i) != dict(classification="estimated", plan=q["plan"]):
                        raise ValueError(f"forecast mismatch for {i['id']}")
                cases.append(c)
    return cases


def check(c, out, *, expected_indices=None, reverse_at=None):
    budget, queries = c["job"]["budget"], c["queries"]
    expected = indices(c["pattern"]) if expected_indices is None else expected_indices
    expected = [[i, i] if isinstance(i, int) else i for i in expected]
    rounds = out["rounds"]
    # Earlier receipts have a single index shared by both workers.
    observed = [r["indices"] if "indices" in r else [r["index"]]*2 for r in rounds]
    if (out["host_limit"] != budget or out["pattern"] != c["job"]["handoff"]["sustained"]
            or out["plans"] != [q["plan"] for q in queries]
            or observed != expected):
        raise ValueError("schedule, host or plan changed")

    failures = []
    samples = [r["released"] for r in rounds]
    peak, high = 0, 0
    for i, s in enumerate([out["baseline"], *samples, out["idle"], out["joined"]]):
        if not (0 < s["current"] and 0 < s["process_anon"] and s["cgroup_anon"] >= 0
                and peak <= s["kernel_peak"] <= out["isolation"]["peak"]
                and high <= s["total_peak"] and s["live"] <= s["total_peak"]):
            raise ValueError(f"invalid memory sample {i}")
        peak, high = s["kernel_peak"], s["total_peak"]
        if s["reserved"] != 0:
            failures.append(f"sample {i} host leak")
    if high > budget:
        failures.append("allocator peak")
    threads = [q["thread"] for q in rounds[0]["requests"]]
    results = []
    for i, r in enumerate(rounds):
        if [q["thread"] for q in r["requests"]] != threads:
            failures.append(f"pair {i+1} changed workers")
        # Legacy traces always dropped A first and omitted this field.
        if r.get("drop_b_first", False) is not (i == reverse_at):
            raise ValueError(f"pair {i+1} release order changed")
        a, b = observed[i]
        pair = dict(r, concurrent=True, host_limit=budget, plan=out["plans"][a],
                    optimized=out["optimized"], allocator=out["allocator"],
                    total_peak=r["released"]["total_peak"], isolation=out["isolation"],
                    final_reserved=r["released"]["reserved"])
        record = check_pair(queries[a], pair, shared_limit=budget, second=queries[b],
                            drop_b_first=i == reverse_at)
        failures.extend(f"pair {i+1} {msg}" for msg in record["failures"])
        results.append(record)
    if sum(r["elapsed_ns"] for r in rounds) > out["elapsed_ns"]:
        raise ValueError("pair times exceed series duration")

    def first_above(field):
        return next((i+1 for i, s in enumerate(samples) if s[field] > budget), None)

    def change(field):
        # Like-for-like windows. Both burst windows contain small queries only.
        return median(s[field] for s in samples[-16:])-median(s[field] for s in samples[16:32])

    drift = change("process_anon")
    late = samples[-1]["kernel_peak"]-samples[63]["kernel_peak"]
    return dict(id=c["job"]["input"]["id"], pattern=c["pattern"], repeat=c["repeat"],
                setting=c["additional"], arenas=results[0]["arenas"], failures=failures,
                budget=budget, first_peak=samples[0]["kernel_peak"],
                kernel_peak=samples[-1]["kernel_peak"], first_crossing=first_above("kernel_peak"),
                first_idle_crossing=first_above("current"), max_released=max(s["current"] for s in samples),
                first_released=samples[0]["current"], last_released=samples[-1]["current"],
                idle=out["idle"]["current"], joined=out["joined"]["current"],
                rust_peak=samples[-1]["total_peak"], last_live=samples[-1]["live"],
                live_change=change("live"), current_change=change("current"), anonymous_change=drift,
                late_peak_growth=late, flat_windows=abs(drift) < 4*MIB, flat_peak=late < 4*MIB,
                queries_per_s=2*PAIRS*1e9/out["elapsed_ns"],
                median_service_ms=median(v for r in results for v in r["service_ns"])/1e6,
                min_overlap=min(r["overlap_share"] for r in results),
                cpu_above_1_1=sum(r["cpu_per_wall"] > 1.1 for r in results))


def compare(rows, *, study_repeat=False):
    passes = (1, 2, 3) if study_repeat else (1, 2)
    if any(r["id"].startswith("b384-") != study_repeat for r in rows):
        raise ValueError("results belong to a different study")
    by_key = {(r["pattern"], r["repeat"], r["setting"]): r for r in rows}
    keys = {(p, n, a) for p in PATTERNS for n in passes for a in ("default", "one")}
    if set(by_key) != keys or len(rows) != len(keys) or any(r["failures"] for r in rows):
        raise ValueError("incomplete or failed schedule")
    result = []
    for pattern in PATTERNS:
        for repeat in passes:
            a, b = [by_key[pattern, repeat, k] for k in ("default", "one")]
            if a["budget"] != b["budget"]:
                raise ValueError("unmatched host budgets")
            result.append(dict(pattern=pattern, repeat=repeat, one_minus_default_peak=
                               b["kernel_peak"]-a["kernel_peak"],
                               throughput_ratio=b["queries_per_s"]/a["queries_per_s"]))
    return dict(comparisons=result, total_queries=2*PAIRS*len(rows),
                first_above=sum(r["first_peak"] > r["budget"] for r in rows),
                ever_above=sum(r["first_crossing"] is not None for r in rows),
                above_after_release=sum(r["first_idle_crossing"] is not None for r in rows),
                flat_anonymous=sum(r["flat_windows"] for r in rows),
                flat_late_peak=sum(r["flat_peak"] for r in rows))


if __name__ == "__main__":
    study_repeat = sys.argv[1:2] == ["--repeat"]
    if study_repeat:
        del sys.argv[1]
    if sys.argv[1:2] == ["compare"]:
        emit(compare(json.loads(Path(sys.argv[2]).read_text()), study_repeat=study_repeat))
    else:
        cli(lambda binary: schedule(binary, study_repeat=study_repeat), check)
