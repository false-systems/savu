"""Reconstruct the initial-room rule and compare matched live trials."""
import json
from math import fsum
from pathlib import Path
import sys
from unittest.mock import patch

from selective import THRESHOLD, WAITS, patience, plan
import replay_patience as baseline
from replay_writer import check, distribution


def later_signal(events, attempt, deadline):
    """Look for a fresh refusal and yield after return, before any other grant."""
    returned = False
    for i in range(attempt+1, len(events)):
        at, _, _, reply = events[i]
        if at > deadline-patience.RUNWAY or reply[0] == "admit":
            break
        if reply[:2] == ["released", patience.WORKER]:
            returned = True
        if returned and reply == ["yield", patience.WORKER]:
            _, end, _, prev = events[i-1]
            if (prev[:3] == ["wait", patience.SQL, 0] and prev[3] >= 64*patience.MIB
                    and 0 <= at-end <= patience.FRESH):
                return dict(index=i, room_mib=prev[3]/patience.MIB, remaining_ms=(deadline-at)/1000)
    return None


def trial(row, policy, condition, cooperative=True):
    sizes, target, mode = condition
    check(row["mode"] == mode, "wrong mode")
    ordinary = baseline.choice
    initial = {}

    def choose(first, at, deadline, room, wait):
        # The baseline audit calls this only on an eligible turn in the
        # original stall. Remember the first observation even if room falls.
        start_room = initial.setdefault(deadline, room)
        if mode == "selective" and start_room < THRESHOLD:
            wait = 0
        return ordinary(first, at, deadline, room, wait)

    with patch.object(baseline, "choice", choose):
        t = baseline.trial(row, policy, (sizes, target, WAITS[mode]), cooperative)
    t["mode"] = mode
    moves = row["moves"]
    for p, fill, drop in zip(t["pulses"], moves[::2], moves[1::2], strict=True):
        sig = p["signal"]
        if sig is None:
            continue
        extra = p["extra"]
        if extra and extra["admitted"]:
            sig["later_signal"] = later_signal(row["events"], extra["attempt"], fill["deadline"])
        # SQL can resume independently of a waiting worker. Align its next
        # grant with actual truncation, just as for completed extra jobs.
        if sig["sql_grant_ms"] is not None:
            duration = round(sig["remaining_ms"]*1000) + drop[2] - fill["deadline"]
            sig["sql_before_truncate_ms"] = (duration - round(sig["sql_grant_ms"]*1000))/1000
    return t


def delay(ps):
    """Elapsed time to actual attempts. Count missing attempts separately."""
    return fsum(p["signal"]["delay_ms"] for p in ps if p["extra"])


def after_mapping(ps):
    """Measure the gap between the extra job returning and SQL or truncation."""
    leads, gaps, opportunities = [], [], []
    for p in ps:
        sig, extra = p["signal"], p["extra"]
        if sig.get("later_signal"):
            opportunities.append(sig["later_signal"])
        if "sql_before_truncate_ms" not in sig:
            continue
        lead = sig["sql_before_truncate_ms"]
        leads.append(lead)
        if extra and extra["admitted"]:
            gaps.append(max(0, extra["finish_before_truncate_ms"] - max(lead, 0)))
    return dict(n=len(ps), sql_observed=len(leads), sql_before_truncate=sum(x > 0 for x in leads),
                gap_ms=distribution(gaps), next_signal_ms=distribution(s["remaining_ms"] for s in opportunities),
                next_room_mib=distribution(s["room_mib"] for s in opportunities))


def summary(rows):
    ps = [p for t in rows for p in t["pulses"]]
    signals = [p["signal"] for p in ps if p["signal"]]
    margins = [p["extra"]["finish_before_truncate_ms"] for p in ps
               if p["extra"] and p["extra"]["admitted"]]
    return dict(**baseline.totals(rows), overall=baseline.refills(ps),
                delay_ms=delay(ps), delayed=sum(s.get("delay_ms", 0) > 0 for s in signals),
                after={low: after_mapping([p for p in ps if p["signal"]
                                         and low <= p["signal"]["room_mib"] < high])
                       for low, high in ((64, 96), (96, 128), (128, 224))},
                finish_margin_ms=distribution(margins),
                by_room=baseline.by_room(rows) if rows[0]["wait_ms"] else None,
                full_wait_by_room=baseline.by_room(rows, True) if rows[0]["wait_ms"] else None,
                memory=baseline.memory(rows))


def groups(rows):
    return {mode: summary([t for t in rows if t["mode"] == mode]) for mode in WAITS}


def compare(blocks):
    metrics = baseline.sizing.metrics

    def measured(t):
        return dict(**metrics(t), delay_ms=delay(t["pulses"]))

    pairs = (("selective", "fixed"), ("selective", "immediate"), ("fixed", "immediate"))
    with patch.object(baseline.sizing, "metrics", measured):
        results = {f"{a}_vs_{b}": baseline.compare(blocks, a, b) for a, b in pairs}
    for a, b in pairs:
        for key in ("work_mib", "sql", "delay_ms"):
            changes = [measured(group[a])[key] - measured(group[b])[key] for _, _, group in blocks]
            results[f"{a}_vs_{b}"][key]["leave_one_out_totals"] = [
                fsum(changes[:i]+changes[i+1:]) for i in range(len(changes))]
    return results


def study(folder, store):
    prior = baseline.sizing.base.previous.prior
    with patch.object(prior, "ORDER", plan(store)), patch.object(prior, "trial", trial), \
            patch.object(prior, "SIZES", patience.SIZES), patch.object(prior, "HERE", baseline.sizing.STABLE):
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
            check({t["mode"] for t in block} == set(WAITS), "incomplete block")
            blocks.append((i, block[0]["target_mib"], {t["mode"]: t for t in block}))
            rows.extend(block)
            if all(abs(p["cache_error_mib"]) <= 8 for t in block for p in t["pulses"]):
                matched.extend(block)
    return dict(stores=stores, ceiling_mib=patience.CEILING/patience.MIB,
                arms=groups(rows), matched=groups(matched) if matched else None,
                by_target={target: groups([t for t in rows if t["target_mib"] == target])
                           for target in patience.LEVELS}, paired=compare(blocks))


if __name__ == "__main__":
    print(json.dumps(report(Path(sys.argv[1])), indent=2, sort_keys=True))
