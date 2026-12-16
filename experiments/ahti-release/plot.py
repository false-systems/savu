"""Show variation between matched blocks and changes in summed times."""
import json
from pathlib import Path
import sys

comparisons = json.loads(Path(sys.argv[1]).read_text())["comparisons"]
rows = [
    ("plain_to_allocator", "Allocation counter vs plain"),
    ("allocator_to_probes", "Add collection probes"),
    ("probes_to_savu", "Switch on sampler"),
    ("plain_to_savu", "Full observer vs plain"),
]
metrics = (("cpu_ms", "Server CPU time"), ("total_ms", "Client elapsed time"))
limit = max(1, max(abs(v) for key, _ in rows for metric, _ in metrics
                   for v in comparisons[key][metric]["block_pct"]))


def label(x, y, text, size=15, bold=False, anchor="start"):
    weight = 650 if bold else 400
    print(f'<text x="{x}" y="{y}" text-anchor="{anchor}" font-weight="{weight}" font-size="{size}">{text}</text>')


print('<svg xmlns="http://www.w3.org/2000/svg" width="1000" height="542" viewBox="0 0 1000 542">')
print('<title>Ahti release builds, changes in server CPU and client time by block</title>')
print('<rect width="100%" height="100%" fill="white"/>')
print('<g font-family="system-ui,sans-serif" fill="#192c40">')
label(24, 35, "Ahti release builds   /   Change in time by block", 22, True)
label(24, 61, "Each block runs four fresh servers. The last column compares the sums across all four blocks.", 14)
for i, (metric, heading) in enumerate(metrics):
    top = 100+i*208
    label(24, top, heading, 17, True)
    for j, name in enumerate(("Block 1", "Block 2", "Block 3", "Block 4", "All blocks")):
        label(333+142*j, top, name, 14, True, "middle")
    for n, (key, caption) in enumerate(rows):
        y = top+31+40*n
        r = comparisons[key][metric]
        if n == 3:
            print(f'<rect x="14" y="{y-21}" width="970" height="39" fill="#eff3f7"/>')
        label(24, y+5, caption, 14, n==3)
        for j, value in enumerate([*r["block_pct"], r["total_pct"]]):
            x = 333+142*j
            length = round(value*61/limit, 2)
            color = "#006962" if value < 0 else "#bc4816"
            label(x, y, f"{value:+.1f}%", 14, j==4, "middle")
            print(f'<path d="M{x-61} {y+9}h122" stroke="#d7dfe8" stroke-width="2"/>')
            print(f'<path d="M{x} {y+9}h{length}" stroke="{color}" stroke-width="6"/>')
            print(f'<path d="M{x} {y+4}v10" stroke="#657989"/>')
label(24, 516, "Orange means more time. Green means less time. Each step compares with the preceding configuration.", 14)
print('</g></svg>')
