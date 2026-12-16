"""Offline checks and paired estimates for the release interval experiment."""
import json
from pathlib import Path
from statistics import median
import sys

from measure import ARMS, DELAYS, FIELDS, ORDER, SCHEDULE, calibrate, local, path_for, work
from study import EXPECTED, PROFILE, REV


def visibility(event, samples):
    start, end = event["start_ns"], event["end_ns"]
    active = [s for s in samples if start <= s["start_ns"] and s["end_ns"] <= end]
    peak, baseline = event["peak"], event["baseline"]
    high = max((s["current"] for s in active), default=None)
    if high is not None and high > peak:
        raise ValueError("sample exceeds the kernel peak for its window")
    gap = None if high is None else peak-high
    rise = peak-baseline
    return dict(mode="fixed" if event["fixed"] else event["mode"], repeat=event["repeat"],
                peak=peak, rise=rise, sampled=high, gap=gap, count=len(active),
                within_5pct=gap is not None and gap*20 <= peak,
                within_1pct=gap is not None and gap*100 <= peak,
                rise_hit=(high is not None and 5*(high-baseline) >= 4*rise)
                         if rise >= 8*local.MIB else None,
                two_collections=any(s["collecting"] >= 2 for s in active),
                cpu_us=event["after_us"]-event["before_us"], elapsed_ns=end-start)


def replay(record, block, delay, build, previous_end):
    r = record
    if (r["server"] != build["server"] or r["client"] != build["client"]
            or r["block"] != block or r["delay"] != delay or r["limit"] != 1 << 30 or r["swap"]
            or r["sampler_threads"] != int(bool(delay)) or r["trace"] is not bool(delay)
            or not r["ready"] or r["distinct_ids"] != 77824 or not 0 <= r["host_busy_pct"] <= 100
            or any(r["memory_events"][k] for k in ("max", "oom", "oom_kill"))
            or not previous_end < r["start_ns"] < r["end_ns"]):
        raise ValueError("server, order or outcome")
    cpu = r["end_us"]-r["start_us"]
    if (cpu <= 0 or not 0 <= r["sampler_ns"] <= cpu*1000 or bool(r["sampler_ns"]) != bool(delay)
            or tuple(r["fields"]) != FIELDS or bool(r["samples"]) != bool(delay)):
        raise ValueError("invalid sampler state")
    samples = [dict(zip(FIELDS, s, strict=True)) for s in r["samples"]]
    periods = []
    for i, sample in enumerate(samples):
        if (not r["start_ns"] <= sample["start_ns"] <= sample["end_ns"] <= r["end_ns"]
                or sample["current"] <= 0 or not 0 <= sample["slots"] <= 4):
            raise ValueError("invalid sample")
        if i:
            if sample["start_ns"] - samples[i-1]["end_ns"] < delay*1_000_000:
                raise ValueError("short sampler delay")
            periods.append((sample["start_ns"]-samples[i-1]["start_ns"])/1e6)
    windows = []
    rows, last, last_us, lifetime = 65536, r["start_ns"], r["start_us"], 0
    for (fixed, repeat, mode), e in zip(SCHEDULE, r["events"], strict=True):
        after = rows + (work.INCREMENT if mode == "ingest" else 0)
        if ((e["fixed"],e["repeat"],e["mode"]) != (fixed,repeat,mode)
                or e["rows"] != rows or e["after"] != after
                or len(e["results"]) != (2 if mode == "double" else 1)
                or not all(rows <= v <= after for v in e["results"])
                or not last < e["start_ns"] < e["end_ns"] < r["end_ns"]
                or not last_us <= e["before_us"] < e["after_us"] <= r["end_us"]
                or not 0 < e["baseline"] <= e["peak"] <= e["lifetime"] or e["lifetime"] < lifetime):
            raise ValueError(f"window {repeat} {mode}")
        if mode == "slow" and (e["delivered"] != 32768 or
                               not e["start_ns"] < e["pause_ns"] < e["resume_ns"] < e["end_ns"]):
            raise ValueError("paused reader")
        windows.append(visibility(e, samples))
        rows, last, last_us, lifetime = after, e["end_ns"], e["after_us"], e["lifetime"]
    if not any(w["peak"] < e["lifetime"] for w,e in zip(windows,r["events"],strict=True)):
        raise ValueError("no per-window reset observed")
    return dict(block=block, delay=delay, cpu_s=cpu/1e6, sampler_s=r["sampler_ns"]/1e9,
                client_s=sum(w["elapsed_ns"] for w in windows)/1e9,
                window_cpu_s=sum(w["cpu_us"] for w in windows)/1e6,
                series_s=(r["end_ns"]-r["start_ns"])/1e9, host_busy_pct=r["host_busy_pct"],
                samples=len(samples), period_ms=median(periods) if periods else None, windows=windows)


def counts(windows):
    gaps = [w["gap"] for w in windows if w["gap"] is not None]
    return dict(n=len(windows), empty=len(windows)-len(gaps),
                captured=sum(w["within_5pct"] for w in windows),
                within_1pct=sum(w["within_1pct"] for w in windows),
                exact=gaps.count(0), max_gap_mb=max(gaps)/1e6 if gaps else None,
                rises=sum(w["rise_hit"] is not None for w in windows),
                rises_captured=sum(w["rise_hit"] is True for w in windows))


def summarize(runs):
    totals = {}
    for delay in ARMS:
        group = [r for r in runs if r["delay"] == delay]
        windows = [w for r in group for w in r["windows"]]
        m = {k:sum(r[k] for r in group) for k in ("cpu_s","window_cpu_s","sampler_s","client_s","series_s")}
        if delay:
            m["period_ms"] = median(r["period_ms"] for r in group)
            m["visibility"] = counts(windows)
            m["by_mode"] = {mode:counts([w for w in windows if w["mode"] == mode])
                            for mode in (*work.PHASES, "fixed")}
            m["pairs_with_two_collections"] = sum(w["two_collections"] for w in windows
                                                  if w["mode"] in ("double", "fixed"))
        totals[delay] = m
    for delay, m in totals.items():
        m["above_off_pct"] = 100*(m["cpu_s"]/totals[0]["cpu_s"]-1)
        m["saved_vs_5_s"] = totals[5]["cpu_s"]-m["cpu_s"]
        m["window_above_off_pct"] = 100*(m["window_cpu_s"]/totals[0]["window_cpu_s"]-1)
        m["block_cpu_delta_s"] = [base["cpu_s"]-trial["cpu_s"] for base,trial in zip(
            (r for r in runs if r["delay"] == 5), (r for r in runs if r["delay"] == delay), strict=True)]
    return totals


def report(root):
    build = json.loads((root/"build.json").read_text())
    if (build["revision"] != REV or build["profile"] != PROFILE or build["markers"] != EXPECTED["probes"]
            or tuple(build["delays_ms"]) != DELAYS):
        raise ValueError("wrong release build")
    calibrate.check(json.loads((root/"calibration.json").read_text()))
    last_end = 0
    runs = []
    for block, order in enumerate(ORDER, 1):
        for delay in order:
            record = json.loads(path_for(root, block, delay).read_text())
            runs.append(replay(record, block, delay, build, last_end))
            last_end = record["end_ns"]
    return dict(summary=summarize(runs), runs=runs)


if __name__ == "__main__":
    print(json.dumps(report(Path(sys.argv[1])), indent=2))
