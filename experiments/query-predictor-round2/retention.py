"""Matched thread schedules and post-release memory measurements."""
import json
from pathlib import Path
import sys

from enforce import case
from experiment import cli, emit, forecast


MIB = 1 << 20
PHASES = ("baseline", "a", "ab", "b", "bc", "b_again", "empty",
          "joined", "idle", "pre_trim", "post_trim", "settled")
# Assign each new thread the next index, starting at zero for the controller.
THREADS = dict(main=[0, 0, 0], reuse=[1, 1, 1], fresh=[1, 2, 3], mixed=[0, 1, 2])


def fixture(groups, repeat, mode):
    c = case(f"g{groups}-r{repeat}-{mode}", groups, {229376: 4096, 458752: 8192}[groups], "exact")
    reply = c["plan"]["response_bound"]
    budget = c["plan"]["total"] + reply
    c["job"].update(handoff=dict(retention=mode), budget=budget)
    c["grant"]["budget"] = budget
    c["threads"] = THREADS[mode]
    c["balances"] = dict(zip(PHASES, (reply*n for n in (0,1,2,1,2,1,0,0,0,0,0,0)), strict=True))
    c["repeat"] = repeat
    return c


def schedule(binary):
    cases = []
    order = ("reuse", "fresh", "main", "mixed")
    for repeat in (1, 2):
        for groups in (229376, 458752):
            for mode in order if repeat == 1 else reversed(order):
                c = fixture(groups, repeat, mode)
                i = c["job"]["input"]
                if forecast(binary, i) != dict(classification="estimated", plan=c["plan"]):
                    raise ValueError(f"forecast mismatch for {i['id']}")
                cases.append(c)
    return cases


def check(c, out):
    j, p = c["job"], c["plan"]
    mode = j["handoff"]["retention"]
    if out["mode"] != mode or out["host_limit"] != j["budget"] or out["plan"] != p:
        raise ValueError("schedule or plan changed")
    failures = []
    threads = {out["controller"]: 0}
    actual = []
    if len(out["runs"]) != 3:
        raise ValueError("expected three queries")
    rows = j["input"]["rows"]
    for i, record in enumerate(out["runs"]):
        tid = record["thread"]
        actual.append(threads.setdefault(tid, len(threads)))
        charge = j["budget"] if i else p["total"]
        expected = dict(c["capacities"], outcome="complete", engine_limit=p["engine_pool"],
                        at_factory=charge, at_output=charge, at_encode=charge,
                        steps=dict(factory=1, rows=rows, executions=1, encodes=1),
                        work_grant=p["work"], response_grant=p["response_bound"],
                        response_bytes=16*(rows//8))
        for key, value in expected.items():
            if record[key] != value:
                failures.append(f"query {i+1} {key}")
        if not 0 < record["work_peak"] <= out["total_peak"]:
            raise ValueError("invalid work peak")
    if actual != c["threads"]:
        failures.append("thread placement")
    if out["final_reserved"] != 0:
        failures.append("host leak")
    if out["total_peak"] > j["budget"]:
        failures.append("allocator peak")
    if tuple(s["phase"] for s in out["samples"]) != PHASES or out["trimmed"] not in (0, 1):
        raise ValueError("invalid sample sequence")
    prior_us, prior_peak = -1, 0
    s = {}
    for sample in out["samples"]:
        phase = sample["phase"]
        s[phase] = sample
        if sample["reserved"] != c["balances"][phase]:
            failures.append(phase + " reservation")
        if (sample["us"] <= prior_us or
                (phase in ("idle", "pre_trim", "settled") and sample["us"]-prior_us < 250000)):
            raise ValueError("invalid sample timing")
        if (not prior_peak <= sample["peak"] <= out["total_peak"]
                or sample["live"] > sample["peak"] or sample["current"] <= 0
                or not 0 <= sample["heap_anon"] <= sample["process_anon"]
                or sample["process_anon"] <= 0
                or min(sample[k] for k in ("anon", "file", "kernel")) < 0):
            raise ValueError("invalid memory sample")
        prior_us, prior_peak = sample["us"], sample["peak"]
    pre, post = s["pre_trim"], s["settled"]
    idle = pre["process_anon"] - s["joined"]["process_anon"]
    freed = pre["process_anon"] - post["process_anon"]
    return dict(id=j["input"]["id"], groups=j["input"]["domain"], repeat=c["repeat"],
                mode=mode, failures=failures, budget=j["budget"], rust_peak=out["total_peak"],
                kernel_peak=out["isolation"]["peak"], live_before_trim=pre["live"],
                before=pre["current"], after=post["current"], anon_before=pre["process_anon"],
                anon_after=post["process_anon"], idle_change=idle, trim_drop=freed,
                heap_drop=pre["heap_anon"]-post["heap_anon"], trimmed=out["trimmed"],
                idle_stable=abs(idle) < MIB, trim_material=freed >= 4*MIB)


def compare(rows):
    by_key = {(r["groups"], r["repeat"], r["mode"]): r for r in rows}
    if len(rows) != 16 or len(by_key) != len(rows) or any(r["failures"] for r in rows):
        raise ValueError("need a complete validated schedule")
    comparisons = []
    for groups in (229376, 458752):
        for repeat in (1, 2):
            main, reuse, fresh, mixed = [by_key[groups, repeat, m] for m in THREADS]
            churn = fresh["kernel_peak"] - reuse["kernel_peak"]
            switch = mixed["kernel_peak"] - fresh["kernel_peak"]
            comparisons.append(dict(groups=groups, repeat=repeat,
                                    fresh_minus_reuse=churn, mixed_minus_fresh=switch,
                                    mixed_minus_main=mixed["kernel_peak"]-main["kernel_peak"],
                                    churn_material=churn >= 4*MIB, switch_material=switch >= 4*MIB))
    return dict(pairs=comparisons, stable_idle=sum(r["idle_stable"] for r in rows),
                material_trim=sum(r["trim_material"] for r in rows))


if __name__ == "__main__":
    if sys.argv[1:2] == ["compare"]:
        emit(compare(json.loads(Path(sys.argv[2]).read_text())))
    else:
        cli(schedule, check)
