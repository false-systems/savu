"""One row per observed exception so late completions remain visible."""
import json
from math import ceil
from pathlib import Path
import sys

from backfill import ARMS, SIZES
from timeline import INK, SQL, WORKER, LIMIT, line, text

GRID = "#dce5eb"
GRAY = "#51677b"
COLORS = dict(strict=GRAY, once=SQL, timed=WORKER)
LABELS = dict(strict="Strict alternation", once="Immediate", timed="Timed")


def draw(report):
    records = [(p["size_mib"], t["arm"], p["exception"])
               for store in report["stores"] for t in store["trials"] for p in t["pulses"]
               if p["exception"] and p["exception"]["admitted"]]
    groups = [(size, arm, sorted((c for s, a, c in records if (s, a) == (size, arm)),
                                 key=lambda c: -c["remaining_ms"]))
              for size in SIZES for arm in ARMS[1:]]
    groups = [g for g in groups if g[2]]
    bottom = 422+len(records)*10+len(groups)*38
    height = bottom+90
    print(f'<svg xmlns="http://www.w3.org/2000/svg" width="1120" height="{height}" viewBox="0 0 1120 {height}">')
    print('<title>Quiet endings and the timing of extra mappings relative to file truncation</title>')
    print('<rect width="100%" height="100%" fill="white"/><g font-family="DejaVu Sans,sans-serif">')
    text(32, 44, "Can a smaller job finish while SQL waits?", 26, bold=True)
    text(32, 76, "Each policy ran 12 refills per target. A quiet ending means neither queue completed work in the final two seconds.", 16, GRAY)
    text(32, 122, "Quiet endings per 12 refills", 19, bold=True)
    for i, size in enumerate(SIZES):
        x = 245+i*216
        text(x, 164, f"{size} MiB", 15, bold=True)
        for j, arm in enumerate(ARMS):
            y = 194+j*32
            s = report["arms"][arm]["by_size"][str(size)]
            if i == 0:
                text(33, y+5, LABELS[arm], 15, COLORS[arm], True)
            line(x, y, 150, 0, GRID, 13)
            line(x, y, 150*s["quiet_end"]/s["n"], 0, COLORS[arm], 13)
            text(x+160, y+5, s["quiet_end"], 15, bold=True)
    line(32, 298, 1055, 0, GRID)
    text(32, 338, "Every admitted exception, from request to permit return", 19, bold=True)
    text(32, 365, "Times are relative to truncation start. Orange shows time still holding the mapping permit after truncation began.", 15, GRAY)
    low = -500*ceil(max([2000]+[c["remaining_ms"] for _, _, c in records])/500)
    high = 500*ceil(max([500]+[-c["finish_before_truncate_ms"] for _, _, c in records])/500)

    def x(ms):
        return 245+820*(ms-low)/(high-low)

    for tick in range(low, high+1, 500):
        line(x(tick), 409, 0, bottom-409, GRID if tick else INK, 1 if tick else 2)
        text(x(tick), 401, f"{tick:+} ms" if tick else "Truncate", 13, anchor="middle")
    y = 422
    for size, arm, calls in groups:
        color = COLORS[arm]
        text(32, y+14, f"{size} MiB   {LABELS[arm]}", 14, color, True)
        late = sum(c["finish_before_truncate_ms"] <= 0 for c in calls)
        text(32, y+33, f"{late} of {len(calls)} ran over", 13, GRAY)
        for c in calls:
            a = x(-c["remaining_ms"])
            b = x(-c["finish_before_truncate_ms"])
            line(a, y+7, min(b, x(0))-a, 0, color, 6)
            if b > x(0):
                line(x(0), y+7, b-x(0), 0, LIMIT, 6)
            y += 10
        y += 38
    line(32, bottom+23, 1055, 0, GRID)
    text(32, bottom+56, "Only a fresh guard grant can start a mapping. The timed policy requires at least 750 ms until the scheduled cutoff.", 15, GRAY)
    print("</g></svg>")


if __name__ == "__main__":
    draw(json.loads((Path(sys.argv[1]) / "report.json").read_text()))
