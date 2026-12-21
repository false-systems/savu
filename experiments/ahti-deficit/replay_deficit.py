"""Recompute suffix decisions, admission timing and matched CPU comparisons."""
import json
from math import ceil, fsum
from pathlib import Path
import sys
from unittest.mock import patch

from deficit import (AMOUNTS, ARMS, CAP, HERE, LEAD, MASKS, MIB, PAGE, QUIET, SECOND,
                     SPREAD, SQL, TRIES, choose, patience, plan)
import replay_progressive as prior
from replay_progressive import baseline, check, distribution, outcomes
import design
import replay_writer


def verify_step(events, fill, drop, arm):
    due = fill["deadline"]-LEAD
    cmd = fill["step"]
    if fill["opened"] is None or fill["opened"] > due:
        check(cmd is None and "decision" not in fill, "unconfirmed step")
        return
    check(cmd is not None and "decision" in fill, "missing step")
    at, count, gap, amount = fill["decision"]
    check(0 <= count <= len(events) and (not count or events[count-1][1] <= at)
          and (count == len(events) or at <= events[count][0]), "decision prefix")
    # Replay forwards. Any intervening grant invalidates the remembered refusal.
    expected = None
    for _, end, _, reply in events[:count]:
        if reply[0] == "admit":
            expected = None
        elif reply[:2] == ["wait", SQL]:
            expected = (AMOUNTS[SQL]-reply[3] if reply[2] == 0 and
                        at-end <= patience.FRESH else None)
    check(gap == expected, "wrong shortage")
    wanted = CAP
    if arm != "fixed":
        unit = {"chunk": 64*MIB, "page": PAGE}[arm]
        wanted = ceil(gap/unit)*unit if gap and 0 < gap <= CAP else 0
    check(amount == wanted, "wrong release")
    kind, action, start, end, size = cmd
    check((kind, action) == ("ram", f"trim{wanted}") and size == fill["target"]-wanted
          and 0 < size <= fill["target"], "wrong suffix")
    check(due <= at <= start <= end <= drop[2] and start < fill["deadline"], "release timing")


def cpu_check(row):
    screens = row["cpu_screen"]
    check(1 <= len(screens) <= TRIES, "CPU screen length")
    end = 0
    for i, (a, b) in enumerate(screens, 1):
        check(end <= a["at"] <= b["at"]-SECOND and b["at"] <= row["calibration"][0],
              "CPU screen clock")
        end = b["at"]
        busy = max(design.background(a, b))
        check(busy > QUIET or i == len(screens), "continued after quiet screen")
    check(busy <= QUIET or len(screens) == TRIES, "short CPU screen")
    a, b = row["cpu"]
    check(a["throttled"] == b["throttled"], "CPU throttling")
    return dict(screen_seconds=len(screens), quiet_start=busy <= QUIET,
                cpu_pct=design.background(a, b))


def retry(events, fill):
    """First SQL guard response after trim, before cutoff and any intervening grant."""
    if not fill["step"]:
        return None
    end = fill["step"][3]
    for at, done, _, reply in events[fill["decision"][1]:]:
        if done >= fill["deadline"]:
            break
        if at >= end and reply[1] == SQL and reply[0] in ("wait", "admit"):
            return dict(granted=reply[0] == "admit", pending=reply[2] if reply[0] == "wait" else None,
                        short_mib=(AMOUNTS[SQL]-reply[3])/MIB if reply[0] == "wait" else 0,
                        ms=(done-end)/1000)
        if reply[0] == "admit":
            break
    return None


def drift(events, fill):
    """Last two uncontested pre-decision refusals on the same published file."""
    if not fill["step"]:
        return None
    at, count, _, _ = fill["decision"]
    points = []
    for begin, end, _, reply in reversed(events[:count]):
        if begin < fill["opened"] or at-end > patience.FRESH or reply[0] == "admit":
            break
        if reply[:2] != ["wait", SQL]:
            continue
        if reply[2]:
            break
        points.append((end, AMOUNTS[SQL]-reply[3]))
        if len(points) == 2:
            (later, second), (earlier, first) = points
            if not 0 < first <= CAP:
                return None
            return dict(first=first, second=second, interval_us=later-earlier)
    return None


def replay_pairs(rows):
    pairs = [p["release"]["drift"] for t in rows for p in t["pulses"] if p["release"]["drift"]]
    result = {}
    for arm, pad in [(a, 0) for a in ARMS] + [("page", k*1024) for k in (64, 256, 1024, 4096, 16384)]:
        sizes = [min(CAP, choose(arm, pair["first"])+pad) for pair in pairs]
        misses = [p["second"]-n for p, n in zip(pairs, sizes) if p["second"] > n]
        key = arm if not pad else f"page_plus_{pad//1024}_kib"
        result[key] = dict(fit=len(pairs)-len(misses), trim_mib=sum(sizes)/MIB,
                           residual_kib=distribution(v/1024 for v in misses))
    return dict(n=len(pairs), interval_ms=distribution(p["interval_us"]/1000 for p in pairs),
                policies=result)


def reason(events, fill):
    """Classify the opportunity before applying any of the three policies."""
    if not fill["step"]:
        return "late"
    _, count, gap, _ = fill["decision"]
    if gap is not None:
        return "covered" if gap <= CAP else "over_cap"
    for _, _, _, reply in reversed(events[:count]):
        if reply[0] != "yield":
            return "pending" if reply[2] else "no_recent_refusal"
    return "no_recent_refusal"


