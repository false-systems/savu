"""Show the paired cost and output changes for each matched trial block."""
import json
from math import ceil
from pathlib import Path
import sys

from selective import WAITS
from timeline import INK, LIMIT, SQL, WORKER, line, text

GRAY, GRID = "#48657d", "#dae4ec"
LABELS = {"immediate": "Immediate", "fixed": "Fixed 600 ms", "selective": "Selective"}


def differences(report):
    for i, store in enumerate(report["stores"], 1):
        for j in range(0, len(store["trials"]), 3):
            block = {t["mode"]: t for t in store["trials"][j:j+3]}
            a, b = block["selective"], block["fixed"]

            def delay(t):
                return sum(round(p["signal"]["delay_ms"]*1000)
                           for p in t["pulses"] if p["extra"])/1e6

            yield (i, j//3+1, a["target_mib"], delay(a)-delay(b),
                   a["work_mib"]-b["work_mib"], a["sql"]-b["sql"])


def draw(report):
    print('<svg xmlns="http://www.w3.org/2000/svg" width="1120" height="850" viewBox="0 0 1120 850">')
    print('<title>Selective waiting minus fixed waiting in each matched block</title>')
    print('<rect width="100%" height="100%" fill="white"/><g font-family="DejaVu Sans,sans-serif">')
    text(32, 46, "What changes when the worker waits selectively?", 25, bold=True)
    text(32, 80, "Totals across twelve 30-second trials per policy. SQL response time includes queueing and drain.", 16, GRAY)
    labels = ("Policy", "Wait time", "Extra MiB", "All mapped MiB", "SQL answers", "SQL p95")
    xs = (32, 217, 390, 548, 776, 967)
    for x, label in zip(xs, labels):
        text(x, 124, label, 15, GRAY, True)
    for i, mode in enumerate(WAITS):
        arm = report["arms"][mode]
        row = (LABELS[mode], f'{arm["delay_ms"]/1000:.2f} s', f'{arm["overall"]["bonus_mib"]:,}',
               f'{arm["work_mib"]:,}', f'{arm["sql"]:,}', f'{arm["response_ms"]["p95"]/1000:.2f} s')
        for x, value in zip(xs, row):
            text(x, 159+32*i, value, 16, bold=x == 32)
    line(32, 256, 1056, 0, GRID)
    text(32, 298, "Selective minus fixed waiting in each block", 19, bold=True)
    text(32, 331, "Left of zero means less waiting or less output. Right of zero means more. Each column has its own scale.", 15, GRAY)
    rows = list(differences(report))
    text(32, 377, "Store / block", 14, GRAY, True)
    text(154, 377, "Target", 14, GRAY, True)
    for i, (store, block, target, *_) in enumerate(rows):
        y = 422+30*i
        text(32, y+5, f"{store} / {block}", 14)
        text(154, y+5, f"{target} MiB", 14)
    line(32, 587, 1056, 0, GRID)
    columns = ((378, "Waiting time (s)", LIMIT, 0.5), (663, "Mapped MiB", WORKER, 128),
               (948, "SQL answers", SQL, 5))
    for j, (center, label, color, step) in enumerate(columns, 3):
        scale = max(1, ceil(max(abs(r[j]) for r in rows)/step))*step
        text(center, 377, label, 15, bold=True, anchor="middle")
        for tick in (-1, 0, 1):
            x = center+tick*116
            line(x, 406, 0, 362, GRID if tick else GRAY)
            text(x, 399, f"{tick*scale:g}", 13, GRAY, anchor="middle")
        for i, row in enumerate(rows):
            x, y = center+row[j]*116/scale, 422+i*30
            line(center, y, x-center, 0, color, 3)
            print(f'<circle cx="{x:.2f}" cy="{y}" r="5" fill="{color if row[j] else GRAY}"/>')
    text(32, 812, "Wait time sums the delays to extra requests. A shorter wait can change the timing of later grants in either queue.", 15, GRAY)
    print("</g></svg>")


if __name__ == "__main__":
    draw(json.loads((Path(sys.argv[1]) / "report.json").read_text()))
