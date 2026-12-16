"""Replay the adaptive trial. The kernel window peak is the independent reference."""
import json
from pathlib import Path
from statistics import median
import sys

from adaptive_build import EXPECTED, HERE, PROFILE, REV, digest
from drive import ARMS, FIELDS, GAPS, MODES, ORDER, POOL_MIB, SEEDS, calibrate, local, path_for, schedule, stress_schedule
from analyze import counts, visibility


def check_trace(record, admissions=42):
    arm = record["arm"]
    samples = [dict(zip(FIELDS, s, strict=True)) for s in record["samples"]]
    if bool(samples) != (arm != "off") or tuple(record["fields"]) != FIELDS:
        raise ValueError("unexpected trace")
    previous = None
    for s in samples:
        if (s["limit"] != POOL_MIB*local.MIB or not 0 <= s["pool"] <= s["limit"]
                or not 0 <= s["slots"] <= 4 or s["current"] <= 0 or s["start_ns"] > s["end_ns"]):
            raise ValueError("invalid sampler record")
        if previous is not None:
            gap_ns = s["start_ns"] - previous["end_ns"]
            admitted = s["admissions"] - previous["admissions"]
            if gap_ns < 0 or admitted < 0 or previous["next"] != s["wait"]:
                raise ValueError("trace order or transition")
            pressure = s["pool"]*2 >= s["limit"] or s["current"] >= 768*local.MIB
            active = admitted or s["slots"] or s["collecting"] or s["appends"]
            expected = 5 if pressure else 10 if active else 50
            if arm == "adaptive":
                if s["next"] != expected:
                    raise ValueError("adaptive policy decision")
            elif s["next"] != int(arm) or s["wait"] != int(arm) or gap_ns < int(arm)*1_000_000:
                raise ValueError("fixed sampler decision")
        previous = s
    if samples:
        if samples[0]["end_ns"] >= record["start_ns"] or samples[-1]["start_ns"] <= record["end_ns"]:
            raise ValueError("trace does not bracket the series")
        if samples[-1]["admissions"]-samples[0]["admissions"] != admissions:
            raise ValueError("unexpected admission count")
    return samples


def window(e, expected, rows, samples):
    mode = expected["mode"]
    n = {"pair":2, "burst":3, "write":0, "hold":0}.get(mode, 1)
    if (any(e[k] != value for k,value in expected.items()) or e["rows"] != rows
            or len(e["results"]) != n or not all(rows <= v <= rows+e["append"] for v in e["results"])):
        raise ValueError(f"{mode}: wrong schedule or query result")
    if mode in ("reader", "pressure", "hold"):
        if (e["delivered"] != [e["payloads"]]*expected.get("readers", 3 if mode=="pressure" else 1)
                or not e["start_ns"] < e["pause_ns"] < e["resume_ns"] < e["end_ns"]
                or e["resume_ns"]-e["pause_ns"] < e["pause_ms"]*1_000_000):
            raise ValueError("incomplete or mistimed response")
    w = visibility(e, samples)
    active = [s for s in samples if e["start_ns"] <= s["start_ns"] and s["end_ns"] <= e["end_ns"]]
    w.update(profile=e["profile"], max_pool=max((s["pool"] for s in active),default=0),
             max_slots=max((s["slots"] for s in active),default=0),
             first_ms=(active[0]["start_ns"]-e["start_ns"])/1e6 if active else None,
             fast_samples=sum(s["wait"] == 5 for s in active))
    return w


