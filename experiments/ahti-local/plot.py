"""Generate a timeline of same-service client activity from numeric evidence."""
import csv
import json
from pathlib import Path
import sys


def draw(path):
    with (path / "samples.csv").open() as f:
        samples = [{k: int(v) for k, v in row.items()} for row in csv.DictReader(f)]
    _, *events, _ = map(json.loads, (path / "events.jsonl").read_text().splitlines())
    start, end = samples[0]["start_ns"], samples[-1]["end_ns"]
    ink = "#163250"
    muted = "#4a6175"
    svg = [
        '<svg xmlns="http://www.w3.org/2000/svg" width="1120" height="520" viewBox="0 0 1120 520" role="img">',
        '<title>Three pairs of Ahti queries on 77,824 records</title>',
        '<rect width="1120" height="520" fill="white"/>',
    ]

    def label(x, y, text, size=17, weight=400, color=ink, align="start"):
        svg.append(f'<text x="{x}" y="{y}" text-anchor="{align}" font-family="DejaVu Sans" '
                   f'font-size="{size}" fill="{color}" font-weight="{weight}">{text}</text>')

    def x(t):
        return round(80 + 1000*(t-start)/(end-start), 2)

    def y(v):
        return round(420 - v/1e6*0.55, 2)

    label(32, 41, "Ahti memory during three pairs of SQL queries", 27, 700)
    label(32, 75, "77,824 synthetic records on one local server. Memory in decimal MB.", 17, 400, muted)
    for i, event in enumerate(events, 1):
        a, b = x(event["start_ns"]), x(event["end_ns"])
        svg.append(f'<rect x="{a}" y="132" width="{b-a:.2f}" height="288" fill="#ecf1f5"/>')
        label((a+b)/2, 156, f"Pair {i}", 14, 700, muted, "middle")
    for tick in range(0, 501, 100):
        v = y(tick*1e6)
        svg.append(f'<path d="M80 {v}H1080" stroke="#cfdae2"/>')
        label(68, v+5, tick, 14, 400, muted, "end")
    for t in range(int((end-start)/1e9)+1):
        label(x(start+1e9*t), 442, f"{t}s", 14, 400, muted, "middle")
    for offset, field, title, color in [
        (35, "current", "Linux cgroup charge", "#154978"),
        (312, "resident", "jemalloc resident", "#118477"),
        (570, "allocated", "jemalloc allocated", "#9953a0"),
        (846, "pool", "DataFusion reserved", "#cb510b"),
    ]:
        svg.append(f'<path d="M{offset} 108h22" stroke="{color}" stroke-width="4"/>')
        label(offset+31, 114, title, 16, 700)
        points = " ".join(f'{x(s["start_ns"])},{y(s[field])}' for s in samples)
        svg.append(f'<polyline points="{points}" fill="none" stroke="{color}" stroke-width="2.2"/>')
    label(32, 481, "Shading marks the two-client request windows. Small count checks run between pairs.", 16, 400, muted)
    label(32, 504, "The measurements overlap and cannot be added. Samples are sequential.", 16, 400, muted)
    return "\n".join(svg+["</svg>"]) + "\n"


if __name__ == "__main__":
    print(draw(Path(sys.argv[1])), end="")
