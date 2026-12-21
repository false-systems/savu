"""Show the grant time distribution and total work for each release size."""
import json
from pathlib import Path
import sys

from progressive import LEAD, STEPS
from timeline import INK, SQL, WORKER, line, text

GRAY, GRID = "#48657d", "#dae4ec"
COLORS = (GRAY, SQL, WORKER)
LABELS = ("Keep full file", "Release 64 MiB", "Release 128 MiB")


def draw(report):
    print('<svg xmlns="http://www.w3.org/2000/svg" width="1150" height="798" viewBox="0 0 1150 798">')
    print('<title>First new SQL grant after scheduled partial release</title>')
    print('<rect width="100%" height="100%" fill="white"/><g font-family="DejaVu Sans,sans-serif">')
    text(32, 46, "When does the next SQL request get a grant?", 26, bold=True)
    text(32, 80, "Cumulative count of refills with a new SQL grant. Time starts one second before the usual file cutoff.", 16, GRAY)
    for i, label in enumerate(LABELS):
        x = 70+i*310
        line(x, 123, 32, 0, COLORS[i], 4)
        text(x+44, 128, label, 16, COLORS[i], True)

    def x(ms):
        return 80+990*ms/1500

    def y(n):
        return 468-6*n

    for n in range(0, 49, 8):
        line(80, y(n), 990, 0, GRID)
        text(63, y(n)+5, str(n), 14, GRAY, anchor="end")
    for ms in range(0, 1501, 250):
        text(x(ms), 496, f"{ms:,}", 14, GRAY, anchor="middle")
    cut = x(LEAD/1000)
    line(cut, 176, 0, 292, INK, 1, "5 4")
    text(cut, 163, "Scheduled cutoff", 14, INK, True, "middle")
    text(575, 526, "Elapsed time (ms)", 15, anchor="middle")
    for step, color in zip(STEPS, COLORS):
        delays = [p["release"]["delay_ms"] for store in report["stores"]
                  for t in store["trials"] if t["step_mib"] == step for p in t["pulses"]]
        path = [f"M80 {y(0)}"]
        n = 0
        for ms in sorted(t for t in delays if t is not None and t <= 1500):
            n += 1
            path.append(f"H{x(ms):.2f}V{y(n)}")
        print(f'<path d="{"".join(path)}H1070" stroke="{color}" stroke-width="3" fill="none" opacity=".9"/>')
    line(32, 549, 1086, 0, GRID)
    xs = (32, 253, 424, 598, 775, 979)
    for xx, label in zip(xs, ("Early release", "Ready files", "New grants", "Also finished", "SQL answers", "Mapped MiB")):
        text(xx, 586, label, 15, GRAY, True)
    for i, step in enumerate(STEPS):
        a = report["arms"][str(step)]
        counts = a["all"]
        row = (LABELS[i], *(f'{counts[k]}/{counts["n"]}' for k in ("issued", "early", "answered")),
               f'{a["sql"]:,}', f'{a["work_mib"]:,}')
        for xx, value in zip(xs, row):
            text(xx, 621+i*34, value, 16, COLORS[i] if xx == 32 else INK, xx == 32)
    text(32, 738, "New grants and finishes refer to the first newly admitted SQL job in the final second. All assigned refills count.", 15)
    text(32, 766, "SQL answers and mapped MiB cover the full 30-second loads. Late file publication skips the release command.", 15, GRAY)
    print("</g></svg>")


if __name__ == "__main__":
    draw(json.loads((Path(sys.argv[1]) / "report.json").read_text()))
