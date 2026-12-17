"""Show throughput alongside the cost in unfinished work and peak charge."""
import json
from pathlib import Path
import sys

from plan import ARMS, JOBS, SCENARIOS, schedule


def label(x, y, text, size=14, bold=False, anchor="start", color="#1e3348"):
    weight = 700 if bold else 400
    print(f'<text x="{x}" y="{y}" text-anchor="{anchor}" font-weight="{weight}" '
          f'font-size="{size}" fill="{color}">{text}</text>')


def bar(x, y, length, proportion, color):
    print(f'<rect x="{x}" y="{y-10}" width="{length}" height="10" fill="#e1e9ee"/>')
    print(f'<rect x="{x}" y="{y-10}" width="{length*proportion:.2f}" height="10" fill="{color}"/>')


def draw(result):
    panels = result["panels"]
    arms = [v for panel in panels.values() for v in panel.values()]
    maximum = max(768, max(a["max_growth_mib"] for a in arms))
    count = JOBS*max(b for b,_,_ in schedule())
    colors = ("#46658c","#734a8f","#007165")
    print('<svg xmlns="http://www.w3.org/2000/svg" width="1100" height="890" viewBox="0 0 1100 890">')
    print('<title>How background allocations affect Ahti query completion and peak charge</title>')
    print('<rect width="100%" height="100%" fill="white"/>')
    print('<g font-family="DejaVu Sans,sans-serif">')
    label(22,38,"When another worker consumes memory",24,True)
    label(22,66,"Each policy gets three bursts of 16 heavy queries. Admission closes after five seconds per burst.")
    for x,name in [(22,"Worker (MiB)"),(193,"Queue"),(338,f"Correct / {count}"),(552,"Correct / s"),
                   (681,"Peak rise (MiB)"),(945,"Over budget")]:
        label(x,106,name,15,True)
    for i,(case,(initial,new)) in enumerate(SCENARIOS.items()):
        top = 143+111*i
        print(f'<path d="M22 {top-22}h1050" stroke="#cbd7e0"/>')
        label(22,top+15,case.capitalize(),16,True)
        label(22,top+41,str(initial) if new is None else f"{initial} → {new}",16)
        for j,(arm,name) in enumerate(zip(ARMS, ("Size only","Fixed guard","Reuse-aware"))):
            y = top+33*j
            a = panels[case][arm]
            color = colors[j]
            label(193,y,name,14,True,color=color)
            bar(338,y,142,a["correct"]/count,color)
            label(514,y,a["correct"],14,True,"end")
            label(632,y,format(a["rate"],".2f"),14,False,"end")
            bar(681,y,177,a["max_growth_mib"]/maximum,color)
            print(f'<path d="M{681+177*512/maximum:.2f} {y-15}v20" stroke="#bd4813" stroke-width="2"/>')
            label(909,y,format(a["max_growth_mib"],".0f"),14,True,"end")
            label(990,y,f'{a["crossed"]} / 3',14,True,"middle","#a23d12" if a["crossed"] else "#1e3348")
    label(22,811,"Orange ticks mark 512 MiB above the initial cgroup charge. Peak rise includes the background worker and shows the worst burst.")
    label(22,839,"Over budget counts bursts with any sampled crossing. Sudden pressure and recovery begin one second into the burst.")
    label(22,867,"A low peak can reflect deferred work. All policies share a separate 6 GiB kernel limit.")
    print("</g></svg>")


if __name__ == "__main__":
    draw(json.loads(Path(sys.argv[1]).read_text()))
