"""One scale per column shared by both workload panels."""
import json
from pathlib import Path
import sys


def label(x, y, text, size=15, weight=400, anchor="start", color="#21354c"):
    print(f'<text x="{x}" y="{y}" text-anchor="{anchor}" fill="{color}" '
          f'font-weight="{weight}" font-size="{size}">{text}</text>')


def draw(result):
    panels = result["panels"]
    arms = [("one", "One slot"), ("two", "Two slots"), ("original", "Physical guard"),
            ("credit", "Guard + credit"), ("logical", "Guard + pool"), ("reuse", "Guard + both")]
    specs = [("success", "Correct / 96", 96, 0), ("qps", "Correct / sec", None, 2),
             ("idle_pct", "Idle wait (%)", 100, 1), ("p95_wait_ms", "Queue p95 (ms)", None, 0)]
    print('<svg xmlns="http://www.w3.org/2000/svg" width="1110" height="740" viewBox="0 0 1110 740">')
    print('<title>Verified Ahti answers, throughput, idle wait and queue delay by policy</title>')
    print('<rect width="100%" height="100%" fill="white"/>')
    print('<g font-family="DejaVu Sans,sans-serif">')
    label(26, 40, "Can Ahti admit the next query sooner?", 25, 700)
    label(26, 68, "Each row covers six bursts of 16 requests. Rates include waits and failed requests. Lower is better for both delay columns.")
    for panel, (mix, heading) in enumerate([("heavy", "Heavy only"), ("mixed", "Heavy and small")]):
        y = 113+panel*288
        print(f'<rect x="16" y="{y-25}" width="1078" height="38" rx="4" fill="#eaf0f6"/>')
        label(26, y, heading, 16, 700)
        for i, (arm, name) in enumerate(arms):
            label(26, y+45+i*38, name, 15, 700 if arm == "reuse" else 400)
        for j, (key, title, fixed, digits) in enumerate(specs):
            x = 216+j*220
            limit = fixed or max(r[key] for p in panels.values() for r in p["arms"].values()) or 1
            label(x, y, title, 15, 700)
            for i, (arm, _) in enumerate(arms):
                v = panels[mix]["arms"][arm][key]
                line = y+45+i*38
                color = "#006c63" if arm == "reuse" else "#466889"
                if key == "success" and v < 96:
                    color = "#b74b21"
                print(f'<rect x="{x}" y="{line-11}" width="132" height="11" fill="#e7edf3"/>')
                print(f'<rect x="{x}" y="{line-11}" width="{132*v/limit:.2f}" height="11" fill="{color}"/>')
                label(x+196, line, f"{v:,.{digits}f}", 14, 700, "end", color)
    label(26, 684, "Orange marks policies with a failed query. Idle wait measures time after a deferral with no query in flight.", 14)
    label(26, 710, "Credit reduces the physical estimate when idle. The pool check also accounts for requests that Ahti has yet to start.", 14)
    print("</g></svg>")


if __name__ == "__main__":
    draw(json.loads(Path(sys.argv[1]).read_text()))
