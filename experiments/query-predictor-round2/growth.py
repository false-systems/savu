"""Capacity forecasts for the pinned, single-partition Int64 COUNT path."""
import hashlib
import json
import sys

from experiment import cli, emit
from v2 import estimate


def power(n):
    return 1 << (n - 1).bit_length()


def pool(groups, batch, buffers):
    # 128 initial key slots. The map initially requests space for 128 entries.
    buckets = power((8 * max(128, groups) + 6) // 7)
    return 14 * buckets + 8 * power(max(4, batch)) + buffers


def limits(rows, batch, domain):
    """No fixture or realized group count. All sizes in bytes."""
    cap = min(rows, domain) if domain is not None else rows
    if not (1 <= cap <= rows <= 16_000_000 and 1024 <= batch <= 65536
            and batch == power(batch)):
        raise ValueError("outside supported dimensions")
    key = 8 * power(max(128, cap))
    count = 8 * max(4, 2 * (cap - 1))
    return dict(key_bytes=key, count_bytes=count, result_bytes=key + count,
                pool_bytes=pool(cap, min(batch, rows), key + count))


def history(rows, batch, groups, first, burst):
    """Cumulative distinct counts from the imposed permutation, without keys."""
    for start in range(0, rows, batch):
        last = min(rows, start + batch) - 1
        promoted = first + (batch if start and burst else 0)
        yield max(promoted, last * groups // rows + 1)


def fingerprint(arrivals):
    return hashlib.sha256(json.dumps(arrivals, separators=(",", ":")).encode()).hexdigest()


def exact(arrivals, batch):
    count = 0
    events = []
    for seen in arrivals:
        if seen > count:
            count = max(4, seen, 2 * count)
        key = power(max(128, seen))
        size = pool(seen, batch, 8 * (key + count))
        if not events or size != events[-1]:
            events.append(size)
    return dict(first_two=arrivals[:2], arrivals_sha256=fingerprint(arrivals),
                key_bytes=8 * key, count_bytes=8 * count, reservations=events)


def schedule(binary):
    cases = []
    main = (6_000_123, 8192, 777_777, 800_000)
    for name, dims, first, burst in [
        ("full", main, 8192, False),
        ("sorted", main, 0, False),
        ("promote-1062", main, 1062, False),
        ("promote-1063", main, 1063, False),
        ("promote-1519", main, 1519, False),
        ("promote-1520", main, 1520, False),
        ("burst-1062", main, 1062, True),
        ("burst-1519", main, 1519, True),
        ("holdout-narrow", (1_500_001, 1024, 165_001, 165_001), 333, False),
        ("holdout-burst", (2_222_223, 4096, 250_123, 270_000), 557, True),
        ("holdout-wide", (3_456_789, 16384, 400_003, 425_000), 3126, False),
    ]:
        rows, batch, groups, domain = dims
        inputs = dict(id=name, rows=rows, batch_rows=batch, domain=domain,
                      shape="int64_count", budget_pct=100, strict=False)
        grant = estimate(binary, inputs)["grant"]
        envelope = limits(rows, batch, domain)
        arrivals = list(history(rows, batch, groups, first, burst))
        cases.append(dict(job=dict(input=inputs, groups=groups, first=first, burst=burst),
                          grant=grant, limits=envelope, exact=exact(arrivals, batch)))
    return cases


def check(case, out):
    j, grant, prediction = case["job"], case["grant"], case["exact"]
    t = out["trace"]
    if out["grant"] != grant:
        raise ValueError("grant mismatch")
    arrivals = t["arrivals"]
    events = t["reservations"]
    if not arrivals or not events or arrivals[-1] != j["groups"]:
        raise ValueError("missing trace or incorrect final cardinality")
    if (t["response_bytes"] != 16*j["groups"] or t["final_reserved"] != 0
            or t["response_bytes"] > grant["response_bound"]
            or not 0 < t["work_peak"] <= t["total_peak"]):
        raise ValueError("inconsistent observation")
    if (fingerprint(arrivals) != prediction["arrivals_sha256"]
            or arrivals[:2] != prediction["first_two"]):
        raise ValueError("arrival history changed")
    measured = {k: t[k] for k in ("key_bytes", "count_bytes")}
    if any(v < 8*j["groups"] or v % 8 for v in measured.values()):
        raise ValueError("invalid capacity")
    failures = [k for k in measured if measured[k] != prediction[k]]
    if events != prediction["reservations"]:
        failures.append("reservations")
    measured.update(result_bytes=t["key_bytes"]+t["count_bytes"], pool_bytes=max(events))
    failures.extend("limit_" + k for k, v in measured.items() if v > case["limits"][k])
    return dict(id=j["input"]["id"], failures=failures, first_two=arrivals[:2],
                growth_events=len(events), **measured, work_peak=t["work_peak"],
                v2_work_headroom=grant["work"]-t["work_peak"],
                v2_total_headroom=grant["total"]-t["total_peak"],
                v2_result_headroom=grant["result_capacity"]-measured["result_bytes"],
                v2_pool_headroom=grant["engine_pool"]-measured["pool_bytes"])


if __name__ == "__main__":
    if sys.argv[1] == "limits":
        rows, batch, domain = sys.argv[2:]
        emit(limits(int(rows), int(batch), None if domain == "unknown" else int(domain)))
    else:
        cli(schedule, check)