def replay(record, block, arm, build, previous_end, stress=False):
    r = record
    enabled = arm != "off"
    cpu = r["end_us"]-r["start_us"]
    if (r["server"] != build["server"] or r["client"] != build["client"]
            or r["block"] != block or r["arm"] != arm or r["limit"] != 1 << 30 or r["swap"]
            or r["pool_mib"] != POOL_MIB or r["sampler_threads"] != int(enabled)
            or r["trace"] is not enabled or not r["ready"] or not 0 <= r["host_busy_pct"] <= 100
            or any(r["memory_events"][k] for k in ("max", "oom", "oom_kill"))
            or not previous_end < r["start_ns"] < r["end_ns"] or not 0 <= r["sampler_ns"] <= cpu*1000
            or bool(r["sampler_ns"]) != enabled):
        raise ValueError("server, order or outcome")
    samples = check_trace(r, 18 if stress else 42)
    windows = []
    rows = 65536 if stress else SEEDS[block-1]
    last, last_us, lifetime = r["start_ns"], r["start_us"], 0
    plan = stress_schedule(block) if stress else schedule(block)
    for expected, e in zip(plan, r["events"], strict=True):
        if (not last < e["start_ns"] < e["end_ns"] <= r["end_ns"]
                or e["start_ns"] - last < expected["gap_ms"]*1_000_000
                or not last_us <= e["before_us"] < e["after_us"] <= r["end_us"]
                or not 0 < e["baseline"] <= e["peak"] <= e["lifetime"] or e["lifetime"] < lifetime):
            raise ValueError("window endpoints or peak")
        windows.append(window(e, expected, rows, samples))
        rows += e["append"]
        last, last_us, lifetime = e["end_ns"], e["after_us"], e["lifetime"]
    if rows != r["final_rows"] or rows != r["distinct_ids"]:
        raise ValueError("unexpected final records")
    if not any(e["peak"] < e["lifetime"] for e in r["events"]):
        raise ValueError("no per-window reset observed")
    measured = [s for s in samples if r["start_ns"] <= s["start_ns"] and s["end_ns"] <= r["end_ns"]]
    early = sum(s["wait"] == 50 and s["admissions"] > p["admissions"]
                and s["start_ns"]-p["end_ns"] < 50_000_000 for p,s in zip(measured, measured[1:]))
    return dict(block=block, arm=arm, rows=rows, cpu_s=cpu/1e6, sampler_s=r["sampler_ns"]/1e9,
                client_s=sum(w["elapsed_ns"] for w in windows)/1e9,
                window_cpu_s=sum(w["cpu_us"] for w in windows)/1e6,
                series_s=(r["end_ns"]-r["start_ns"])/1e9, host_busy_pct=r["host_busy_pct"],
                waits={ms:sum(s["wait"] == ms for s in measured) for ms in (5,10,25,50)},
                early_wakes=early, windows=windows)


def summarize(runs):
    totals = {}
    for arm in ARMS:
        group = [r for r in runs if r["arm"] == arm]
        windows = [w for r in group for w in r["windows"]]
        m = {k:sum(r[k] for r in group) for k in
             ("cpu_s","window_cpu_s","sampler_s","client_s","series_s","early_wakes")}
        m["waits"] = {ms:sum(r["waits"][ms] for r in group) for ms in (5,10,25,50)}
        m["median_ms"] = {mode:median(w["elapsed_ns"] for w in windows if w["mode"] == mode)/1e6
                          for mode in MODES}
        if arm != "off":
            m["visibility"] = counts(windows)
            m["by_mode"] = {mode:counts([w for w in windows if w["mode"] == mode]) for mode in MODES}
            m["by_profile"] = {p:counts([w for w in windows if w["profile"] == p]) for p in GAPS}
            held = [w for w in windows if w["mode"] == "pressure"]
            m["high_pool"] = sum(w["max_pool"] >= POOL_MIB*local.MIB//2 for w in held)
            m["fast_pressure"] = sum(w["fast_samples"] > 0 for w in held)
        totals[arm] = m
    for arm, m in totals.items():
        m["above_off_pct"] = 100*(m["cpu_s"]/totals["off"]["cpu_s"]-1)
        m["saved_vs_10_pct"] = 100*(1-m["cpu_s"]/totals["10"]["cpu_s"])
        m["block_cpu_delta_s"] = [base["cpu_s"]-trial["cpu_s"] for base,trial in zip(
            (r for r in runs if r["arm"] == "10"), (r for r in runs if r["arm"] == arm), strict=True)]
    return totals


def report(root):
    build = json.loads((root/"build.json").read_text())
    if (build["revision"] != REV or build["profile"] != PROFILE or build["markers"] != EXPECTED["probes"]
            or build["policy"] != digest(HERE/"policy.rs")):
        raise ValueError("wrong release build")
    calibrate.check(json.loads((root/"calibration.json").read_text()))
    last_end = 0
    runs = []
    for block, order in enumerate(ORDER, 1):
        for arm in order:
            record = json.loads(path_for(root, block, arm).read_text())
            runs.append(replay(record, block, arm, build, last_end))
            last_end = record["end_ns"]
    return dict(summary=summarize(runs), runs=runs)


if __name__ == "__main__":
    print(json.dumps(report(Path(sys.argv[1])), indent=2))
