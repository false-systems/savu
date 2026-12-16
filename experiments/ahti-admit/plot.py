"""Show all paired trial outcomes on the same scales."""
from pathlib import Path
import json
import math
import sys


def label(x, y, text, size=14, bold=False, anchor="start"):
    print(f'<text x="{x}" y="{y}" text-anchor="{anchor}" font-size="{size}" '
          f'font-weight="{650 if bold else 400}">{text}</text>')


def line(x, y, x2, y2, color="#dce4ec", width=1):
    print(f'<line x1="{x}" y1="{y}" x2="{x2}" y2="{y2}" stroke="{color}" stroke-width="{width}"/>')


def plot(report):
    rows = report["trials"]
    print('<svg xmlns="http://www.w3.org/2000/svg" width="1040" height="492" viewBox="0 0 1040 492">')
    print('<title>Time to dispatch and peak memory growth under three heavy-query policies and a lookup control</title>')
    print('<rect width="100%" height="100%" fill="white"/>')
    print('<g font-family="system-ui,sans-serif" fill="#192c40">')
    label(26,35,"Ahti   /   How much does waiting buy?",22,True)
    label(26,61,"Each dot represents one trial. Read from top to bottom within a row for blocks 1 through 8.")
    panels = [
        ("delay_s", "Time to second dispatch (s)", 0, 5, 20, 167),
        ("peak_growth", "Peak increase in cgroup charge (MiB)", 0, 100, 400, 623),
    ]
    for key, title, low, step, high, left in panels:
        high = max(high, math.ceil(max(t[key] for t in rows)/step)*step)
        def x(value):
            return round(left+294*(value-low)/(high-low), 2)
        label(left,104,title,16,True)
        for value in range(low,high+1,step):
            line(x(value),145,x(value),409)
            label(x(value),135,str(value),13,False,"middle")
        if key == "peak_growth":
            line(x(384),145,x(384),409,"#a64219",2)
        label(left+378,135,"Median",13,True,"end")
        for i, (arm, name) in enumerate([("immediate","Immediate"), ("fixed","Fixed 15 s"),
                                          ("guard","Savu"), ("lookup","Savu lookup")]):
            y = 176+i*66
            if key == "delay_s":
                label(26,y+5,name,15,True)
            line(left,y,left+294,y,"#e6edf2")
            for r in rows:
                if r["arm"] != arm:
                    continue
                color = "#006962" if arm in ("guard", "lookup") else "#406587"
                if r["timeout"]:
                    color = "#a64219"
                print(f'<circle cx="{x(r[key])}" cy="{y+6*(r["block"]-4.5)}" r="3.7" fill="{color}">'
                      f'<title>Block {r["block"]}, {r[key]:.3f}</title></circle>')
            median = report["arms"][arm]["median"][key]
            text = f"{median:.3f}" if key == "delay_s" else f"{median:.1f}"
            label(left+378,y+5,text,15,True,"end")
    label(26,443,"All pairs start with a heavy query. Only the last row follows it with a small lookup.",14)
    label(26,468,"Growth covers both requests and the gap between them. The orange line marks the experimental 384 MiB budget.",14)
    print("</g></svg>")


if __name__ == "__main__":
    plot(json.loads(Path(sys.argv[1]).read_text()))
