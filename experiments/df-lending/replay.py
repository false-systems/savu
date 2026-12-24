"""Audit the recorded schedule without starting SQL or a pod."""
import csv
import json
import re
import sys
from collections import Counter
from pathlib import Path

M = 1 << 20
CAP, FLOOR, START, LIMIT = 128*M, 32*M, 4*M, 250_000
POLICIES = "Direct Iox Queue Savu".split()
CASES = ("Fits Exact Nonreturnable Partial Late Cancel Extra Under10 Under25 "
         "Under50 Under100 UnderWeak Pressure PressurePaid").split()
FIELDS = ("cycle case round policy other estimate demand promised cut credited "
          "rolled_back deferred a b released ack_us admission_us queue_b_us "
          "pair_us peak final before after background_writes").split()


def check(ok, detail):
    if not ok:
        raise ValueError(detail)


def cgroup(path, cpu):
    lines = path.read_text().splitlines()
    check(lines[0] == lines[-1] and re.fullmatch(r"[a-f0-9]{64}  bench", lines[0]), path)
    quota, period = map(int, lines[1].removeprefix("cpu.max ").split())
    check(lines[1].startswith("cpu.max ") and quota == cpu*period > 0, path)
    stats = {}
    for line in lines[2:-1]:
        k, v = line.split()
        check(k not in stats and v.isdecimal(), line)
        stats[k] = int(v)
    check(stats["memory.max"] == 768*M and stats["memory.swap.max"] == 0, path)
    check(0 < max(stats["start"], stats["end"]) <= stats["peak"] <= 768*M, path)
    for k in ("low", "high", "max", "oom", "oom_kill", "oom_group_kill"):
        check(stats[k] == 0, (path, k, stats[k]))
    return lines[0].split()[0], stats


def schedule(cycle, policies):
    for i, case in enumerate(CASES):
        for r in range(1, 5 if case.startswith("Pressure") else 2):
            for j in range(4):
                yield cycle, case, r, policies[(j + i + cycle + r - 2) % 4]


def audit(row, key, physical_peak):
    _, case, _, policy = key
    check(None not in row and None not in row.values(), key)
    for k in FIELDS:
        if k not in ("case", "policy", "a", "b", "deferred"):
            check(row[k].isascii() and row[k].isdecimal(), (key, k))
            row[k] = int(row[k])
    check(tuple(row[k] for k in FIELDS[:4]) == key, key)

    def expect(**expected):
        for k, v in expected.items():
            check(row[k] == v, (key, k, row[k], v))

    other = 8*M if case.startswith("Pressure") else 0
    demand = 88*M if case == "Fits" else 110*M
    pct = dict(Under10=90, Under25=75, UnderWeak=75, Under50=50, Under100=0)
    estimate = demand * pct.get(case, 100) // 100
    promise = dict(Nonreturnable=0, UnderWeak=0, PressurePaid=22).get(case, 14)*M
    expect(other=other, demand=demand, estimate=estimate, promised=promise, final=0)
    check((row["background_writes"] > 0) == bool(other), key)
    check(all(0 < row[k] <= physical_peak for k in ("before", "after")), key)
    # Derive the largest permitted B from the policy. Only Queue skips a
    # second check against its forecast once it has accepted the borrower.
    room = CAP - other - FLOOR
    refused = policy == "Iox" and demand > room
    deferred = ((policy == "Checked" and demand > room) or
                (policy == "Queue" and estimate > room) or
                (policy == "Savu" and demand > room + promise))
    rollback = estimate if (refused or deferred) and estimate <= room else 0
    live = 0 if refused or deferred else demand
    cut = max(0, live - room) if policy == "Savu" else 0
    cancelled = case == "Cancel" and not refused
    release = live if cancelled else cut - (M if case == "Partial" and cut else 0)
    expect(rolled_back=rollback, cut=cut, released=release, deferred=str(deferred).lower(),
           b="refused" if refused else "cancelled" if cancelled else "ok")
    ack, decision, retries, elapsed = (row[k] for k in
                                      ("ack_us", "admission_us", "queue_b_us", "pair_us"))
    check(ack <= decision <= elapsed and retries <= elapsed, key)
    check((retries > 0) == (deferred and not cancelled), key)
    if retries:
        check(retries >= decision, key)
    if case == "Late" and cut:
        check(ack >= 300_000, key)
    # Timestamp truncation to microseconds leaves one ambiguous tick.
    if ack == LIMIT:
        check(row["credited"] in (0, release), key)
    else:
        expect(credited=release if ack < LIMIT else 0)
    extra = M if case == "Extra" else 0
    remaining = live - release + extra
    status = "ok" if remaining <= room else "short" if policy == "Savu" else "refused"
    if decision > LIMIT or (decision == LIMIT and row["a"] == "timeout"):
        status = "timeout"
    expect(a=status)
    if status == "ok":
        check(live - row["credited"] + extra <= room, key)
    peak = other + max(START + max(rollback, live),
                       (FLOOR if status == "ok" else START) + remaining,
                       demand if deferred and not cancelled else 0)
    expect(peak=peak)
    check(peak <= CAP, key)


