"""One row per server, in launch order, with independent zero-based scales."""
from pathlib import Path
import json
import sys

runs = json.loads(Path(sys.argv[1]).read_text())["runs"]
styles = {"plain": ("Plain", "#14665f"), "counter": ("Counters", "#5944ab"),
          "savu": ("Counters + sampler", "#b74716")}
columns = [("cpu_ms", "Server CPU (s)", 1000), ("total_ms", "Client time (s)", 1000),
           ("peak_mb", "Peak memory (MB)", 1)]


def label(x, y, text, size=14, bold=False):
    weight = 650 if bold else 400
    print(f'<text x="{x}" y="{y}" font-weight="{weight}" font-size="{size}">{text}</text>')


print('<svg xmlns="http://www.w3.org/2000/svg" width="1000" height="494" viewBox="0 0 1000 494">')
print('<title>Ahti with and without counters and sampling in three blocks</title>')
print('<rect width="100%" height="100%" fill="white"/>')
print('<g font-family="system-ui,sans-serif" fill="#192c40">')
label(24, 35, "Ahti   /   15 client windows per server", 23, True)
label(24, 61, "Each block runs all three configurations on fresh stores. Rows follow launch order.")
label(24, 100, "Block", 14, True)
label(93, 100, "Configuration", 14, True)
for i, (_, title, _) in enumerate(columns):
    label(270+i*241, 100, title, 14, True)
for i, run in enumerate(runs):
    y = 131 + i*34 + (i//3)*12
    if i % 3 == 0:
        print(f'<path d="M24 {y-20} H976" stroke="#cad6df"/>')
        label(39, y+6, run["block"], 15, True)
    name, color = styles[run["arm"]]
    label(93, y+6, name)
    for j, (key, _, unit) in enumerate(columns):
        x = 270+j*241
        width = 156 * run[key]/max(r[key] for r in runs)
        print(f'<rect x="{x}" y="{y-9}" width="{width:.2f}" height="19" rx="2" fill="{color}"/>')
        label(round(x+width+8, 2), y+6, f"{run[key]/unit:.1f}")
label(24, 473, "Times sum the workload windows. The kernel peak includes startup and seeding. Each column starts at zero.", 13)
print('</g></svg>')
