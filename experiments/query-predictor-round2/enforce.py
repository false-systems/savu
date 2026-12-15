"""Prospective admission checks. Only the budget and input reach the Rust policy."""
from duplicate import corrected
from experiment import cli, forecast
from growth import pool, power
from overlap import blind


def reference(inputs):
    """Reuse the previous Python models, independently of the Rust worker."""
    rows, batch = inputs["rows"], inputs["batch_rows"]
    cap = min(rows, inputs["domain"] or rows)
    batches = (rows - 1) // batch + 1
    metadata = 240*batches + 40*power(max(4, batches))
    # revise() replaces both container terms. Start with only common costs.
    fixed = dict(group_cap=cap, metadata=metadata, response_bound=16*cap,
                 stable=0, overlap=0, work=8*rows + metadata + 8*batch + (2 << 20))
    plan, _ = corrected(inputs, fixed)
    del plan["budget"]
    return plan, blind(inputs, fixed)["total"]


def case(name, groups, batch, mode, order="eight", domain="tight"):
    inputs = dict(id=name, rows=8*groups, batch_rows=batch,
                  domain=groups if domain == "tight" else domain,
                  shape="int64_count", budget_pct=100, strict=False)
    plan, old = reference(inputs)
    budget = plan["total"]
    if mode == "strict":
        inputs["strict"] = True
        plan = None
    elif mode == "unsupported":
        inputs["shape"] = "utf8_count"
        plan = None
    elif mode == "old":
        budget = old
    elif mode == "short":
        budget -= 1
    elif mode == "plus":
        budget += 1
    elif mode != "exact":
        raise ValueError("unknown budget")
    expected = mode if plan is None else ("refused" if budget < plan["total"] else "complete")
    # Eight rows per group. The first batch introduces a power of two
    # groups. The final lookup either introduces a new key or sees a repeat.
    capacities = None
    if expected == "complete":
        buf = 8*power(groups)
        peak = pool(groups + int(order != "last_new"), batch, 2*buf)
        capacities = dict(key_bytes=buf, count_bytes=buf, engine_peak=peak)
    return dict(job=dict(input=inputs, budget=budget, order=order), grant=dict(budget=budget),
                expected=expected, plan=plan, capacities=capacities)


def schedule(binary):
    cases = [
        case("one-short", 229376, 4096, "short"),
        case("old-budget", 229376, 4096, "old"),
        case("strict", 229376, 4096, "strict"),
        case("unsupported", 229376, 4096, "unsupported"),
        case("edge-exact", 229376, 4096, "exact"),
        case("last-new", 229376, 4096, "exact", "last_new"),
        case("last-duplicate", 229376, 4096, "exact", "last_duplicate"),
        case("small-old", 114688, 2048, "old"),
        case("small-exact", 114688, 2048, "exact"),
        case("small-plus", 114688, 2048, "plus"),
        case("next-short", 458752, 8192, "short"),
        case("next-exact", 458752, 8192, "exact"),
        case("engine-exact", 131073, 4096, "exact"),
        case("loose-domain", 106123, 2048, "exact", domain=120000),
        case("unknown-domain", 65536, 4096, "exact", domain=None),
    ]
    for c in cases:
        got = forecast(binary, c["job"]["input"])
        want = (dict(refused=c["expected"]) if c["plan"] is None
                else dict(classification="estimated", plan=c["plan"]))
        if got != want:
            raise ValueError(f"forecast mismatch for {c['job']['input']['id']}")
    return cases


def check(c, out):
    j, p = c["job"], c["plan"]
    rows = j["input"]["rows"]
    if out["host_limit"] != j["budget"] or out.get("plan") != p:
        raise ValueError("host limit or plan changed")
    failures = []
    actual = out["outcome"]
    if actual != c["expected"]:
        failures.append("admission")
    row = dict(id=j["input"]["id"], outcome=actual, failures=failures,
               available=j["budget"], required=p["total"] if p else None)
    if out["final_reserved"] != 0:
        failures.append("host leak")
    if actual in ("strict", "unsupported", "refused"):
        if out["steps"] != dict(factory=0, rows=0, executions=0, encodes=0):
            failures.append("work after refusal")
        return row
    if actual != "complete" or p is None:
        raise ValueError("invalid outcome")
    if out["steps"] != dict(factory=1, rows=rows, executions=1, encodes=1):
        failures.append("execution count")
    for field in ("at_factory", "at_output", "at_encode"):
        if out[field] != p["total"]:
            failures.append(field)
    if out["work_grant"] != p["work"] or out["response_grant"] != p["response_bound"]:
        failures.append("split")
    if out["held"] != p["response_bound"] or out["response_bytes"] != 16*(rows//8):
        failures.append("response")
    if out["engine_limit"] != p["engine_pool"] or not 0 < out["engine_peak"] <= p["engine_pool"]:
        failures.append("engine cap")
    if out["key_bytes"]+out["count_bytes"] > p["result_capacity"]:
        failures.append("result capacity")
    for field, value in (c["capacities"] or {}).items():
        if out[field] != value:
            failures.append(field)
    if not 0 < out["work_peak"] <= out["total_peak"]:
        raise ValueError("invalid allocator evidence")
    for field in ("work", "total"):
        delta = p[field]-out[field+"_peak"]
        row[field+"_headroom"] = delta
        if delta < 0:
            failures.append(field)
    row.update(engine_peak=out["engine_peak"], engine_limit=out["engine_limit"],
               response_bytes=out["response_bytes"], held=out["held"])
    return row


if __name__ == "__main__":
    cli(schedule, check)
