"""Reconstruct the only legal trim and check ordering against real guard calls."""
import gzip
import hashlib
import json
from math import fsum
from pathlib import Path
import sys
from unittest.mock import patch

from recheck import (ARMS, CAP, CEILING, CHUNK, FILE, INTERVAL, LIMIT, MASKS, MIB,
                     PAD, PAGE, QUERY, QUIET, RETRY, RUNWAY, SECOND, SPREAD, SQL,
                     WORKER, WORKER_DIR, budget, plan)
from replay_writer import (ERROR, FIXED, HZ, SUCCESS, check, count, distribution,
                           fixed_ceiling, reconcile)
import design


def command(cmd, action, size, earliest, latest):
    check(cmd[:2] == ["ram", action] and cmd[4] == size and
          earliest <= cmd[2] <= cmd[3] <= latest, "command size or timing")


def balance(events, start):
    live = {}
    last = start
    for a, b, amount, reply in events:
        op, side, pending = reply[:3]
        check(last <= a <= b and side in (SQL, WORKER, 2), "guard clock")
        if op == "released":
            check(amount == 0 and side in live and len(reply) == 3, "unknown release")
            del live[side]
        else:
            check(side not in live and amount == (QUERY if side == SQL else CHUNK),
                  "wrong grant size or duplicate")
            if op == "admit":
                check(len(reply) == 3, "grant format")
                live[side] = amount
            else:
                check(op == "wait" and len(reply) == 4 and 0 <= reply[3] < amount, "bad refusal")
        check(pending == sum(live.values()), "unbalanced promises")
        last = b
    check(not live, "unreturned permit")


