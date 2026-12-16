"""Show measured sampler work and peak coverage for each wait setting."""
from pathlib import Path
import json
import sys

report = json.loads(Path(sys.argv[1]).read_text())
data = report["summary"]
blocks = len({r["block"] for r in report["runs"]})
cost = "#5944ab"
hit = "#006b62"
low = "#df9834"
empty = "#b13e27"


def label(x, y, text, size=14, bold=False, anchor="start"):
    weight = 650 if bold else 400
    print(f'<text x="{x}" y="{y}" text-anchor="{anchor}" font-weight="{weight}" font-size="{size}">{text}</text>')


def bar(x, y, width, color, height=20):
    print(f'<rect x="{x:.2f}" y="{y}" width="{width:.2f}" height="{height}" fill="{color}"/>')


print('<svg xmlns="http://www.w3.org/2000/svg" width="1000" height="482" viewBox="0 0 1000 482">')
print('<title>Ahti release sampler CPU and peak visibility by requested delay</title>')
print('<rect width="100%" height="100%" fill="white"/>')
print('<g font-family="system-ui,sans-serif" fill="#192c40">')
label(24, 35, "Ahti   /   Sampling cost and peak visibility", 23, True)
label(24, 63, "Each setting ran 90 requests or request groups across six fresh servers. CPU includes the gaps between windows.")
label(24, 116, "Wait", 15, True)
label(119, 116, "Sampler CPU seconds per server", 15, True)
label(496, 116, "Windows by peak coverage", 15, True)
for x, color, text in [(496,hit,"Within 5%"),(635,low,"Below 95%"),(790,empty,"No sample")]:
    bar(x, 132, 13, color, 13)
    label(x+20, 144, text, 13)
max_cost = max(r["sampler_s"] for r in data.values())
for i, (delay, result) in enumerate((k,v) for k,v in data.items() if k != "0"):
    y = 172 + i*50
    label(24, y+15, delay+" ms", 15, True)
    bar(119, y, 250, "#eeebfa")
    bar(119, y, 250*result["sampler_s"]/max_cost, cost)
    label(382, y+15, f'{result["sampler_s"]/blocks:.3f} s')
    v = result["visibility"]
    counts = [v["captured"], v["n"]-v["captured"]-v["empty"], v["empty"]]
    x = 496
    for value, color in zip(counts, [hit, low, empty], strict=True):
        width = 342*value/v["n"]
        bar(x, y, width, color)
        x += width
    label(857, y+15, "  /  ".join(map(str,counts)), 14, True)
label(24, 432, "Counts at right follow the legend. Coverage compares the highest complete sample with the Linux peak for that window.", 13)
label(24, 457, "The wait begins after each read. Actual start-to-start intervals are longer.", 13)
print('</g></svg>')
