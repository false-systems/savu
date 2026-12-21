"""Reconcile each budget, then separate file growth from changes in service charge."""
import json
from pathlib import Path
import sys
from unittest.mock import patch

from allowance import CEILING, CHUNK, EXTRAS, MIB, PLAN, budget
from materialized import SIZES
import replay_materialized as previous
from replay_writer import SIDES, check, distribution, permits, split_events, summarize
from sustained import AMOUNTS, SECOND, SQL, WORKER

KIB = 1024


def fits_without_margin(available, request, extra):
    # Even a clipped zero cannot become a grant. All requests exceed the margin.
    check(0 <= available < request and 0 <= extra*MIB < request, "refusal arithmetic")
    return available + extra*MIB >= request


def turns(events, done, release):
    """Find a refused SQL request between two mapping yields at the end of a refill."""
    tail = [(at, r) for at, end, _, r in events if release-2*SECOND <= at and end < release]
    samples = [(at, b[3]) for (at, a), (_, b), (_, c) in zip(tail, tail[1:], tail[2:])
               if a == c == ["yield", WORKER] and b[:3] == ["wait", SQL, 0]]
    readings = [v for _, v in samples]
    return dict(observed=len(readings), fits=sum(v >= AMOUNTS[WORKER] for v in readings),
                fits_after_done=sum(at >= done and v >= AMOUNTS[WORKER] for at, v in samples),
                max_available_mib=max(readings)/MIB if readings else None)


def change(pair, grant, write, stop, grants):
    before, after = pair
    for point in pair:
        check(len(point) == 7 and all(type(x) is int and x >= 0 for x in point)
              and point[2] > 0, "bracket sample")
    check(grant <= before[0] <= before[1] <= write[2] <= write[3]
          <= after[0] <= after[1] <= stop, "bracket clock")
    overlap = [name for name, intervals in zip(SIDES, grants, strict=True)
               if any(a <= after[1] and b > before[0] for a, b in intervals)]
    current, anon, file, shmem, kernel = (b-a for a, b in zip(before[2:], after[2:]))
    return dict(
        overlap=overlap,
        span_ms=(after[1]-before[0])/1000,
        before_mib=before[2]/MIB, after_mib=after[2]/MIB,
        spare_kib=(CEILING-before[2]-CHUNK)/KIB,
        extra_kib=(current-CHUNK)/KIB,
        exact=(before[5] == write[4]-CHUNK and after[5] == write[4]),
        shmem_kib=shmem/KIB, anon_kib=anon/KIB, kernel_kib=kernel/KIB,
        other_file_kib=(file-shmem)/KIB,
        residual_kib=(current-anon-file-kernel)/KIB,
    )


def trial(row, policy, condition, cooperative=True):
    sizes, extra = condition
    check(row["budget"] == budget(extra), "guard allowance")
    result = previous.trial(row, policy, sizes, cooperative)
    regular, writer = split_events(row)
    grants = permits(regular)[0]
    for fill, drop, pulse in zip(row["moves"][::2], row["moves"][1::2],
                                 result["pulses"], strict=True):
        pulse["turns"] = turns(row["events"], fill["done"], drop[2])
        waits = [reply[3] for at, _, _, reply in row["events"]
                 if fill["at"] <= at < fill["deadline"] and reply[0] == "wait"
                 and reply[1] >= previous.FIRST_ID]
        check(len(waits) == pulse["writer_waits"], "writer refusals")
        fits = [fits_without_margin(v, CHUNK, extra) for v in waits]
        pulse["fits_without_margin"] = sum(fits)
        pulse["final_fits"] = bool(pulse["final_wait"] and fits[-1])
        admissions = [end for at, end, op, _ in writer
                      if fill["at"] <= at < fill["deadline"] and op == "admit"]
        check(len(fill["brackets"]) == len(fill["writes"]), "bracket count")
        changes = []
        for i, pair in enumerate(fill["brackets"]):
            points = fill["observations"][i]
            stop = points[0][0] if points else fill["done"]
            changes.append(change(pair, admissions[i], fill["writes"][i], stop, grants))
        pulse["changes"] = changes
        pulse["bracket_peak_mib"] = max((p[2]/MIB for pair in fill["brackets"] for p in pair),
                                        default=0)
    waits = {name: [] for name in SIDES}
    for _, _, amount, reply in regular:
        if reply[0] == "wait":
            waits[SIDES[reply[1]]].append(fits_without_margin(reply[3], amount, extra))
    result["queue_refusals"] = {name: dict(waits=len(v), fits_without_margin=sum(v))
                                for name, v in waits.items()}
    return dict(extra_mib=extra, **result)


