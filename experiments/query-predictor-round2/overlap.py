"""Replacement study. Only the cap-based forecast controls the host grant."""
import json
import sys

from experiment import cli, emit
from growth import check as check_growth, exact, limits, power
from v2 import estimate


def table(buckets):
    return 17 * buckets + 16


def old_buckets(groups):
    return power((8 * groups + 6) // 7) // 2


def revise(grant, batch, b, prior, result_bytes, pool_bytes):
    """Replace both v2 container terms, retaining all other costs once."""
    stable = table(2*b) + result_bytes + 8*batch
    overlap = table(b) + table(2*b) + 8*(b + prior + batch)
    work = grant["work"] - max(grant["stable"], grant["overlap"]) + max(stable, overlap)
    total = work + grant["response_bound"]
    return dict(grant, stable=stable, overlap=overlap, result_capacity=result_bytes,
                engine_pool=pool_bytes, work=work, total=total, budget=total)


def blind(inputs, v2):
    """No cardinality from the fixture, key sequence or prior observations."""
    batch = inputs["batch_rows"]
    cap = v2["group_cap"]
    if cap < 65536 or not 2048 <= batch <= 8192 or inputs["rows"] < 8 * 65536:
        raise ValueError("outside overlap study")
    b = old_buckets(cap)
    ceilings = limits(inputs["rows"], batch, inputs["domain"])
    return revise(v2, batch, b, 2 * (7*b//8 - 1),
                  ceilings["result_bytes"], ceilings["pool_bytes"])


def history_model(groups, batch, first, v2):
    step = batch // 8
    if groups < 65536 or not step <= first <= 2*step:
        raise ValueError("unsupported prefix")
    arrivals = [first] + [min(groups, n + step) for n in range(step, groups, step)]
    prediction = exact(arrivals, batch)
    b = old_buckets(groups)
    threshold = 7*b//8
    crossing = next(i for i, g in enumerate(arrivals) if g > threshold)
    count = 0
    levels = []
    resizes = []
    for i, seen in enumerate(arrivals):
        if seen > count:
            count = max(4, seen, 2*count)
            resizes.append(i)
        levels.append(count)
    prior = levels[crossing - 1]
    near = min(resizes, key=lambda i: abs(i-crossing))
    # A growing reservation marks the end of the corresponding batch.
    def callback(index):
        return len(exact(arrivals[:index+1], batch)["reservations"]) - 1
    witness = dict(b=b, batch=crossing+1, count_batch=near+1,
                   table_callback=callback(crossing), count_callback=callback(near),
                   prior_bytes=8*prior, next_bytes=8*levels[near],
                   key_bytes=8*b, old_bytes=table(b), new_bytes=table(2*b))
    buffers = prediction["key_bytes"] + prediction["count_bytes"]
    model = revise(v2, batch, b, prior, buffers, prediction["reservations"][-1])
    return prediction, witness, model


def schedule(binary):
    cases = []
    for name, groups, domain, batch, first in [
        ("control", 800001, 800001, 8192, 1024),
        ("before", 800001, 800001, 8192, 1791),
        ("same", 800001, 800001, 8192, 1792),
        ("same-offset", 800001, 800001, 8192, 1795),
        ("after", 800001, 800001, 8192, 1796),
        ("late-double", 800001, 800001, 8192, 1562),
        ("late-fits", 800001, 800001, 8192, 1563),
        ("holdout-before", 398361, 410000, 4096, 895),
        ("holdout-same", 398361, 410000, 4096, 896),
        ("holdout-after", 398361, 410000, 4096, 898),
        ("holdout-small", 193333, 200000, 2048, 448),
        ("holdout-loose", 206401, 250001, 8192, 1792),
    ]:
        i = dict(id=name, rows=8*groups, batch_rows=batch, domain=domain,
                 shape="int64_count", budget_pct=100, strict=False)
        v2 = estimate(binary, i)["grant"]
        grant = blind(i, v2)
        prediction, witness, model = history_model(groups, batch, first, v2)
        cases.append(dict(job=dict(input=i, groups=groups, first=first), grant=grant,
                          v2=v2, exact=prediction, witness=witness, history=model,
                          limits=limits(i["rows"], batch, domain)))
    return cases


def single(iterable):
    items = list(iterable)
    if len(items) != 1:
        raise ValueError("absent or ambiguous allocation witness")
    return items[0]


def inspect(t, w):
    log = t["log"]
    events = log["events"]
    key, count = log["key_id"], log["count_id"]
    ticks = t["ticks"]
    if (len(ticks) != len(t["reservations"]) or not ticks
            or sorted(ticks) != ticks or ticks[-1] > t["mark"] or key == count):
        raise ValueError("invalid event markers")
    old, new = [single(e for e in events if e["after"] == w[field] and e["before"] == 0)
                for field in ("old_bytes", "new_bytes")]
    ids = {old["id"], new["id"], key, count}
    if len(ids) != 4:
        raise ValueError("overlapping identities")
    active = {}
    last = 0
    at_mark = None
    at_new = None
    for e in events:
        idx = e["id"]
        seq = e["seq"]
        if seq <= last or (e["before"] >= 131072 and active.get(idx) != e["before"]):
            raise ValueError("unmatched or unordered event")
        if e["before"] < 131072 and (idx != seq or idx in active):
            raise ValueError("invalid allocation birth")
        if seq > t["mark"] and at_mark is None:
            at_mark = active.copy()
        if e["after"] >= 131072:
            active[idx] = e["after"]
        else:
            active.pop(idx)
        if seq == new["seq"]:
            at_new = active.copy()
        last = seq
    if active or at_mark is None or at_new is None:
        raise ValueError("incomplete allocation window")
    if (at_mark.get(key) != t["key_bytes"] or at_mark.get(count) != t["count_bytes"]):
        raise ValueError("lost output lineage")
    freed = single(e for e in events if e["id"] == old["id"] and e["after"] == 0)
    if not old["seq"] < new["seq"] < freed["seq"]:
        raise ValueError("no table overlap")
    if at_new.get(old["id"]) != w["old_bytes"] or not ids.issubset(at_new):
        raise ValueError("missing live allocation at replacement")
    failures = []
    if at_new[count] != w["prior_bytes"]:
        failures.append("prior_count")
    if at_new[key] != w["key_bytes"]:
        failures.append("prior_keys")
    def in_interval(seq, index):
        return 0 <= index < len(ticks) and (index == 0 or ticks[index-1] < seq) and seq <= ticks[index]
    for e in (new, freed):
        if not in_interval(e["seq"], w["table_callback"]):
            failures.append("table_timing")
    change = single(e for e in events if e["id"] == count and e["after"] == w["next_bytes"])
    if not in_interval(change["seq"], w["count_callback"]):
        failures.append("count_timing")
    if w["count_batch"] < w["batch"]:
        ordered = change["seq"] < new["seq"]
    else:
        ordered = freed["seq"] < change["seq"]
    if not ordered:
        failures.append("allocation_order")
    return failures, dict(count_at_replace=at_new[count], key_at_replace=at_new[key],
                          new_table_seq=new["seq"], old_free_seq=freed["seq"],
                          count_resize_seq=change["seq"], replacement_live=new["live"])


def check(case, out):
    row = check_growth(case, out)
    t = out["trace"]
    failures = row["failures"]
    extra, measurements = inspect(t, case["witness"])
    failures.extend(extra)
    result = dict(id=row["id"], failures=failures, **measurements,
                  work_peak=t["work_peak"], total_peak=t["total_peak"],
                  growth_events=row["growth_events"])
    if measurements["replacement_live"] > t["work_peak"]:
        raise ValueError("impossible peak")
    for model, field in [("v2", "v2"), ("history", "history"), ("blind", "grant")]:
        for part in ("work", "total"):
            delta = case[field][part] - t[part+"_peak"]
            result[model+"_"+part+"_headroom"] = delta
            if model != "v2" and delta < 0:
                failures.append(model+"_"+part)
    return result


if __name__ == "__main__":
    if sys.argv[1] == "forecast":
        binary, raw = sys.argv[2:]
        inputs = json.loads(raw)
        v2 = estimate(binary, inputs)
        if "unknown" in v2:
            emit(v2)
        else:
            emit(dict(classification="estimated", grant=blind(inputs, v2["grant"])))
    else:
        cli(schedule, check)