def verify_decision(w, idx):
    events = w["events"]
    _, end, _, reply = events[idx]
    deadline = w["start"]+SECOND
    d = w["decision"]
    if reply[0] == "admit" or end > deadline-RUNWAY:
        check(d is None, "unexpected decision")
        return None, 0
    check(d is not None, "missing decision")
    index, at, size, cmd = d
    check(index == idx and end <= at <= deadline-RUNWAY and reply[:3] == ["wait", SQL, 0],
          "stale decision")
    gap = QUERY-reply[3]
    eligible = not w["hold"] or w["arm"] in ("return", "return_pad")
    expected = 0
    if eligible and 0 < gap <= CAP:
        rounded = ((gap-1)//PAGE+1)*PAGE
        expected = min(CAP, rounded+(PAD if w["arm"] in ("once_pad", "return_pad") else 0))
    check(expected == size, "policy amount")
    command(cmd, f"trim{size}", FILE-size, at, min(w["drop"][2], events[idx+1][0]))
    return gap, size


def charge_check(w, grant, offset, size):
    """Last independent sample before the grant request. Never count future data."""
    if not w["decision"] or grant[1] >= w["start"]+SECOND:
        return None
    samples = [p for p in w["trace"] if w["decision"][3][3] <= p[0] < grant[0]]
    if not samples or grant[0]-samples[-1][0] > RETRY:
        return None
    last = samples[-1]
    if last[4] != offset+FILE-size:
        return None
    first = next(p for p in samples if p[4] == last[4])
    total = last[1]+QUERY
    return dict(sample_age_ms=(grant[0]-last[0])/1000, current_mib=last[1]/MIB,
                fits=total <= LIMIT, needs_trim=total <= LIMIT < total+size,
                first_anon_mib=first[2]/MIB, last_anon_mib=last[2]/MIB,
                shmem_mib=last[4]/MIB, stable_shmem=all(p[4] == last[4] for p in samples))


def window(w, gap, hold, arm):
    check((w["gap"], w["hold"], w["arm"]) == (gap, hold, arm), "wrong assignment")
    base, added, removed = w["base"], w["added"], w["removed"]
    target = min(256, max(0, round((LIMIT-QUERY-FILE-base[1])/MIB)+gap))
    offset = target*MIB
    check(base[4] == 0 and base[0] <= added[1] <= added[2] and added[0] == target and
          removed[0] == -1 and added[3] == removed[3] == offset, "background")
    events = w["events"]
    balance(events, added[2])
    check(len(w["writes"]) == FILE//CHUNK, "partial file")
    for j, (cmd, a, b) in enumerate(w["writes"]):
        grant, release = events[2*j:2*j+2]
        length = (j+1)*CHUNK
        check(grant[3][:2] == ["admit", 2] and release[3][:2] == ["released", 2], "writer grant")
        command(cmd, "append", length, grant[1], a[0])
        check(a[0]+INTERVAL <= b[0] <= release[0] and a[4] == b[4] == offset+length,
              "unconfirmed charge")
    i = 2*len(w["writes"])
    start = w["start"]
    deadline = start+SECOND
    check(events[i-1][1] <= start and len(w["mapping"]) == (2 if hold else 0), "worker schedule")
    if hold:
        load, free = w["mapping"]
        check(events[i][3][:2] == ["admit", WORKER] and load[0]*MIB == CHUNK and
              events[i][1] <= load[1] < load[2] <= start and load[4]-load[3] >= CHUNK and
              free[0] == 0 and start+hold*1000 <= free[1] <= free[2] and
              free[3]-free[4] >= CHUNK, "worker mapping")
        i += 1
        check(events[i][0] >= start and events[i][3][:3] == ["wait", SQL, CHUNK], "no initial stall")
        while events[i][3][:3] == ["wait", SQL, CHUNK]:
            i += 1
        check(events[i-1][1] <= free[1] and free[2] <= events[i][0] and
              events[i][3] == ["released", WORKER, 0], "worker return")
        i += 1
    check(events[i][0] >= start and events[i][3][1] == SQL, "first eligible SQL attempt")
    gap_bytes, size = verify_decision(w, i)
    for k in range(i, len(events)-2):
        check(events[k][3][:3] == ["wait", SQL, 0] and
              events[k+1][0] >= events[k][1]+RETRY, "invalid SQL retry")
    grant, release = events[-2:]
    sent, done, status = w["answer"]
    check(grant[3] == ["admit", SQL, QUERY] and release[3] == ["released", SQL, 0] and
          grant[1] <= sent < done <= release[0] and status == 200, "SQL lifetime")
    check(release[1] <= removed[1] <= removed[2], "cleanup")
    a, b = w["cpu"]
    command(w["drop"], "release", 0, deadline, b["at"])
    check(a["at"] <= start and b["at"] <= removed[1] and a["throttled"] == b["throttled"],
          "CPU samples")
    busy = max(design.background(a, b))
    trace = w["trace"]
    check(added[2] <= trace[0][0] <= start and deadline <= trace[-1][0] <= removed[1] and
          all(p[0] < q[0] for p, q in zip(trace, trace[1:])), "sampler clock")
    kept = bool(w["decision"]) and any(w["decision"][3][3] <= p[0] < w["drop"][2] and
                                      p[4] == offset+FILE-size for p in trace)
    next_try = events[i+1][3] if gap_bytes is not None else None
    return dict(arm=arm, target_mib=gap, hold_ms=hold, busy_pct=busy,
                gap_mib=gap_bytes/MIB if gap_bytes is not None else None, trim_mib=size/MIB,
                lag_ms=(grant[1]-start)/1000, finish_ms=(release[1]-start)/1000,
                eligible_ms=(events[i][1]-start)/1000,
                charge=charge_check(w, grant, offset, size),
                grant=grant[1] < deadline, finished=release[1] < deadline, kept=kept,
                first_retry=next_try is not None and next_try[0] == "admit",
                residual_kib=(QUERY-next_try[3])/1024 if next_try and next_try[0] == "wait" else 0,
                peak_mib=max(p[1] for p in trace)/MIB,
                sample_gap_ms=max(q[0]-p[0] for p, q in zip(trace, trace[1:]))/1000)


def block(row, condition, previous_end):
    gap, hold, order = condition
    check(row["budget"] == budget(1), "guard limit")
    screen = row["screen"]
    check(1 <= len(screen) <= 8, "CPU screen")
    for j, (a, b) in enumerate(screen, 1):
        check(previous_end <= a["at"] <= b["at"]-SECOND, "screen clock")
        previous_end = b["at"]
        quiet = max(design.background(a, b)) <= QUIET
        check(not quiet or j == len(screen), "continued after quiet screen")
    check(quiet or len(screen) == 8, "short screen")
    ws = row["windows"]
    check(row["jobs"] == [[w["answer"] for w in ws], [w["mapping"] for w in ws if w["mapping"]]],
          "job inventory")
    records = {}
    for w, arm in zip(ws, order, strict=True):
        check(previous_end <= w["base"][0], "overlapping windows")
        records[arm] = window(w, gap, hold, arm)
        previous_end = w["removed"][2]
    busy = [v["busy_pct"] for v in records.values()]
    matched = quiet and max(busy) <= QUIET and max(busy)-min(busy) <= SPREAD
    return dict(target_mib=gap, hold_ms=hold, quiet=quiet, matched=matched, windows=records)


def study(folder, store):
    path = folder/f"store{store}"
    build = json.loads((path/"build.json").read_text())
    check(build["worker"] == hashlib.sha256((WORKER_DIR/"worker.py").read_bytes()).hexdigest()
          and build["masks"] == list(map(list, MASKS)) and build["hz"] == HZ
          and build["limit"] == 6<<30 and not build["swap"], "service configuration")
    blocks = []
    with gzip.open(path/"trials.jsonl.gz", "rt") as f, patch.object(design, "MASKS", MASKS):
        setup = json.loads(next(f))
        check(fixed_ceiling(setup) == CEILING, "calibration")
        end = setup["cleanup"][3]
        previous = None
        for condition in plan(store):
            row = json.loads(next(f))
            before, after = row["before"], row["after"]
            if previous is None:
                check(count(before, SUCCESS) == 3 and not count(before, ERROR), "warmup")
                fixed = {k: count(before, k) for k in FIXED}
            else:
                reconcile(previous, before, [])
            check(all(count(s, k) == v for s in (before, after) for k, v in fixed.items()),
                  "storage drift")
            blocks.append(block(row, condition, end))
            reconcile(before, after, [200]*len(ARMS))
            previous, end = after, row["windows"][-1]["removed"][2]
        final = json.loads(next(f))
        check(final["ready"] and final["count"] == 1_000_000 and not f.read(), "final health")
        reconcile(previous, final["final"], [200])
    return dict(build=build, blocks=blocks)


def summary(ws):
    return dict(n=len(ws), over_cap=sum((w["gap_mib"] or 0) > CAP/MIB for w in ws),
                initial_grants=sum(w["gap_mib"] is None for w in ws),
                mean_busy_pct=fsum(w["busy_pct"] for w in ws)/len(ws) if ws else None,
                grants=sum(w["grant"] for w in ws),
                finished=sum(w["finished"] for w in ws),
                trimmed=sum(w["trim_mib"] > 0 for w in ws),
                total_mib=sum(w["trim_mib"] for w in ws),
                first_retry=sum(w["first_retry"] for w in ws),
                retained_seen=sum(w["kept"] for w in ws),
                sampled=sum(w["charge"] is not None for w in ws),
                needs_trim=sum(w["charge"]["needs_trim"] for w in ws if w["charge"]),
                crossed=sum(w["peak_mib"] > CEILING/MIB for w in ws),
                residual_kib=distribution(w["residual_kib"] for w in ws if w["residual_kib"]),
                **{k: distribution(w[k] for w in ws) for k in
                   ("gap_mib", "busy_pct", "lag_ms", "finish_ms", "peak_mib", "sample_gap_ms")})


def compare(blocks):
    return {arm: summary([b["windows"][arm] for b in blocks]) for arm in ARMS}


def coverable(w):
    gap = w["gap_mib"]
    return gap is not None and 0 < gap <= CAP/MIB


def paired(blocks, pairs):
    # Keep both observations even when a policy chose zero.
    observations = [(b["windows"][a], b["windows"][ref]) for b in blocks for a, ref in pairs]
    results = {}
    for key in ("first_retry", "grant", "finished", "lag_ms", "finish_ms", "trim_mib"):
        diffs = [a[key]-ref[key] for a, ref in observations]
        results[key] = dict(**distribution(diffs), higher=sum(d > 0 for d in diffs),
                            lower=sum(d < 0 for d in diffs), equal=diffs.count(0))
    return results


def report(folder):
    stores = [study(folder, store) for store in (1, 2)]
    a, b = [s["build"] for s in stores]
    check(dict(a, start_utc=b["start_utc"]) == b and a["start_utc"] < b["start_utc"],
          "build or store order")
    blocks = [b for s in stores for b in s["blocks"]]
    pending = [b for b in blocks if b["hold_ms"]]
    eligible = [w for b in blocks for w in b["windows"].values() if w["trim_mib"]]
    common = [b for b in blocks if all(map(coverable, b["windows"].values()))]
    common_pending = [b for b in common if b["hold_ms"]]
    both = [b for b in blocks if all(coverable(b["windows"][a]) for a in ("return", "return_pad"))]
    ready = [b for b in common if not b["hold_ms"]]
    timing = [("return", "once"), ("return_pad", "once_pad")]
    return dict(stores=stores, all=compare(blocks), pending=compare(pending),
                pending_by_timing={key: summary([w for b in pending for w in b["windows"].values()
                                                 if w["arm"].startswith(key)])
                                   for key in ("once", "return")},
                common_pending=compare(common_pending), common_idle=compare(ready),
                timing_pairs=paired(pending, timing), common_timing_pairs=paired(common_pending, timing),
                padding_pairs=paired(both, [("return_pad", "return")]),
                quiet_starts=sum(b["quiet"] for b in blocks),
                matched=compare([b for b in blocks if b["matched"]]),
                by_hold={ms: compare([b for b in blocks if b["hold_ms"] == ms])
                         for ms in (0, 200, 450)},
                by_padding={k: summary([w for w in eligible if w["arm"].endswith("_pad") == pad])
                            for k, pad in (("exact", False), ("plus_256", True))})


if __name__ == "__main__":
    print(json.dumps(report(Path(sys.argv[1])), indent=2, sort_keys=True))
