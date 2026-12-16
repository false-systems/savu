"""Show useful throughput, completion, tail delay and sampled charge together."""
import json
from pathlib import Path
import sys


def label(x, y, text, size=14, weight=400, anchor="start"):
    print(f'<text x="{x}" y="{y}" text-anchor="{anchor}" font-weight="{weight}" font-size="{size}">{text}</text>')


def draw(result):
    arms = result["arms"]
    print('<svg xmlns="http://www.w3.org/2000/svg" width="1060" height="445" viewBox="0 0 1060 445">')
    print('<title>Verified answers, successful requests, queue delay and peak charge by dispatch policy</title>')
    print('<rect width="100%" height="100%" fill="white"/>')
    print('<g font-family="system-ui,sans-serif" fill="#192c40">')
    label(26,35,"Ahti   /   Four clients sharing the same query pool",22,650)
    label(26,61,"Each policy received 128 requests in eight bursts. Throughput counts only correct answers and includes queue time.")
    specs = [("success","Correct answers",128,0), ("qps","Answers / second",None,2),
             ("p95_wait_ms","Queue p95 (ms)",None,1), ("median_growth_mib","Peak growth (MiB)",None,1)]
    for j,(key,title,limit,decimals) in enumerate(specs):
        x = 186+j*218
        limit = limit or max(r[key] for r in arms.values()) or 1
        label(x,106,title,15,650)
        for i,(arm,name) in enumerate([("direct","Immediate"),("one","One slot"),
                                       ("two","Two slots"),("savu","Savu FIFO")]):
            y = 154+i*59
            if j == 0:
                label(26,y,name,16,650)
            value = arms[arm][key]
            color = "#006962" if arm=="savu" else "#41678c"
            print(f'<rect x="{x}" y="{y-11}" width="125" height="12" fill="#e7eef4"/>')
            print(f'<rect x="{x}" y="{y-11}" width="{125*value/limit:.2f}" height="12" fill="{color}"/>')
            label(x+190,y,f"{value:,.{decimals}f}",14,650,"end")
            if key=="median_growth_mib" and limit>=512:
                print(f'<path d="M{x+125*512/limit:.2f} {y-16}v22" stroke="#ad481d" stroke-width="2"/>')
    label(26,387,"Queue delay runs from arrival to dispatch. Peak growth is the median of each burst’s largest sampled rise in cgroup charge.",14)
    label(26,413,"The orange marker shows the 512 MiB experimental growth budget. The kernel limit stayed at 6 GiB.",14)
    print("</g></svg>")


if __name__ == "__main__":
    draw(json.loads(Path(sys.argv[1]).read_text()))
