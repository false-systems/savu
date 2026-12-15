"""Exploratory checks after observing a late normal release."""
import json
from pathlib import Path
from statistics import median

from execution_phases import trajectory
from release_repeat import separation

rows = json.loads(Path(__file__).with_name("report.json").read_text())
for n in (447, 448):
    cases = [r for r in rows if r["batches"] == n]
    pairs = [sorted([a, b], key=lambda r: r["hold"])
             for a, b in zip(cases[::2], cases[1::2], strict=True)]
    print(n, "batches")
    for a, b in pairs:
        assert not a["hold"] and b["hold"]
        assert all(a[k] == b[k] for k in ("repeat", "arm", "first"))
    print("Different later classes", sum(a["timing"] != b["timing"] for a, b in pairs))
    for label in ("delayed", "split"):
        changes = [b["peak224"] - a["peak224"] for a, b in pairs if a["timing"] == label]
        print("Peak change in bytes at 224 by normal class", label, sorted(changes))
    clean = [(a, b) for a, b in pairs if a["dropped_before"] and b["encoded_before"]]
    print("Excluded", [(a["id"], b["id"]) for a, b in pairs if (a, b) not in clean])
    for group in zip(*clean):
        curve = trajectory(group, "L", n)
        print("Hold", group[0]["hold"], "first persistent gap", curve and curve["first_stable"],
              "gap at 224 in bytes", separation(group, "peak224")["gap"])
    print("Median paired change in bytes after exclusions",
          {k: median(b[k]-a[k] for a, b in clean) for k in ("current224", "peak224", "held_peak")})
