"""Exploratory analysis of the checked runs, separate from the frozen comparison."""
import json
from pathlib import Path
from statistics import median

HERE = Path(__file__).resolve().parent


def release(out, arm):
    small, large = (out["phases"][arm.index(role)]["marks"] for role in "SL")
    encoded, dropped = small[-2:]
    batches = {m["completed"]: m for m in large if m["stage"] == "batch"}
    before, after = batches[223], batches[224]
    return {
        "encoded_bytes": encoded["current"],
        "dropped_bytes": dropped["current"],
        "change_bytes": dropped["current"] - encoded["current"],
        "window_ns": dropped["end_ns"] - encoded["start_ns"],
        "large_completed_before_drop_sample": max(
            k for k, m in batches.items() if m["end_ns"] <= dropped["start_ns"]
        ),
        "large_223_start_minus_drop_end_ns": before["start_ns"] - dropped["end_ns"],
        "large_224_start_minus_drop_end_ns": after["start_ns"] - dropped["end_ns"],
        "large_224_change_bytes": {
            field: after[field] - before[field] for field in ("current", "peak", "engine")
        },
    }


def matched():
    rows = json.loads((HERE / "report.json").read_text())
    pairs = {}
    with (HERE / "observations.jsonl").open() as records:
        next(records)  # Run header
        for row, line in zip(rows, records, strict=True):
            raw = json.loads(line)
            if raw["id"] != row["id"] or row["failures"]:
                raise ValueError("expected checked records in schedule order")
            out = json.loads(raw["stdout"])
            arm = row["arm"]
            key = row["batches"], row["repeat"], arm, row["first"]
            pair = pairs.setdefault(key, {"batches": row["batches"]})
            mode = "traced" if row["traced"] else "quiet"
            pair[mode] = {"id": row["id"], "timing": row["timing"]}
            for role, req in zip(arm, out["rounds"][95]["requests"], strict=True):
                t = req["steps"]["timing"]
                pair[mode][role] = t["collect_end_ns"] - t["collect_start_ns"]
            if row["traced"]:
                pair["release"] = release(out, arm)
    return list(pairs.values())


def summarize(pairs):
    return {
        "different_classes": sum(p["traced"]["timing"] != p["quiet"]["timing"] for p in pairs),
        "median_collect_ns": {
            mode: {role: median(p[mode][role] for p in pairs) for role in "SL"}
            for mode in ("quiet", "traced")
        },
        "median_paired_collect_change_percent": {
            role: round(median(100 * (p["traced"][role] / p["quiet"][role] - 1)
                               for p in pairs), 2)
            for role in "SL"
        },
    }


if __name__ == "__main__":
    pairs = matched()
    summary = {n: summarize([p for p in pairs if p["batches"] == n]) for n in (447, 448)}
    print(json.dumps(dict(summary=summary, pairs=pairs), indent=2))
