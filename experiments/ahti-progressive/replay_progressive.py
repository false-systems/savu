"""Audit partial scratch truncations and compare grants on a common clock."""
import json
from math import fsum
from pathlib import Path
import sys
from unittest.mock import patch

from progressive import HERE, LEAD, MIB, STEPS, patience, plan
import replay_patience as baseline
from replay_writer import check, distribution
from sustained import AMOUNTS, SQL

sys.path.insert(0, str(HERE.parent/"ahti-headroom"))
from headroom import LIMIT, QUERY, overlap


def verify_step(fill, drop, step):
    due = fill["deadline"]-LEAD
    command = fill["step"]
    if fill["opened"] is None or fill["opened"] > due:
        check(command is None, "release without timely confirmation")
        return
    check(command is not None, "missing release step")
    kind, action, at, end, size = command
    check((kind, action) == ("ram", f"step{step}") and size == fill["target"]-step*MIB
          and 0 < size <= fill["target"], "wrong suffix")
    check(due <= at <= end <= drop[2] and at < fill["deadline"], "release step timing")


def deficit(events, due):
    """Last uncontested SQL refusal strictly before the scheduled step."""
    for at, end, _, r in reversed(events):
        if at >= due:
            continue
        if end >= due or due-end > patience.FRESH or r[0] == "admit":
            return None
        if r[:2] == ["wait", SQL]:
            return (AMOUNTS[SQL]-r[3])/MIB if r[2] == 0 else None
    return None


def crossing(row, fill, grant):
    """Look for a charge crossing before a fresh SQL call without a competing grant."""
    at = fill["step"][2]
    ask = row["events"][grant][0]
    if ask <= at or deficit(row["events"], at) is None:
        return None
    if any(e[1] >= at and e[3][0] == "admit" for e in row["events"][:grant]):
        return None
    base = fill["baseline"][4]
    trace = row["trace"]
    before = next((p for p in reversed(trace) if p[0] < at), None)
    if (not before or at-before[0] > 25_000 or before[4]-base != fill["target"]
            or before[1]+QUERY <= LIMIT):
        return None
    for t, current, anon, _, shmem in trace:
        if t >= ask:
            break
        if t >= at and current+QUERY <= LIMIT:
            freed = before[4]-shmem
            return dict(elapsed_ms=(t-at)/1000, released_mib=freed/MIB,
                        charge_drop_mib=(before[1]-current)/MIB, anon_change_mib=(anon-before[2])/MIB,
                        needs_drop=freed > 0 and current+QUERY+freed > LIMIT)
    return None


def measure(row, fill, drop, step):
    verify_step(fill, drop, step)
    events = row["events"]
    deadline = fill["deadline"]
    due = deadline-LEAD
    cmd = fill["step"]
    result = dict(issued=cmd is not None, deficit_mib=deficit(events, due),
                  early=False, answered=False, delay_ms=None)
    if cmd:
        _, _, at, end, size = cmd
        base = fill["baseline"][4]
        before = [p for p in row["trace"] if fill["opened"] <= p[0] < at]
        after = [p for p in row["trace"] if end <= p[0] < drop[2]]
        result.update(lag_ms=(at-due)/1000, duration_ms=(end-at)/1000,
                      full_seen=any(p[4]-base == fill["target"] for p in before),
                      kept_seen=any(p[4]-base == size for p in after),
                      retained_mib=size/MIB)
    grant = next((i for i, (a, _, _, r) in enumerate(events)
                  if a >= due and r[:2] == ["admit", SQL]), None)
    if grant is None:
        return result
    at, end = events[grant][:2]
    result.update(event=grant, delay_ms=(end-due)/1000, early=end < deadline)
    if end < deadline:
        release = next(b for _, b, _, r in events[grant+1:] if r[:2] == ["released", SQL])
        result["answered"] = release < deadline
        if cmd:
            result["crossing"] = crossing(row, fill, grant)
            result["phase"] = ("before" if end < cmd[2] else "after" if at >= cmd[3] else
                               "during" if at >= cmd[2] and end < cmd[3] else "straddled")
        result.update(overlap(row, grant, deadline, fill["baseline"][4]))
    return result


def trial(row, policy, condition, cooperative=True):
    sizes, target, step = condition
    check(row["step_mib"] == step, "step assignment")
    t = baseline.trial(row, policy, (sizes, target, 0), cooperative)
    t["step_mib"] = step
    first = row["moves"][0]["deadline"]-LEAD
    t["before_step_sql"] = sum(job[-1] < first for job in row["jobs"][SQL])
    t["before_step_mib"] = sum(job[2][0][0] for job in row["jobs"][patience.WORKER] if job[-1] < first)
    for p, fill, drop in zip(t["pulses"], row["moves"][::2], row["moves"][1::2], strict=True):
        p["release"] = measure(row, fill, drop, step)
    return t


def outcomes(records):
    return dict(n=len(records), issued=sum(p["issued"] for p in records),
                early=sum(p["early"] for p in records), answered=sum(p["answered"] for p in records),
                delay_ms=distribution(p["delay_ms"] for p in records),
                slot=sum("slot_lead_ms" in p for p in records),
                pool=sum("pool_lead_ms" in p for p in records),
                charged=sum(p.get("after_slot_shmem_mib", 0) > 0 for p in records))