def growth(changes):
    values = [c["extra_kib"] for c in changes]
    return dict(extra_kib=distribution(values),
                negative=sum(v < 0 for v in values),
                equal=sum(v == 0 for v in values),
                plus_256_kib=values.count(256),
                above_mib={e: sum(v > e*KIB for v in values) for e in EXTRAS},
                above_spare=sum(c["extra_kib"] > c["spare_kib"] for c in changes),
                exact=sum(c["exact"] for c in changes),
                kernel_kib=distribution(c["kernel_kib"] for c in changes),
                span_ms=distribution(c["span_ms"] for c in changes),
                largest=max(changes, key=lambda c: c["extra_kib"], default=None))


def group(pulses, extra):
    return dict(**summarize(pulses),
                deadline_mib=sum(p["deadline_mib"] for p in pulses),
                above_working=sum(p["peak_mib"] > CEILING/MIB-extra for p in pulses),
                missing_confirmation=sum(p["missing_confirmation"] for p in pulses),
                unused=sum(p["unused"] for p in pulses),
                writer_waits=sum(p["writer_waits"] for p in pulses),
                fits_without_margin=sum(p["fits_without_margin"] for p in pulses),
                affected=sum(p["fits_without_margin"] > 0 for p in pulses),
                final_waits=sum(p["final_wait"] is not None for p in pulses),
                final_fits=sum(p["final_fits"] for p in pulses),
                bracket_peak_mib=max(p["bracket_peak_mib"] for p in pulses),
                confirmation_peak_mib=max(p["confirmation_peak_mib"] for p in pulses))


def policy_summary(trials, policy):
    pulses = [p for t in trials if t["policy"] == policy for p in t["pulses"]]
    changes = [c for p in pulses for c in p["changes"]]
    pending = [p["final_wait"]["pending_mib"] for p in pulses if p["final_wait"]]
    quiet = [p["turns"] for p in pulses if not any(p[k]["late_completions"] for k in SIDES)]
    return dict(**summarize(pulses),
                deadline_mib=sum(p["deadline_mib"] for p in pulses),
                appends=len(changes), alone=sum(not c["overlap"] for c in changes),
                quiet_turns=dict(observed=sum(q["observed"] > 0 for q in quiet),
                                 fits=sum(q["fits"] > 0 for q in quiet),
                                 after_done=sum(q["fits_after_done"] > 0 for q in quiet),
                                 max_available_mib=distribution(q["max_available_mib"] for q in quiet)),
                final_pending_mib={int(v): pending.count(v) for v in sorted(set(pending))})


def compare(trials):
    arms = {}
    changes = []
    for extra in EXTRAS:
        selected = [t for t in trials if t["extra_mib"] == extra]
        pulses = [p for t in selected for p in t["pulses"]]
        for i, pulse in enumerate(pulses):
            for j, c in enumerate(pulse["changes"], 1):
                changes.append(dict(extra_mib=extra, policy=selected[i//4]["policy"],
                                    block=i//4+1, refill=i%4+1, chunk=j, **c))
        if not extra:
            control = pulses
        differences = [a["deadline_mib"]-b["deadline_mib"]
                       for a, b in zip(pulses, control, strict=True)]
        arms[extra] = dict(
            working_mib=CEILING/MIB-extra, overall=group(pulses, extra),
            by_size={s: group([p for p in pulses if p["size_mib"] == s], extra) for s in SIZES},
            by_policy={policy: group([p for t in selected if t["policy"] == policy
                                      for p in t["pulses"]], extra)
                       for policy in ("retry", "alternate")},
            queue_refusals={name: {k: sum(t["queue_refusals"][name][k] for t in selected)
                                   for k in ("waits", "fits_without_margin")} for name in SIDES},
            more=sum(v > 0 for v in differences), less=sum(v < 0 for v in differences),
            equal=differences.count(0), delta_mib=sum(differences),
            totals={k: sum(t[k] for t in selected) for k in
                    ("sql", "chunks", "correct", "all_chunks", "errors", "left", "crossed")},
            ranges={k: distribution(t[k] for t in selected) for k in
                    ("sql_gap_s", "worker_gap_s", "peak_mib", "competing_pct")},
        )
    alone = [c for c in changes if not c["overlap"]]
    policies = {name: policy_summary(trials, name) for name in ("retry", "alternate")}
    return dict(arms=arms, policies=policies, growth=dict(
        all=growth(changes),
        concurrent=growth([c for c in changes if c["overlap"]]),
        alone=growth(alone),
        alone_exact=growth([c for c in alone if c["exact"]]),
        near=growth([c for c in alone if c["spare_kib"] <= 16*KIB]),
        by_policy={policy: growth([c for c in alone if c["policy"] == policy])
                   for policy in ("retry", "alternate")},
    ))


def report(folder):
    prior = previous.prior
    with patch.object(prior, "ORDER", PLAN), patch.object(prior, "trial", trial):
        study = prior.study(folder, True)
    return dict(ceiling_mib=CEILING/MIB, **compare(study["trials"]), **study)


if __name__ == "__main__":
    print(json.dumps(report(Path(sys.argv[1])), indent=2, sort_keys=True))
