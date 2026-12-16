"""Show throughput, successful point latency and host activity across the load."""
import gzip
import json
import math
from pathlib import Path
import sys
from report import TARGETS, latency


def windows(data):
    acks = sorted(row for rows in data["batches"] for row in rows)
    snapshots = data["snapshots"]
    samples = [v for k, v in snapshots.items() if k in ("start", "loaded") or k.startswith("load-")]
    spans = [(a["time_us"], b["time_us"], 100*(1-(b["idle"]-a["idle"])/(b["ticks"]-a["ticks"])))
             for a, b in zip(samples, samples[1:])]
    previous = total = data["before"]
    boundary = ((total//1_000_000)+1)*1_000_000
    left = samples[0]["time_us"]
    for right, _, size, _ in acks:
        total += size
        if total < boundary:
            continue
        busy = sum(max(0, min(b, right)-max(a, left))*pct for a, b, pct in spans)
        times = latency(d for t, d, s in data["mixed"] if left <= t < right and s == 200)
        yield ((total-previous)*1e6/(right-left), times.get("p50_ms"), busy/(right-left))
        previous = total
        left = right
        boundary += 1_000_000


def label(x, y, text, size=14, weight=400, anchor="start"):
    print(f'<text x="{x}" y="{y}" text-anchor="{anchor}" font-weight="{weight}" font-size="{size}">{text}</text>')


def plot(series):
    print('<svg xmlns="http://www.w3.org/2000/svg" width="1000" height="650" viewBox="0 0 1000 650">')
    print('<title>Ahti write speed, point lookup latency during writes and host activity by million rows</title>')
    print('<rect width="100%" height="100%" fill="white"/>')
    print('<g font-family="system-ui,sans-serif" fill="#192c40">')
    label(26, 34, "Ahti   /   Four writers and one point reader", 22, 650)
    label(26, 61, "Each bar covers about one million new rows. Vertical lines mark pauses for the four-reader tests.")
    for i, (heading, color) in enumerate([("Rows acknowledged per second", "#006962"),
                                         ("Median successful lookup during ingestion (ms)", "#af4819"),
                                         ("Host CPU busy (%)", "#45678b")]):
        values = [row[i] for row in series]
        maximum = max(v for v in values if v is not None)
        step = 10**max(0, math.floor(math.log10(maximum))-1)
        ceiling = 100 if i == 2 else math.ceil(maximum/(2*step))*2*step
        top = 108+i*164
        label(26, top-14, heading, 16, 650)
        for k in range(3):
            y = top+56*k
            label(76, y+5, f"{ceiling*(2-k)//2:,}", 13, 400, "end")
            print(f'<path d="M88 {y}h880" stroke="#d7dfe8"/>')
        for n, value in enumerate(values, 1):
            if value is None:
                continue
            h = 112*value/ceiling
            print(f'<rect x="{88+(n-1)*8.8:.1f}" y="{top+112-h:.2f}" width="7.5" height="{h:.2f}" fill="{color}">'
                  f'<title>{n}M · {value:,.1f}</title></rect>')
        for n in (1, 10):
            print(f'<path d="M{88+n*8.8:.1f} {top-3}v118" stroke="#192c40" stroke-dasharray="3 3"/>')
    for n in (1, 10, 25, 50, 75, 100):
        label(88+n*8.8, 574, f"{n}M", 13, 400, "middle")
    label(528, 600, "Cumulative rows acknowledged", 14, 650, "middle")
    label(26, 631, "CPU includes other work on the host. Each interval between CPU samples contributes in proportion to overlap.", 13)
    print("</g></svg>")


if __name__ == "__main__":
    series = []
    for n in TARGETS:
        with gzip.open(Path(sys.argv[1])/f"{n}.json.gz", "rt") as f:
            series.extend(windows(json.load(f)))
    if len(series) != 100:
        raise ValueError("incomplete scale run")
    plot(series)
