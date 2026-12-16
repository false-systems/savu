"""Show the paired differences, including blocks with no qualifying pair."""
import json
from pathlib import Path
import sys

from design import BLOCKS


def label(x, y, text, size=14, weight=400, anchor="start", color="#172e46"):
    print(f'<text x="{x}" y="{y}" text-anchor="{anchor}" font-weight="{weight}" '
          f'font-size="{size}" fill="{color}">{text}</text>')


def draw(result):
    panels = result["panels"]
    print('<svg xmlns="http://www.w3.org/2000/svg" width="1040" height="590" viewBox="0 0 1040 590">')
    print('<title>Size-only FIFO minus reuse-aware Savu by matched CPU-controlled block</title>')
    print('<rect width="100%" height="100%" fill="white"/>')
    print('<g font-family="DejaVu Sans,sans-serif">')
    label(26, 39, "What changes when only query size governs admission?", 23, 700)
    label(26, 68, "Each row subtracts reuse-aware Savu from the size-only queue in the same block. Each burst has 16 requests.")
    specs = [("qps","Answers / sec",2), ("growth_mib","Peak rise (MiB)",1)]
    for j,(mix,title) in enumerate([("heavy","Heavy only"), ("mixed","Heavy and small")]):
        x = 20+506*j
        deltas = panels[mix]["size_minus_reuse"] if mix in panels else []
        pairs = {d["block"]:d for d in deltas}
        print(f'<rect x="{x}" y="90" width="494" height="50" rx="4" fill="#ecf1f6"/>')
        label(x+12,122,title,18,700)
        label(x+12,172,"Block",14,700)
        for block in range(1, BLOCKS+1):
            y = 206+(block-1)*39
            label(x+27, y, block, 14, 600, "middle")
            if block not in pairs:
                label(x+85,y,"No qualifying pair")
        for i,(key,name,digits) in enumerate(specs):
            center = x+146+207*i
            peak = max((abs(d[key]) for p in panels.values() for d in p["size_minus_reuse"]),
                       default=0) or 1
            label(center+20,172,name,14,700,"middle")
            for block,d in pairs.items():
                v = d[key]
                y = 206+(block-1)*39
                print(f'<path d="M{center} {y-20}v30" stroke="#9cabb8" stroke-width="1"/>')
                width = abs(v)*56/peak
                color = "#006c63" if (v>0) == (key=="qps") else "#a14518"
                start = center if v>0 else center-width
                print(f'<rect x="{start:.2f}" y="{y-11}" width="{width:.2f}" height="12" fill="{color}"/>')
                label(center+125,y,f"{v:+.{digits}f}",14,600,"end",color)
    label(26, 526, "Green favors size-only. It means more correct answers per second or a smaller rise in cgroup memory.", 14, 600)
    label(26, 555, "Only pairs meeting the CPU criteria appear here. Each column uses the same scale across both workloads.")
    print("</g></svg>")


if __name__ == "__main__":
    draw(json.loads(Path(sys.argv[1]).read_text()))
