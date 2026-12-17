"""Plot the complete measured memory and execution timelines, one panel per burst."""
import gzip
import json
import math
from pathlib import Path
import sys

from cooperation import ARMS, MIB, SWITCH
from replay_coop import WINDOW, report

INK, SQL, WORKER, LIMIT = "#183047", "#3266aa", "#007669", "#ba421e"


def text(x, y, value, size=14, color=INK, bold=False, anchor="start"):
    print(f'<text x="{x}" y="{y}" text-anchor="{anchor}" font-size="{size}" '
          f'font-weight="{700 if bold else 400}" fill="{color}">{value}</text>')


def line(x, y, width, height, color, thickness=1, dash="none"):
    print(f'<path d="M{x:.2f} {y:.2f}l{width:.2f} {height:.2f}" fill="none" stroke="{color}" '
          f'stroke-width="{thickness}" stroke-dasharray="{dash}"/>')


def draw(folder):
    results = report(folder)["trials"]
    with gzip.open(folder/"trials.jsonl.gz","rt") as f:
        rows = list(map(json.loads,f))[:-1]
    duration = 4*math.ceil(max(r["seconds"] for r in results)/4)
    ceiling = max(768, max(t["growth_mib"] for t in results))
    print('<svg xmlns="http://www.w3.org/2000/svg" width="1160" height="890" viewBox="0 0 1160 890">')
    print('<title>Memory growth and activity for all nine Ahti bursts</title>')
    print('<rect width="100%" height="100%" fill="white"/><g font-family="DejaVu Sans,sans-serif">')
    text(32,40,"Can both workers finish within 512 MiB?",26,bold=True)
    text(32,69,"Each panel shows one burst. The worker requests 384 MiB at one second. Each SQL query asks Savu for 224 MiB.",16)
    for x,label,color,width in [(32,"Cgroup growth",INK,2),(238,"512 MiB budget",LIMIT,2),
                                (445,"SQL active",SQL,7),(620,"Worker mapping",WORKER,7)]:
        line(x,97,26,0,color,width)
        text(x+34,102,label)
    line(854,87,0,18,"#667886",2,"3 2")
    text(864,102,"Worker due")
    for col,name in enumerate(("Independent worker","Shared guard","Shared guard + priority")):
        text(64+369*col,146,name,19,bold=True)
    for r,t in zip(rows,results,strict=True):
        x0 = 64+369*ARMS.index(r["arm"])
        y0 = 308+215*(r["block"]-1)
        def x(at):
            return x0+(at-r["start"])*326/(duration*1e6)
        def y(mib):
            return y0-109*mib/ceiling
        delay = f'{t["worker_delay_ms"]/1000:.3f} s' if t["worker_done"] else "timeout"
        text(x0,y0-128,f'Run {r["block"]}     Peak {t["growth_mib"]:.1f} MiB',14,LIMIT if t["crossed"] else INK,True)
        text(x0+326,y0-128,"Delay "+delay,14,anchor="end")
        for tick in range(0,duration+1,4):
            px = x0+tick*326/duration
            line(px,y0,0,-109,"#dfE6EB")
            text(px,y0+52,f"{tick}s",12,anchor="middle")
        line(x0,y0,326,0,"#c6d4df")
        line(x0,y(WINDOW/MIB),326,0,LIMIT,1.5)
        if r["arm"] == ARMS[0]:
            text(x0-8,y0+4,"0",12,anchor="end")
            text(x0-8,y(512)+4,"512",12,LIMIT,anchor="end")
        line(x(r["start"]+SWITCH),y0-109,0,141,"#667886",1.3,"4 3")
        points = " ".join(f"{x(at):.2f},{y((charge-r['window'][1])/MIB):.2f}"
                          for at,charge,*_ in r["trace"])
        print(f'<polyline points="{points}" stroke="{INK}" stroke-width="1.7" fill="none"/>')
        for job in r["jobs"]:
            a,b,_ = job["reply"]
            line(x(a),y0+13,x(b)-x(a),0,SQL,7)
        if r["moves"]:
            load,free = r["moves"]
            line(x(load[1]),y0+26,x(free[2])-x(load[1]),0,WORKER,7)
    text(32,839,"Delay runs from the scheduled request to the start of mapping. The green bar includes allocation, hold and release.")
    text(32,865,"Growth is measured above the starting Linux cgroup charge. Each line ends when both sides finish or the trial drains.")
    print("</g></svg>")


if __name__ == "__main__":
    draw(Path(sys.argv[1]))
