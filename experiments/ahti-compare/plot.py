"""Show each service separately in the order that clients issued work."""
import json
from pathlib import Path
import sys

runs = json.loads(Path(sys.argv[1]).read_text())["runs"]
colors = {"plain": "#006d77", "savu": "#b23b13"}
print('<svg xmlns="http://www.w3.org/2000/svg" width="960" height="460" viewBox="0 0 960 460">')
print('<title>Highest sampled memory.current during each client window, MB</title>')
print('<rect width="100%" height="100%" fill="white"/>')
print('<g font-family="system-ui,sans-serif" fill="#192c40" font-size="14">')


def label(x, y, text, anchor="middle", size=14):
    print(f'<text x="{x}" y="{y}" text-anchor="{anchor}" font-size="{size}">{text}</text>')


def line(x, y, end, color, dashed):
    dash = ' stroke-dasharray="6 4"' if dashed else ''
    print(f'<path d="M{x},{y} H{end}" stroke="{color}" stroke-width="2"{dash}/>')


label(26, 34, "Ahti   /   Peak memory.current per window (MB)", "start", 21)
for i, r in enumerate(runs):
    x = 515 + (i % 2)*209
    y = 21 + (i//2)*23
    line(x, y, x+32, colors[r["arm"]], r["block"] == 2)
    name = "Plain" if r["arm"] == "plain" else "With Savu"
    label(x+40, y+5, f'{name}, block {r["block"]}', "start")
top = 100 * (1 + int(max(w["current_mb"] for r in runs for w in r["windows"])//100))
for i, name in enumerate(("Pass 1", "Pass 2", "Pass 3", "Fixed size")):
    left = 60 + i*232
    width = 232 if i < 3 else 174
    if i % 2:
        print(f'<rect x="{left}" y="66" width="{width}" height="344" fill="#eef3f6"/>')
    label(left+width/2, 87, name)
for v in range(0, top+1, 100):
    y = 375 - v*270/top
    line(60, y, 930, "#dee5ea", False)
    label(51, y+5, v, "end")
for i, w in enumerate(runs[0]["windows"]):
    name = dict(single="One", double="Pair", slow="Pause", ingest="Write", fixed="Pair")[w["mode"]]
    label(89+i*58, 399, name)
for r in runs:
    color = colors[r["arm"]]
    points = [(89+i*58, round(375-w["current_mb"]*270/top, 2)) for i,w in enumerate(r["windows"])]
    coords = " ".join(f"{x},{y}" for x,y in points)
    dash = ' stroke-dasharray="6 4"' if r["block"] == 2 else ''
    print(f'<polyline points="{coords}" fill="none" stroke="{color}" stroke-width="2.5"{dash}/>')
    for x,y in points:
        fill = "white" if r["block"] == 2 else color
        print(f'<circle cx="{x}" cy="{y}" r="3" stroke="{color}" stroke-width="2" fill="{fill}"/>')
label(26, 442, "One and Pair count distinct payloads. Pause adds a stalled reader. Write adds concurrent gRPC appends.", "start")
print('</g></svg>')
