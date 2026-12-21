"""Plot every pending completion against its scheduled deadline."""
import json
from math import ceil
from pathlib import Path
import sys

from recheck import ARMS
from timeline import INK, WORKER, line, text

GRAY, GRID = "#49657d", "#dce6ee"
LABELS = ("Once", "Once + 256 KiB", "Recheck", "Recheck + 256 KiB")


def draw(report):
    blocks = [b for s in report["stores"] for b in s["blocks"] if b["hold_ms"]]
    maximum = max(w["finish_ms"] for b in blocks for w in b["windows"].values())
    extent = max(1600, 200*ceil((maximum+30)/200))

    def x(ms):
        return 234+735*ms/extent

    print('<svg xmlns="http://www.w3.org/2000/svg" width="1150" height="780" viewBox="0 0 1150 780">')
    print('<title>SQL completion times with and without a new scratch decision</title>')
    print('<rect width="100%" height="100%" fill="white"/><g font-family="DejaVu Sans,sans-serif">')
    text(32, 46, "When did SQL finish after starting with a busy worker?", 25, bold=True)
    text(32, 79, "Each dot shows one SQL permit return. The worker held a 64 MiB permit at the first SQL attempt.", 16, GRAY)
    for j, hold in enumerate((200, 450)):
        top = 143+272*j
        subset = [b for b in blocks if b["hold_ms"] == hold]
        text(32, top, f"Unmap due at {hold} ms", 17, bold=True)
        text(x(1000), top, "Cutoff", 15, bold=True, anchor="middle")
        text(1056, top, "Before cutoff", 15, GRAY, True, "middle")
        for tick in range(0, extent+1, 200 if extent <= 2000 else 400):
            line(x(tick), top+15, 0, 180, GRID)
            text(x(tick), top+220, f"{tick:,}", 13, GRAY, anchor="middle")
        line(x(1000), top+10, 0, 185, INK, 1.5, "5 4")
        for i, arm in enumerate(ARMS):
            y = top+39+i*44
            color = GRAY if i < 2 else WORKER
            text(32, y+5, LABELS[i], 16, color, True)
            line(x(0), y, 735, 0, GRID)
            values = [b["windows"][arm] for b in subset]
            for k, w in enumerate(values):
                cx, cy = x(w["finish_ms"]), y+(k-3.5)*3.6
                fill = color if w["trim_mib"] else "white"
                print(f'<circle cx="{cx:.2f}" cy="{cy:.1f}" r="4.3" fill="{fill}" stroke="{color}" stroke-width="1.7"/>')
            text(1056, y+6, f'{sum(w["finished"] for w in values)}/{len(values)}', 17, color, True, "middle")
    text(600, 676, "Time from the start of the window (ms)", 16, anchor="middle")
    line(32, 696, 1086, 0, GRID)
    text(32, 727, "Solid dots indicate a positive trim. Hollow dots indicate the full file was retained until cutoff.", 15)
    text(32, 754, "One synthetic waiter per window on two Ahti stores. CPU affinity was pinned and competing load varied.", 15, GRAY)
    print("</g></svg>")


if __name__ == "__main__":
    draw(json.loads((Path(sys.argv[1])/"report.json").read_text()))
