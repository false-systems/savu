"""Show the workload tradeoff and CPU competition for every matched block."""
import json
from pathlib import Path
import sys

from deficit import ARMS, QUIET, SPREAD
from timeline import INK, SQL, WORKER, line, text

LABELS = ("Fixed 128 MiB", "64 MiB chunks", "4 KiB pages")
MUTED, GRID = "#48657d", "#dae4ec"
COLORS = (MUTED, SQL, WORKER)


def draw(report):
    print('<svg xmlns="http://www.w3.org/2000/svg" width="1150" height="750" viewBox="0 0 1150 750">')
    print('<title>Scratch released, SQL completions and CPU competition</title>')
    print('<rect width="100%" height="100%" fill="white"/><g font-family="DejaVu Sans,sans-serif">')
    text(32, 46, "How much scratch did each policy release?", 26, bold=True)
    text(32, 79, "All 48 refills per policy count. An early answer requires both a new SQL grant and completion in the final second.", 16, MUTED)
    for x, label in ((32, "Policy"), (215, "Scratch released"), (535, "Early answers"),
                     (827, "All SQL answers"), (1000, "Mapped MiB")):
        text(x, 132, label, 15, MUTED, True)
    for i, arm in enumerate(ARMS):
        a = report["arms"][arm]
        y = 177+i*53
        color = COLORS[i]
        text(32, y, LABELS[i], 17, color, True)
        for x, value, maximum, label in ((215, a["trim_mib"], 6144, f'{a["trim_mib"]:,.1f} MiB'),
                                         (535, a["all"]["answered"], 48, f'{a["all"]["answered"]}/48')):
            line(x, y-6, 181, 0, GRID, 15)
            line(x, y-6, 181*value/maximum, 0, color, 15)
            text(x+194, y, label, 15)
        text(960, y, f'{a["sql"]:,}', 17, anchor="end")
        text(1105, y, f'{a["work_mib"]:,}', 17, anchor="end")
    line(32, 320, 1086, 0, GRID)
    text(32, 363, "How closely did the CPU conditions match?", 22, bold=True)
    text(32, 395, "Competing CPU use in the busiest monitored group during each 30-second load. Darker cells indicate more contention.", 15, MUTED)
    for store, s in enumerate(report["stores"]):
        left = 210+store*470
        text(left, 443, f"Store {store+1}", 16, bold=True)
        for i in range(6):
            x = left+i*73
            text(x+34, 477, f"Block {i+1}", 13, MUTED, anchor="middle")
            for t in s["trials"][3*i:3*i+3]:
                j = ARMS.index(t["release_policy"])
                y = 491+j*44
                if not store and not i:
                    text(32, y+26, LABELS[j], 16, COLORS[j], True)
                pct = t["competing_pct"]
                alpha = min(.92, .05+pct/100)
                print(f'<rect x="{x}" y="{y}" width="68" height="40" fill="{INK}" fill-opacity="{alpha:.3f}"/>')
                text(x+34, y+26, f"{pct:.1f}%", 14, "white" if alpha >= .55 else INK, anchor="middle")
    text(32, 667, f'{report["balanced_blocks"]} of 12 blocks met all CPU matching criteria.', 17, bold=True)
    text(32, 702, f"Each trial must start quiet and stay at or below {QUIET}% average competition. The three averages can span at most {SPREAD} points.", 15, MUTED)
    print("</g></svg>")


if __name__ == "__main__":
    draw(json.loads((Path(sys.argv[1])/"report.json").read_text()))
