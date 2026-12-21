"""Follow the same SQL refusal through changing memory and file release."""
from bisect import bisect_left
import gzip
import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
EVIDENCE = HERE.parents[1] / "docs/evidence"
sys.path.insert(0, str(HERE.parent/"ahti-patience"))
from patience import CEILING, FRESH, MIB, RUNWAY, SECOND, SQL, WORKER
from allowance import budget
from replay_writer import check, distribution, fixed_ceiling, split_events
from sustained import AMOUNTS

LIMIT = CEILING - MIB
QUERY = AMOUNTS[SQL]
STUDIES = {"selective": (18, 18), "patience": (18, 18),
           "sizing": (24, 24, 12), "backfill": (18, 18)}
WINDOWS = (2, 3, 4)


def first_turn(events, attempts, opened, deadline, span):
    """First qualifying turn. Moving the observation start does not move a job."""
    start = max(opened, deadline-span*SECOND)
    for i, (at, _, _, reply) in enumerate(events):
        if not i or at < start:
            continue
        if at > deadline-RUNWAY:
            break
        if reply != ["yield", WORKER] and i not in attempts:
            continue
        a, b, _, prior = events[i-1]
        if (a >= start and 0 <= at-b <= FRESH and prior[:3] == ["wait", SQL, 0]
                and prior[3] >= 64*MIB):
            return i
    return None


def observation(row, i, deadline, low):
    events = row["events"]
    at = events[i][0]
    a, _, _, refusal = events[i-1]
    trace, probes = row["trace"], row["probes"]
    # Only use readings completed before the refusal request, even at the
    # conservative bound on the server clock. Preserve their ages.
    j = bisect_left(trace, a, key=lambda x: x[0])
    k = bisect_left(probes, a*1000+low, key=lambda x: x[1])
    check(j and k, "missing earlier samples")
    t, _, anon, files, _ = trace[j-1]
    _, end, _, held, _, _ = probes[k-1]
    return dict(event=i, remaining_ms=(deadline-at)/1000, room_mib=refusal[3]/MIB,
                file_mib=files/MIB, anon_mib=anon/MIB, held_mib=held/MIB,
                sample_age_ms=(at-t)/1000, probe_age_ms=(at*1000+low-end)/1e6)


def overlap(row, grant, end, base):
    """Follow the grant to the HTTP client, then to a busy slot in the server."""
    events = row["events"]
    ordinal = sum(e[3][:2] == ["admit", SQL] for e in events[:grant])
    _, dispatch, (sent, received, status), finished = row["jobs"][SQL][ordinal]
    release = next(e for e in events[grant+1:] if e[3][:2] == ["released", SQL])
    check(events[grant][1] <= dispatch <= sent < received <= release[0]
          and finished == release[1] and status == 200, "SQL job mismatch")
    result = dict(client_lead_ms=(end-sent)/1000)
    low = min(w-b for a, w, b in row["clocks"])
    high = max(w-a for a, w, b in row["clocks"])
    # Take the earliest busy slot and the earliest busy slot with a pool
    # reservation. Round each latest possible end up to a driver tick.
    for a, b, _, _, reserved, slots in row["probes"]:
        if a < sent*1000+high or b >= min(received, end)*1000+low or not slots:
            continue
        at = (b-low+999)//1000
        for label in ("slot", "pool"):
            if f"{label}_lead_ms" in result or (label == "pool" and not reserved):
                continue
            result[f"{label}_lead_ms"] = (end-at)/1000
            trace = row["trace"]
            k = bisect_left(trace, at+1, key=lambda s: s[0])
            if k < len(trace) and trace[k][0] < min(received, end):
                result[f"after_{label}_shmem_mib"] = (trace[k][4]-base)/MIB
        if reserved:
            break
    return result


