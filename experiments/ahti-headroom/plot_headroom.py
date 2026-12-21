"""Plot the time available before truncation and the overlap during release."""
import json
from pathlib import Path
import sys

from headroom import STUDIES
from timeline import INK, SQL, WORKER, line, text

GRID, GRAY = "#dce5eb", "#48657d"


def point(x, y, color, size=4):
    print(f'<circle cx="{x:.2f}" cy="{y:.2f}" r="{size}" fill="{color}" fill-opacity=".72"/>')


def draw(report):
    rows = report["stalls"]
    first = [p for p in rows if p["turns"]["4"]["room_mib"] < 96]
    late = [p for p in rows if p["turns"]["2"]["room_mib"] < 96]
    print('<svg xmlns="http://www.w3.org/2000/svg" width="1160" height="750" viewBox="0 0 1160 750">')
    print('<title>SQL admission before and during scratch file truncation</title>')
    print('<rect width="100%" height="100%" fill="white"/><g font-family="DejaVu Sans,sans-serif">')
    text(32, 46, "When can a 224 MiB SQL request start?", 26, bold=True)
    text(32, 82, f'First observations with 64 to below 96 MiB available across {len(STUDIES)} Ahti studies. Each dot represents one refill.', 16, GRAY)
    text(32, 139, "Before truncation", 19, bold=True)
    text(616, 139, "During truncation", 19, bold=True)
    text(32, 172, f"Observe from file confirmation ({len(first)} stalls)", 15)
    text(616, 172, f"Observe from the final two seconds ({len(late)} stalls)", 15)
    point(42, 209, GRAY, 5)
    text(56, 214, "Still waiting at truncation", 14)
    point(273, 209, WORKER, 5)
    text(287, 214, "SQL admitted earlier", 14)
    point(625, 209, SQL, 5)
    text(639, 214, "Scratch charge after first occupied SQL slot", 14)
    text(82, 260, "Available memory at first observation (MiB)", 14, GRAY)
    text(673, 260, "Scratch memory still charged (MiB)", 14, GRAY)

    def axes(left, xmax, ymax, ymin, ticks, label):
        def x(v):
            return left+430*v/xmax

        def y(v):
            return 536-250*(v-ymin)/(ymax-ymin)
        for v in ticks:
            line(left, y(v), 430, 0, GRID)
            text(left-12, y(v)+5, str(v), 13, GRAY, anchor="end")
        for i in range(5):
            v = i*xmax/4
            text(x(v), 560, f"{v:g}", 13, GRAY, anchor="middle")
        text(left+215, 593, label, 14, anchor="middle")
        return x, y

    x, y = axes(82, 4, 96, 64, (64, 72, 80, 88, 96), "Time to scheduled truncation (s)")
    line(x(2), 286, 0, 250, GRAY, dash="5 5")
    for p in sorted(first, key=lambda p: p["recovery"]["phase"] == "before"):
        t = p["turns"]["4"]
        color = WORKER if p["recovery"]["phase"] == "before" else GRAY
        point(x(t["remaining_ms"]/1000), y(t["room_mib"]), color)

    x, y = axes(673, 480, 600, 0, (0, 150, 300, 450, 600), "Time from occupied slot to truncation return (ms)")
    for p in late:
        r = p["recovery"]
        if "after_slot_shmem_mib" in r:
            point(x(r["slot_lead_ms"]), y(r["after_slot_shmem_mib"]), SQL)

    line(32, 630, 1096, 0, GRID)
    text(32, 670, f"Both panels filter the same {len(rows)} stalls. Moving the first observation changes which ones fall in the 64–96 MiB band.", 15)
    text(32, 706, "The right panel uses the first driver sample after the server probe. Charge is measured above the background shmem level.", 15, GRAY)
    print("</g></svg>")


if __name__ == "__main__":
    draw(json.loads((Path(sys.argv[1]) / "report.json").read_text()))