def summary(rows):
    ps = [p for t in rows for p in t["pulses"]]
    records = [p["release"] for p in ps]
    issued = [p for p in records if p["issued"]]
    stalled = [p for p in issued if p["deficit_mib"] is not None]
    crossings = [p["crossing"] for p in issued if p.get("crossing")]
    low = [p["release"] for p in ps if p["signal"] and p["signal"]["room_mib"] < 96
           and p["signal"]["remaining_ms"] > LEAD/1000]
    return dict(**baseline.totals(rows), overall=baseline.refills(ps),
                before_step_sql=sum(t["before_step_sql"] for t in rows),
                before_step_mib=sum(t["before_step_mib"] for t in rows),
                competing_pct=fsum(t["competing_pct"] for t in rows)/len(rows),
                all=outcomes(records), stalled=outcomes(stalled), low=outcomes(low),
                duration_ms=distribution(p["duration_ms"] for p in issued),
                lag_ms=distribution(p["lag_ms"] for p in issued),
                full_seen=sum(p["full_seen"] for p in issued), kept_seen=sum(p["kept_seen"] for p in issued),
                crossings=len(crossings), needs_drop=sum(c["needs_drop"] for c in crossings),
                phases={k: sum(p.get("phase") == k for p in issued)
                        for k in ("before", "during", "straddled", "after")},
                by_deficit={b: outcomes([p for p in stalled if a < p["deficit_mib"] <= b])
                            for a, b in ((0, 64), (64, 128), (128, 224))})


def groups(rows):
    return {s: summary([t for t in rows if t["step_mib"] == s]) for s in STEPS}


def ready_groups(blocks):
    """Keep the same refill positions whenever all three commands ran."""
    ready = {s: [] for s in STEPS}
    stalled = {s: [] for s in STEPS}
    for _, _, block in blocks:
        for i in range(4):
            records = {s: t["pulses"][i]["release"] for s, t in block.items()}
            if not all(r["issued"] for r in records.values()):
                continue
            for s, record in records.items():
                ready[s].append(record)
            if all(r["deficit_mib"] is not None for r in records.values()):
                for s, record in records.items():
                    stalled[s].append(record)
    return dict(ready={s: outcomes(rs) for s, rs in ready.items()},
                stalled={s: outcomes(rs) for s, rs in stalled.items()})


def compare(blocks):
    metrics = baseline.sizing.metrics

    def measured(t):
        values = [p["release"] for p in t["pulses"]]
        times = [p["delay_ms"] for p in values]
        return dict(**metrics(t), before_step_sql=t["before_step_sql"],
                    before_step_mib=t["before_step_mib"], early=sum(p["early"] for p in values),
                    answered=sum(p["answered"] for p in values),
                    delay_ms=fsum(times)/4 if None not in times else None)

    pairs = ((64, 0), (128, 0), (128, 64))
    with patch.object(baseline.sizing, "metrics", measured):
        results = {f"{a}_vs_{b}": baseline.compare(blocks, a, b) for a, b in pairs}
    for a, b in pairs:
        changes = [(measured(group[a]), measured(group[b])) for _, _, group in blocks]
        for key in ("work_mib", "sql", "early", "answered"):
            diffs = [m[key]-n[key] for m, n in changes]
            results[f"{a}_vs_{b}"][key]["leave_one_out_totals"] = [sum(diffs)-v for v in diffs]
    return results


def study(folder, store):
    prior = baseline.sizing.base.previous.prior
    with patch.object(prior, "ORDER", plan(store)), patch.object(prior, "trial", trial), \
            patch.object(prior, "SIZES", patience.SIZES), patch.object(prior, "HERE", HERE):
        result = prior.study(folder / f"store{store}", True)
    ts = result["trials"]
    check(all(a["cache"]["end"] <= b["cache"]["start"] for a, b in zip(ts, ts[1:])),
          "overlapping backgrounds")
    return {k: result[k] for k in ("build", "trials", "totals", "ranges")}


def report(folder):
    stores = [study(folder, i) for i in (1, 2)]
    a, b = [s["build"] for s in stores]
    check(dict(a, start_utc=b["start_utc"]) == b and a["start_utc"] < b["start_utc"],
          "build or store order")
    blocks, rows, matched = [], [], []
    for i, store in enumerate(stores, 1):
        ts = store["trials"]
        store["arms"] = groups(ts)
        for j in range(0, len(ts), 3):
            block = ts[j:j+3]
            check({t["step_mib"] for t in block} == set(STEPS), "incomplete block")
            blocks.append((i, block[0]["target_mib"], {t["step_mib"]: t for t in block}))
            rows.extend(block)
            if all(abs(p["cache_error_mib"]) <= 8 for t in block for p in t["pulses"]):
                matched.extend(block)
    return dict(stores=stores, ceiling_mib=patience.CEILING/MIB,
                same_positions=ready_groups(blocks),
                arms=groups(rows), matched=groups(matched) if matched else None,
                by_target={target: groups([t for t in rows if t["target_mib"] == target])
                           for target in patience.LEVELS}, paired=compare(blocks))


if __name__ == "__main__":
    print(json.dumps(report(Path(sys.argv[1])), indent=2, sort_keys=True))
