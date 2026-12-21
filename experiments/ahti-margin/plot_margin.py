"""Show all measured peaks and the time course of the highest one."""
import gzip
import json
import math
from pathlib import Path
import sys

from margin import MIB, SECOND, SIZES
from replay_refill import permits
from timeline import INK, SQL, WORKER, LIMIT, line, text

FILE = "#8054a0"
GRID = "#dbe5e8"


def draw(folder):
    report = json.loads((folder/"report.json").read_text())
    ceiling = report["ceiling_mib"]
    pulses = [(p,i,j) for i,t in enumerate(report["trials"]) for j,p in enumerate(t["pulses"])]
    worst,index,slot = max(pulses,key=lambda v:v[0]["peak_mib"])
    top = 100*math.ceil(max(ceiling,worst["peak_mib"])/100)
    low = 100*math.floor(min(p["peak_mib"] for p,_,_ in pulses)/100)
    print('<svg xmlns="http://www.w3.org/2000/svg" width="1160" height="875" viewBox="0 0 1160 875">')
    print('<title>Service peaks during independent memory-backed file writes</title>')
    print('<rect width="100%" height="100%" fill="white"/><g font-family="DejaVu Sans,sans-serif">')
    text(32,42,"How much independent growth can the service absorb?",26,bold=True)
    text(32,74,"Each dot is the highest sampled service charge during one refill and hold. Numbers above the columns count crossings.",15)
    for x,label,col in ((85,"Retry",SQL),(210,"Alternate",WORKER)):
        print(f'<circle cx="{x}" cy="104" r="5" fill="{col}"/>')
        text(x+13,109,label)
    line(370,104,30,0,LIMIT,2,"6 3")
    text(408,109,f"Fixed ceiling {ceiling:,.2f} MiB")
    text(1100,109,"Cgroup charge in MiB",14,anchor="end")
    def y(v):
        return 371-200*(v-low)/(top-low)
    for tick in range(low,top+1,100):
        line(87,y(tick),1010,0,GRID)
        text(77,y(tick)+5,tick,13,anchor="end")
    line(87,y(ceiling),1010,0,LIMIT,2,"6 3")
    for col,size in enumerate(SIZES):
        x = 150+126*col
        group = [v for v in pulses if v[0]["size_mib"]==size]
        crossed = sum(bool(p["first"]) for p,_,_ in group)
        text(x,150,f"{crossed} / {len(group)}",15,LIMIT if crossed else INK,True,"middle")
        text(x,399,f"{size} MiB",14,anchor="middle")
        for k,(p,i,j) in enumerate(group):
            policy = report["trials"][i]["policy"]
            color = SQL if policy=="retry" else WORKER
            px,py = x+17*(k-1.5),y(p["peak_mib"])
            print(f'<circle cx="{px}" cy="{py:.2f}" r="6" fill="{color}" stroke="white">'
                  f'<title>Run {i+1}, {policy}, {p["peak_mib"]:.1f} MiB</title></circle>')
    text(32,452,f'Highest peak     {worst["peak_mib"]:,.1f} MiB during a {worst["size_mib"]} MiB refill in run {index+1}',21,bold=True)
    text(32,481,"Time starts when the writer begins. Shading covers the write and sync. The file stays full until the release at four seconds.",15)
    for x0,label,color,w in ((38,"Cgroup charge",INK,2),(226,"Shared memory",FILE,2),(436,"SQL permit",SQL,7),
                             (602,"Worker permit",WORKER,7),(798,"Refusal",LIMIT,7),(943,"Ceiling",LIMIT,2)):
        line(x0,511,26,0,color,w,"5 3" if label=="Ceiling" else "none")
        text(x0+34,516,label)
    with gzip.open(folder/"trials.jsonl.gz","rt") as f:
        for _ in range(index+1):
            next(f)
        row = json.loads(next(f))
    start,end = row["moves"][2*slot][2:4]
    stop = start+5*SECOND
    def x(t):
        return 88+1010*(t-start)/(5*SECOND)
    def y(v):
        return 729-184*v/top
    print(f'<rect x="88" y="545" width="{x(end)-88:.2f}" height="236" fill="#e5f3f6"/>')
    for tick in range(6):
        px = x(start+tick*SECOND)
        line(px,545,0,236,GRID)
        text(px,806,f"{tick}s",13,anchor="middle")
    for tick in range(0,top+1,250):
        line(88,y(tick),1010,0,GRID)
        text(77,y(tick)+5,tick,13,anchor="end")
    line(88,y(ceiling),1010,0,LIMIT,2,"6 3")
    for key,color in ((1,INK),(4,FILE)):
        path = " ".join(f"{x(s[0]):.2f},{y(s[key]/MIB):.2f}" for s in row["trace"] if start<=s[0]<stop)
        print(f'<polyline points="{path}" fill="none" stroke="{color}" stroke-width="2"/>')
    grants,waiting,_ = permits(row["events"])
    for side,color in enumerate((SQL,WORKER)):
        for a,b in grants[side]:
            if a<stop and b>start:
                line(x(max(a,start)),745+14*side,x(min(stop,b))-x(max(a,start)),0,color,8)
    for t,_,_ in waiting:
        if start<=t<stop:
            line(x(t),770,0,8,LIMIT,1.4)
    text(32,851,"The upper plot uses both samplers. The lower plot shows driver readings and individual permit and refusal events.",14)
    print("</g></svg>")


if __name__=="__main__":
    draw(Path(sys.argv[1]))
