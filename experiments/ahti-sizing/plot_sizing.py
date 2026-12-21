"""Show the separate work, query and tail-latency outcomes per policy."""
import json
from math import ceil
from pathlib import Path
import sys

from sizing import ARMS
from timeline import INK, SQL, WORKER, line, text

GRID = "#dce5eb"
GRAY = "#48657d"
LABELS = ("128 throughout", "64 extra only", "Adaptive extra", "64 throughout")


def draw(report):
    print('<svg xmlns="http://www.w3.org/2000/svg" width="1160" height="775" viewBox="0 0 1160 775">')
    print('<title>Completed mapped bytes, SQL answers and response time for four size policies</title>')
    print('<rect width="100%" height="100%" fill="white"/><g font-family="DejaVu Sans,sans-serif">')
    text(32, 46, "What changes when the mapping gets smaller?", 26, bold=True)
    text(32, 80, "Bars show mean completed work per 30 seconds. The right column shows pooled SQL response time including drain.", 16, GRAY)
    panels = [(report["arms"], "Reclaimable file pages", "12 trials per policy on two stores"),
              (report["fixed"]["arms"], "Fixed resident increments", "3 trials per policy on a separate store")]
    for x, label in ((32, "Mapping size (MiB)"), (232, "Mapped and touched (MiB)"),
                     (594, "SQL answers"), (955, "SQL p95 (s)")):
        text(x, 132, label, 15, bold=True)
    for i, (arms, title, caption) in enumerate(panels):
        top = 162+260*i
        line(32, top, 1096, 0, GRID)
        text(32, top+34, title, 18, bold=True)
        text(330, top+34, caption, 15, GRAY)
        for j, (name, label) in enumerate(zip(ARMS, LABELS)):
            y = top+78+j*43
            s = arms[name]
            text(32, y+5, label, 15)
            for x, key, color, step in ((232, "work_mib", WORKER, 500), (594, "sql", SQL, 10)):
                values = [g[key]/(g["refills"]["n"]/4) for panel, _, _ in panels for g in panel.values()]
                maximum = step*ceil(max(values)/step)
                value = s[key]/(s["refills"]["n"]/4)
                line(x, y, 246, 0, GRID, 17)
                line(x, y, 246*value/maximum, 0, color, 17)
                number = f"{value:,.1f}" if key == "sql" else f"{value:,.0f}"
                text(x+258, y+5, number, 15, color, True)
            text(955, y+5, f'{s["response_ms"]["p95"]/1000:.2f}', 15, INK, True)
    line(32, 673, 1096, 0, GRID)
    text(32, 712, "Extra jobs get one fresh request after the file is confirmed. Adaptive takes 128 MiB if available, otherwise 64 MiB if it fits.", 15)
    text(32, 741, "Each job touches every page and holds it for at least one third of a second. Mapped bytes measure simulated work.", 15, GRAY)
    print("</g></svg>")


if __name__ == "__main__":
    draw(json.loads((Path(sys.argv[1]) / "report.json").read_text()))