def summarize(rows, policies):
    result = {}
    for policy in policies:
        subset = [r for r in rows if r["policy"] == policy]
        waits = [r["queue_b_us"] for r in subset if r["queue_b_us"]]
        result[policy] = {
            "trials": len(subset),
            "pairs": sum(r["a"] == r["b"] == "ok" for r in subset),
            "a": dict(Counter(r["a"] for r in subset)),
            "b": dict(Counter(r["b"] for r in subset)),
            "deferred": sum(r["deferred"] == "true" for r in subset),
            "retried": len(waits),
            "retry_range_us": [min(waits), max(waits)] if waits else [],
            "max_admission_us": max(r["admission_us"] for r in subset),
            "a_misses_by_case": dict(Counter(r["case"] for r in subset if r["a"] != "ok")),
        }
    return result


def compare(rows):
    """Match both hosts on input schedule, never on timing or row order."""
    pairs = {}
    for row in rows:
        key = (row["cycle"], row["case"], row["round"])
        pairs.setdefault(key, {})[row["policy"]] = row
    counts = Counter()
    saved = Counter()
    for (_, case, _), group in pairs.items():
        queue, loan = group["Checked"], group["Savu"]
        if case == "Cancel":
            counts["cancellation"] += 1
            continue
        q_ok = queue["a"] == queue["b"] == "ok"
        s_ok = loan["a"] == loan["b"] == "ok"
        if q_ok and s_ok:
            counts["both_completed"] += 1
            if queue["queue_b_us"] and not loan["queue_b_us"]:
                saved[case] += 1
        elif q_ok:
            counts["checked_only"] += 1
        elif s_ok:
            counts["savu_only"] += 1
        else:
            counts["neither"] += 1
    return dict(outcomes=dict(counts), both_completed_without_savu_retry=dict(saved),
                retries_avoided_on_common_success=sum(saved.values()))


def replay(root, checked=False):
    policies = ["Checked" if checked and p == "Queue" else p for p in POLICIES]
    cycles, hashes, all_rows = {}, set(), []
    for cycle, cpu in enumerate([1, 2, 4], 1):
        digest, cg = cgroup(root / f"{cycle}.cgroup", cpu)
        hashes.add(digest)
        writes = {}
        with (root / f"{cycle}.csv").open(newline="") as stream:
            reader = csv.DictReader(stream)
            check(reader.fieldnames == FIELDS, "header")
            rows = list(reader)
        for row, key in zip(rows, schedule(cycle, policies), strict=True):
            audit(row, key, cg["peak"])
            count = row["background_writes"]
            if count:
                check(writes.setdefault(row["case"], count) == count, key)
        cycles[str(cpu)] = dict(cgroup=cg, writes=writes, policies=summarize(rows, policies))
        all_rows.extend(rows)
    check(len(hashes) == 1, "different executables")
    result = dict(binary_sha256=hashes.pop(), cpu_quota=cycles,
                  policies=summarize(all_rows, policies))
    if checked:
        result["matched"] = compare(all_rows)
    return result


if __name__ == "__main__":
    if len(sys.argv) not in (2, 3) or (len(sys.argv) == 3 and sys.argv[2] != "--checked"):
        sys.exit("usage: replay.py RAW_DIRECTORY [--checked]")
    print(json.dumps(replay(Path(sys.argv[1]), len(sys.argv) == 3), indent=2, sort_keys=True))
