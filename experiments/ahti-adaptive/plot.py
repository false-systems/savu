"""Show misses by workload, including windows with no sample."""
from pathlib import Path
import json
import sys

summary = json.loads(Path(sys.argv[1]).read_text())["summary"]
arms = ("5", "10", "adaptive", "25", "50")
labels = {"count":"Row count", "distinct":"Distinct count", "pair":"Staggered pair",
          "burst":"Three counts", "reader":"Paused reader + count",
          "ingest":"Append + count", "write":"Append alone", "pressure":"Three paused readers"}


def label(x, y, text, size=14, bold=False, anchor="start", color="#192c40"):
    print(f'<text x="{x}" y="{y}" text-anchor="{anchor}" fill="{color}" '
          f'font-size="{size}" font-weight="{650 if bold else 400}">{text}</text>')


print('<svg xmlns="http://www.w3.org/2000/svg" width="960" height="596" viewBox="0 0 960 596">')
print('<title>Ahti memory peak misses by workload and sampling policy</title>')
print('<rect width="100%" height="100%" fill="white"/>')
print('<g font-family="system-ui,sans-serif">')
label(24, 34, "Ahti   /   Missed peaks by workload", 23, True)
label(24, 60, "Each cell counts misses in 18 windows. A miss means no complete reading or a reading below 95% of the kernel peak.")
for j, arm in enumerate(arms):
    x = 278+146*j
    name = "Adaptive" if arm == "adaptive" else arm+" ms"
    label(x, 101, name, 16, True, "middle")
    for n, (key, caption) in enumerate(labels.items()):
        y = 110+n*40
        if not j:
            label(23, y+23, caption)
        stats = summary[arm]["by_mode"][key]
        misses = stats["n"]-stats["captured"]
        color = "#d9efe8" if not misses else "#ffe9ca" if misses < 4 else "#f9c2a6" if misses < 9 else "#a6371f"
        print(f'<rect x="{x-70}" y="{y}" width="140" height="35" rx="3" fill="{color}"/>')
        label(x, y+23, misses, 16, True, "middle", "#ffffff" if misses >= 9 else "#192c40")
    totals = summary[arm]
    visibility = totals["visibility"]
    for k, (name, value) in enumerate([
        ("Misses / 144", visibility["n"]-visibility["captured"]),
        ("Of which empty", visibility["empty"]),
        ("Sampler CPU (s)", f'{totals["sampler_s"]:.2f}'),
        ("Server CPU (s)", f'{totals["cpu_s"]:.2f}')]):
        y = 458+28*k
        if not j:
            label(23, y, name, 14, k==0)
        label(x, y, value, 15, k==0, "middle")
label(24, 578, "CPU totals cover six servers per policy. The sampler thread is included in server CPU. The off control is in the report.", 13)
print('</g></svg>')