def release(row, fill, drop, i, grant):
    """Compare pre-truncation refusals with the first subsequent SQL grant."""
    events = row["events"]
    start, end = drop[2:4]
    ask, reply = events[grant][:2]
    phase = ("before" if reply < start else "during" if start <= ask and reply < end
             else "after" if ask >= end else "straddled")
    info = dict(phase=phase, grant_event=grant, lead_ms=(start-reply)/1000,
                truncate_ms=(end-start)/1000)
    if phase == "before":
        return info
    waits = [j for j in range(i-1, grant) if events[j][1] < start
             and events[j][3][:3] == ["wait", SQL, 0]]
    check(waits, "missing refusal")
    last = waits[-1]
    info.update(best_mib=max(events[j][3][3] for j in waits)/MIB,
                last_mib=events[last][3][3]/MIB, last_age_ms=(start-events[last][1])/1000)
    # A worker entering after the last refusal changes the outstanding balance.
    # Require the file to be fully charged before release and observe the
    # service below the SQL threshold before the new SQL call even starts.
    trace = row["trace"]
    cut = bisect_left(trace, start, key=lambda s: s[0])
    base = fill["baseline"][4]
    check(cut > 0, "missing pre-release reading")
    before = trace[cut-1]
    if phase == "during":
        info.update(overlap(row, grant, end, base))
        after = bisect_left(trace, reply+1, key=lambda s: s[0])
        if after < len(trace) and trace[after][0] < end:
            sample = trace[after]
            info.update(after_grant_ms=(sample[0]-reply)/1000,
                        after_grant_shmem_mib=(sample[4]-base)/MIB)
    if (ask <= start or start-before[0] > 25_000 or before[4]-base != fill["target"]
            or before[1]+QUERY <= LIMIT or start-events[last][1] > FRESH
            or any(e[3][0] == "admit" for e in events[last+1:grant])):
        return info
    for t, current, anon, _, shmem in trace[cut:]:
        if t >= min(ask, end):
            break
        if current+QUERY <= LIMIT and base < shmem < before[4]:
            info["partial"] = dict(elapsed_ms=(t-start)/1000,
                                   released_mib=(before[4]-shmem)/MIB,
                                   left_mib=(shmem-base)/MIB,
                                   charge_drop_mib=(before[1]-current)/MIB,
                                   anon_change_mib=(anon-before[2])/MIB)
            break
    return info


def refills(row):
    check(row["budget"] == budget(1), "different guard budget")
    split_events(row)
    events = row["events"]
    check(all(amt == QUERY for _, _, amt, r in events
              if r[1] == SQL and r[0] in ("wait", "admit")), "SQL request size")
    attempts = set(row["attempts"])
    check(all(0 <= i < len(events) and events[i][3][1] == WORKER and
              events[i][3][0] in ("wait", "admit") for i in attempts), "invalid attempt")
    low = min(w-b for a, w, b in row["clocks"])
    high = max(w-a for a, w, b in row["clocks"])
    check(0 <= high-low < 1_000_000, "clock uncertainty")
    check(len(row["moves"]) == 8, "wrong refill count")
    for j, (fill, drop) in enumerate(zip(row["moves"][::2], row["moves"][1::2]), 1):
        opened, deadline = fill["opened"], fill["deadline"]
        if opened is None:
            continue
        check(fill["done"] <= opened <= drop[2] and deadline <= drop[2] <= drop[3]
              and fill["writes"][-1][-1] == fill["target"], "file publication")
        seen, grants = {}, {}
        for span in WINDOWS:
            i = first_turn(events, attempts, opened, deadline, span)
            if i is None:
                continue
            seen[span] = observation(row, i, deadline, low)
            grants[span] = next(k for k in range(i, len(events))
                                if events[k][3][:2] == ["admit", SQL])
        if seen:
            first = min(p["event"] for p in seen.values())
            grant = grants[max(seen)]
            yield dict(refill=j, scratch_mib=fill["target"]/MIB,
                       idle_nonfile_mib=(row["idle"][1]-row["idle"][3])/MIB,
                       turns=seen, grants=grants,
                       attempted=any(first <= i < grant and events[i][0] < drop[2] for i in attempts),
                       recovery=release(row, fill, drop, first, grant))


def archive():
    for study, counts in STUDIES.items():
        for store, expected in enumerate(counts, 1):
            path = EVIDENCE / f"ahti-{study}/store{store}/trials.jsonl.gz"
            with gzip.open(path, "rt") as f:
                check(fixed_ceiling(json.loads(next(f))) == CEILING, "wrong ceiling")
                for i in range(1, expected+1):
                    row = json.loads(next(f))
                    if study == "backfill" and row["arm"] == "once":
                        continue  # could already have used the exception before the timed window
                    check(row["arm"] in ("strict", "timed"), "unsupported timing")
                    policy = row.get("mode", row.get("wait_ms", row.get("sizing", row["arm"])))
                    for p in refills(row):
                        yield dict(study=study, store=store, trial=i, policy=policy, **p)
                final = json.loads(next(f))
                check(final["ready"] and final["count"] == 1_000_000 and not f.read(), "store health")


