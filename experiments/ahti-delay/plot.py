"""Render median levels and every paired peak difference without dependencies."""
import json
import math
from pathlib import Path
import sys


def label(x, y, text, size=14, weight=400, anchor="start"):
    print(f'<text x="{x}" y="{y}" text-anchor="{anchor}" font-weight="{weight}" font-size="{size}">{text}</text>')


def line(x, y, x2, y2, color="#dce4ec", width=1):
    print(f'<line x1="{x}" y1="{y}" x2="{x2}" y2="{y2}" stroke="{color}" stroke-width="{width}"/>')


def plot(report):
    delays = sorted(map(int, report["by_delay"]))
    rows = report["pairs"]
    ceiling = math.ceil(max(r["second_peak"] for r in rows)/100)*100
    span = math.ceil(max(abs(r["peak_delta"]) for r in rows)/25)*25 or 25
    print('<svg xmlns="http://www.w3.org/2000/svg" width="1040" height="494" viewBox="0 0 1040 494">')
    print('<title>Anonymous memory of the Ahti server during paired distinct counts</title>')
    print('<rect width="100%" height="100%" fill="white"/>')
    print('<g font-family="system-ui,sans-serif" fill="#192c40">')
    label(26,35,"Ahti   /   How much memory does the second query need?",22,650)
    label(26,61,"Six pairs per delay at one million rows. Each query ended at the 256 MiB query pool limit.")
    label(26,105,"Delay",15,650)
    label(112,105,"Second query, median levels (MiB)",16,650)
    label(607,105,"Second peak minus first peak (MiB)",16,650)
    for i in range(6):
        x = 112+76*i
        line(x,148,x,423)
        label(x,137,f"{ceiling*i/5:g}",13,400,"middle")
    for i in range(-2,3):
        x = 779+80*i
        line(x,148,x,423,"#72869a" if not i else "#dce4ec",2 if not i else 1)
        label(x,137,f"{span*i/2:g}",13,400,"middle")
    label(1016,137,"Median",13,650,"end")
    for i, d in enumerate(delays):
        y = 172+46*i
        label(27,y+5,f"{d} s",15,650)
        stats = report["by_delay"][str(d)]["medians"]
        x = 112+380*stats["before_second"]/ceiling
        end = 112+380*stats["second_peak"]/ceiling
        line(112,y,x,y,"#23657d",16)
        line(x,y,end,y,"#e6994e",16)
        label(end+9,y+5,f'{stats["second_peak"]:.0f}',14,650)
        line(619,y,939,y,"#edf1f5")
        for r in rows:
            if r["delay"] == d:
                delta = r["peak_delta"]
                dx, dy = 779+160*delta/span, y+(r["block"]-3.5)*5
                print(f'<circle cx="{dx:.2f}" cy="{dy}" r="4" fill="#23657d"><title>'
                      f'Block {r["block"]}, {delta:+.1f} MiB</title></circle>')
        label(1016,y+5,f'{stats["peak_delta"]:+.1f}',14,650,"end")
    line(26,453,49,453,"#23657d",13)
    label(58,458,"At start",13)
    line(135,453,158,453,"#e6994e",13)
    label(167,458,"From median start to median sampled peak",13)
    label(607,458,"Each dot is one pair. Positive means a higher second peak.",13)
    print("</g></svg>")


if __name__ == "__main__":
    plot(json.loads(Path(sys.argv[1]).read_text()))