def trial(row, policy, condition, cooperative=True):
    sizes, target, arm = condition
    check(row["release_policy"] == arm, "arm order")
    t = baseline.trial(row, policy, (sizes, target, 0), cooperative)
    first = row["moves"][0]["deadline"]-LEAD
    t.update(release_policy=arm, before_step_sql=sum(j[-1] < first for j in row["jobs"][SQL]),
             before_step_mib=sum(j[2][0][0] for j in row["jobs"][patience.WORKER] if j[-1] < first),
             **cpu_check(row))
    events = row["events"]
    with patch.object(prior, "verify_step", lambda f, d, a: verify_step(events, f, d, a)):
        for p, fill, drop in zip(t["pulses"], row["moves"][::2], row["moves"][1::2], strict=True):
            r = prior.measure(row, fill, drop, arm)
            gap, amount = fill["decision"][2:] if fill["step"] else (None, 0)
            r.update(gap_mib=gap/MIB if gap is not None else None, trim_mib=amount/MIB,
                     coverable=gap is not None and 0 < gap <= CAP, retry=retry(events, fill),
                     drift=drift(events, fill), reason=reason(events, fill))
            p["release"] = r
    return t


def summarize(rows):
    s = prior.summary(rows)
    records = [p["release"] for t in rows for p in t["pulses"]]
    fit = [r for r in records if r["coverable"]]
    retries = [r["retry"] for r in fit if r["retry"]]
    return dict(**s, quiet_starts=sum(t["quiet_start"] for t in rows),
                trimmed=sum(r["trim_mib"] > 0 for r in records),
                trim_mib=fsum(r["trim_mib"] for r in records),
                covered=outcomes(fit),
                by_reason={k: outcomes([r for r in records if r["reason"] == k])
                           for k in ("late", "pending", "no_recent_refusal", "over_cap", "covered")},
                retries=len(retries), immediate=sum(r["granted"] for r in retries),
                remaining_mib=distribution(r["short_mib"] for r in retries if not r["granted"]))


def groups(rows):
    return {arm: summarize([t for t in rows if t["release_policy"] == arm]) for arm in ARMS}


def balanced(block, size=3):
    busy = [t["competing_pct"] for t in block]
    return (len(busy) == size and all(t["quiet_start"] for t in block)
            and max(busy) <= QUIET and max(busy)-min(busy) <= SPREAD)


def quiet_pairs(blocks):
    """Exploratory pairwise check, keeping the original block and CPU thresholds."""
    result = {}
    for arm in ("chunk", "page"):
        selected = [(i, b) for i, (_, _, b) in enumerate(blocks, 1)
                    if balanced([b[arm], b["fixed"]], 2)]
        result[arm] = dict(blocks=[i for i, _ in selected])
        for name in (arm, "fixed"):
            rows = [b[name] for _, b in selected]
            if rows:
                rs = [p["release"] for t in rows for p in t["pulses"]]
                result[arm][name] = dict(**outcomes(rs), **baseline.totals(rows),
                                         trim_mib=fsum(r["trim_mib"] for r in rs))
    return result


def comparison(blocks):
    metrics = baseline.sizing.metrics

    def measured(t):
        values = [p["release"] for p in t["pulses"]]
        times = [r["delay_ms"] for r in values]
        return dict(**metrics(t), before_step_sql=t["before_step_sql"],
                    trim_mib=fsum(r["trim_mib"] for r in values),
                    answered=sum(r["answered"] for r in values),
                    delay_ms=fsum(times)/4 if None not in times else None)

    with patch.object(baseline.sizing, "metrics", measured):
        return {f"{a}_vs_{b}": baseline.compare(blocks, a, b)
                for a, b in (("chunk", "fixed"), ("page", "fixed"), ("page", "chunk"))}


def report(folder):
    with patch.object(prior, "HERE", HERE), patch.object(prior, "plan", plan), \
            patch.object(prior, "trial", trial), patch.object(design, "MASKS", MASKS), \
            patch.object(replay_writer, "MASKS", MASKS):
        stores = [prior.study(folder, i) for i in (1, 2)]
    a, b = [s["build"] for s in stores]
    check(dict(a, start_utc=b["start_utc"]) == b and a["start_utc"] < b["start_utc"],
          "build or store order")
    blocks, rows, matched = [], [], []
    common = {arm: [] for arm in ARMS}
    for i, store in enumerate(stores, 1):
        ts = store["trials"]
        store["arms"] = groups(ts)
        for j in range(0, len(ts), 3):
            block = ts[j:j+3]
            by_arm = {t["release_policy"]: t for t in block}
            check(set(by_arm) == set(ARMS), "incomplete block")
            blocks.append((i, block[0]["target_mib"], by_arm))
            rows.extend(block)
            if balanced(block):
                matched.extend(block)
            for k in range(4):
                records = {arm: t["pulses"][k]["release"] for arm, t in by_arm.items()}
                if all(r["coverable"] for r in records.values()):
                    for arm, r in records.items():
                        common[arm].append(r)
    return dict(stores=stores, arms=groups(rows), paired=comparison(blocks),
                matched=groups(matched) if matched else None, balanced_blocks=len(matched)//3,
                quiet_pairs=quiet_pairs(blocks), same_refusals=replay_pairs(rows),
                all_coverable={arm: dict(**outcomes(rs), trim_mib=fsum(r["trim_mib"] for r in rs))
                               for arm, rs in common.items()})


if __name__ == "__main__":
    print(json.dumps(report(Path(sys.argv[1])), indent=2, sort_keys=True))