def counts(ps):
    return dict(n=len(ps), before=sum(p["recovery"]["phase"] == "before" for p in ps))


def window(ps, span):
    def room(p):
        return p["turns"][span]["room_mib"]

    low = [p for p in ps if room(p) < 96]
    resumed = [p for p in low if p["recovery"]["phase"] == "before"]
    return dict(**counts(low),
                by_study={s: counts([p for p in low if p["study"] == s]) for s in STUDIES},
                no_attempt=counts([p for p in low if not p["attempted"]]),
                remaining_when_successful_ms=distribution(p["turns"][span]["remaining_ms"] for p in resumed),
                by_room={a: counts([p for p in ps if a <= room(p) < b])
                         for a, b in ((64, 96), (96, 128), (128, 160), (160, 224))},
                by_file={a: counts([p for p in low if a <= p["turns"][span]["file_mib"] < b])
                         for a, b in ((0, 544), (544, 608), (608, 960.25))})


def recovery(ps):
    low = [p for p in ps if p["turns"][2]["room_mib"] < 96]
    outcomes = [p["recovery"] for p in low]
    blocked = [r for r in outcomes if r["phase"] != "before"]
    during = [r for r in outcomes if r["phase"] == "during"]
    partial = [r["partial"] for r in blocked if "partial" in r]
    return dict(n=len(low), before=len(outcomes)-len(blocked), during=len(during),
                idle_fits=sum(p["turns"][2]["file_mib"]+p["idle_nonfile_mib"] <= (LIMIT-QUERY)/MIB
                              for p in low),
                best_deficit_mib=distribution(QUERY/MIB-r["best_mib"] for r in blocked),
                last_age_ms=distribution(r["last_age_ms"] for r in blocked),
                fits_after_mib={v: sum(r["last_mib"]+v >= QUERY/MIB for r in blocked)
                                for v in (64, 128, 192)},
                delay_ms=distribution(-r["lead_ms"] for r in during),
                remaining_ms=distribution(r["truncate_ms"]+r["lead_ms"] for r in during),
                truncate_ms=distribution(r["truncate_ms"] for r in during),
                after_grant_ms=distribution(r.get("after_grant_ms") for r in during),
                after_grant_shmem_mib=distribution(r.get("after_grant_shmem_mib") for r in during),
                still_charged=sum(r.get("after_grant_shmem_mib", 0) > 0 for r in during),
                client_during=sum(r["client_lead_ms"] > 0 for r in during),
                slot_lead_ms=distribution(r.get("slot_lead_ms") for r in during),
                after_slot_shmem_mib=distribution(r.get("after_slot_shmem_mib") for r in during),
                charged_after_slot=sum(r.get("after_slot_shmem_mib", 0) > 0 for r in during),
                pool_lead_ms=distribution(r.get("pool_lead_ms") for r in during),
                after_pool_shmem_mib=distribution(r.get("after_pool_shmem_mib") for r in during),
                charged_after_pool=sum(r.get("after_pool_shmem_mib", 0) > 0 for r in during),
                partial=dict(n=len(partial),
                    charge_tracks_file=sum(abs(p["released_mib"]-p["charge_drop_mib"]) <= 1 for p in partial),
                    **{k: distribution(p[k] for p in partial) for k in
                       ("left_mib", "released_mib", "anon_change_mib", "charge_drop_mib", "elapsed_ms")}))


def report(ps):
    # This is a paired retrospective analysis, not a way to select new live jobs.
    check(all(set(p["turns"]) == set(WINDOWS) and len(set(p["grants"].values())) == 1
              for p in ps), "unpaired SQL grant")
    moved = [p for p in ps if p["turns"][4]["room_mib"] < 96 and p["recovery"]["phase"] == "before"]
    changes = {k: distribution(p["turns"][2][k]-p["turns"][4][k] for p in moved)
               for k in ("room_mib", "anon_mib", "file_mib", "held_mib")}
    return dict(stalls=ps, all=counts(ps), windows={s: window(ps, s) for s in WINDOWS},
                recovery=recovery(ps), resumed_changes=changes)


if __name__ == "__main__":
    print(json.dumps(report(list(archive())), indent=2, sort_keys=True))
