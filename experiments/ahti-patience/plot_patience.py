"""Show which initially small signals converted and how much work finished."""
import json
from pathlib import Path
import sys

from patience import WAITS
from timeline import INK, LIMIT, SQL, WORKER, line, text

GRID, GRAY = "#dce5eb", "#48657d"


def mark(x, y, outcome):
    if outcome == 128:
        print(f'<circle cx="{x:.2f}" cy="{y:.2f}" r="6" fill="{WORKER}" stroke="white"/>')
    elif outcome == 64:
        print(f'<rect x="{x-5:.2f}" y="{y-5:.2f}" width="10" height="10" fill="{SQL}" stroke="white"/>')
    else:
        line(x-5, y-5, 10, 10, LIMIT, 2)
        line(x-5, y+5, 10, -10, LIMIT, 2)


def draw(report):
    print('<svg xmlns="http://www.w3.org/2000/svg" width="1120" height="754" viewBox="0 0 1120 754">')
    print('<title>First available memory and time until a fresh mapping request</title>')
    print('<rect width="100%" height="100%" fill="white"/><g font-family="DejaVu Sans,sans-serif">')
    text(32, 46, "When does waiting buy a larger mapping?", 26, bold=True)
    text(32, 80, "Each mark starts with enough room for 64 MiB only. Color and shape show the size finished before truncation.", 16, GRAY)
    mark(43, 116, 128)
    text(58, 121, "128 MiB", 15)
    mark(162, 116, 64)
    text(177, 121, "64 MiB", 15)
    mark(277, 116, 0)
    text(292, 121, "No finish", 15)
    text(505, 121, "Vertical axis shows elapsed time to the request (ms).", 15, GRAY)

    for i, wait in enumerate(WAITS[1:]):
        left = 96+537*i
        points = [p for store in report["stores"] for t in store["trials"] if t["wait_ms"] == wait
                  for p in t["pulses"] if p["signal"] and p["signal"]["room_mib"] < 128]
        text(left, 166, f"{wait} ms policy  ·  {len(points)} opportunities", 17, bold=True)
        for ms in (0, 300, 600, 900, 1200):
            y = 427-ms/5
            line(left, y, 422, 0, GRID)
            text(left-14, y+5, str(ms), 13, GRAY, anchor="end")
        for room in range(64, 129, 16):
            x = left+(room-64)*422/64
            if room == 96:
                line(x, 187, 0, 240, GRAY, dash="4 5")
            text(x, 452, str(room), 13, GRAY, anchor="middle")
        text(left+211, 480, "Room at first opportunity (MiB)", 15, anchor="middle")
        for p in points:
            signal, extra = p["signal"], p["extra"]
            if extra is None:
                continue
            finished = extra["admitted"] and extra["finish_before_truncate_ms"] > 0
            mark(left+(signal["room_mib"]-64)*422/64, 427-signal["delay_ms"]/5,
                 extra["mib"] if finished else 0)

    line(32, 510, 1056, 0, GRID)
    text(32, 546, "All refills and trials, including those without an opportunity", 18, bold=True)
    columns = (32, 206, 406, 611, 803, 953)
    labels = ("Wait policy", "Extra MiB", "All refill MiB", "All load MiB", "SQL answers", "SQL p95")
    for x, label in zip(columns, labels):
        text(x, 582, label, 15, GRAY, True)
    for i, wait in enumerate(WAITS):
        arm = report["arms"][str(wait)]
        p = arm["overall"]
        values = (f"{wait} ms", f'{p["bonus_mib"]:,}', f'{p["work_mib"]:,}', f'{arm["work_mib"]:,}',
                  f'{arm["sql"]:,}', f'{arm["response_ms"]["p95"]/1000:.2f} s')
        for x, value in zip(columns, values):
            text(x, 615+33*i, value, 16, bold=x == 32)
    text(32, 724, "MiB count completed mapping sizes. Each policy ran for 12 × 30 seconds. SQL p95 includes queueing and drain.", 15, GRAY)
    print("</g></svg>")


if __name__ == "__main__":
    draw(json.loads((Path(sys.argv[1]) / "report.json").read_text()))
