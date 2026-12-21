"""Generate the comparison directly from the verified replay."""
import json
from pathlib import Path
import sys

from allowance import EXTRAS
from timeline import INK, LIMIT, SQL, WORKER, line, text

GRID = "#dce5eb"
MUTED = "#496078"
POLICIES = (("retry", SQL), ("alternate", WORKER))


def draw(report):
    print('<svg xmlns="http://www.w3.org/2000/svg" width="1120" height="700" viewBox="0 0 1120 700">')
    print('<title>File completion, peak service charge and growth beyond the chunk</title>')
    print('<rect width="100%" height="100%" fill="white"/><g font-family="DejaVu Sans,sans-serif">')
    text(35, 44, "Leaving room inside a fixed service ceiling", 26, bold=True)
    text(35, 74, "Each allowance gets the same 32 refill targets. The two schedulers split them evenly.", 16, MUTED)
    text(35, 127, "Full refills by the deadline", 18, bold=True)
    text(593, 127, "Highest sampled service charge (MiB)", 18, bold=True)
    for x, label, color in [(35, "Retry", SQL), (145, "Alternating turns", WORKER),
                            (593, "Observed peak", INK), (765, "Working limit", MUTED)]:
        line(x, 158, 19, 0, color, 3 if x == 765 else 10)
        text(x+28, 163, label, 14)
    line(936, 158, 22, 0, LIMIT, 2, "4 3")
    text(965, 163, "Fixed ceiling", 14)
    ceiling = report["ceiling_mib"]
    arms = [report["arms"][str(e)] for e in EXTRAS]
    peaks = [a["ranges"]["peak_mib"]["maximum"] for a in arms]
    low = min(920, int(min(peaks)//10)*10)
    high = max(965, int(max(peaks)//10+1)*10)

    def axis(v):
        return 600+396*(v-low)/(high-low)

    for tick in range(low, high+1, 10):
        line(axis(tick), 195, 0, 213, GRID)
        text(axis(tick), 430, tick, 13, MUTED, anchor="middle")
    line(axis(ceiling), 195, 0, 213, LIMIT, 2, "5 3")
    text(axis(ceiling), 188, f"{ceiling:g}", 13, LIMIT, True, "middle")
    for i, (extra, arm, peak) in enumerate(zip(EXTRAS, arms, peaks)):
        y = 217+55*i
        text(35, y+5, f"+{extra} MiB", 15, bold=True)
        for j, (name, color) in enumerate(POLICIES):
            stats = arm["by_policy"][name]
            count, n = stats["by_deadline"], stats["n"]
            top = y+19*j-9
            line(125, top, 340, 0, GRID, 12)
            line(125, top, 340*count/n, 0, color, 12)
            text(477, top+5, f"{count}/{n}", 14, color, True)
        line(axis(low), y, axis(peak)-axis(low), 0, INK, 7)
        line(axis(arm["working_mib"]), y-13, 0, 26, MUTED, 3)
        text(1010, y+5, f"{peak:.2f}", 15, bold=True)
    line(35, 456, 1050, 0, GRID)
    g = report["growth"]["alone"]
    n = g["extra_kib"]["n"]
    text(35, 495, f"How often did memory grow faster than the file?   {g['above_mib']['0']} of {n} appends", 19, bold=True)
    text(35, 523, "Only appends with no overlapping SQL or mapping permit. Each value subtracts 64 MiB from the change in service charge.", 15, MUTED)
    values = [c["extra_kib"] for t in report["trials"] for p in t["pulses"]
              for c in p["changes"] if not c["overlap"]]
    groups = [("Below zero", g["negative"]), ("Zero", g["equal"]),
              ("1–255 KiB", sum(0 < v < 256 for v in values)), ("256 KiB", g["plus_256_kib"]),
              ("Over 256 KiB", sum(v > 256 for v in values))]
    for j, (label, count) in enumerate(groups):
        x = 35+214*j
        text(x, 569, label, 15, bold=True)
        line(x, 591, 182, 0, GRID, 13)
        line(x, 591, 182*count/max(n, 1), 0, MUTED if j < 2 else WORKER, 13)
        text(x, 625, f"{count} appends", 14)
    text(35, 672, "The service counters can change between reads. No sampled peak establishes a hard bound.", 15, MUTED)
    print("</g></svg>")


if __name__ == "__main__":
    draw(json.loads((Path(sys.argv[1]) / "report.json").read_text()))
