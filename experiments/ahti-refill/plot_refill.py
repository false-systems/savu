"""Small multiples of cgroup charge, scratch charge, permits and wait replies."""
import gzip
import json
import math
from pathlib import Path
import sys

from refill import LOAD, MIB, SECOND
from replay_refill import permits
from timeline import INK, SQL, WORKER, LIMIT, line, text

FILE = "#8054a0"


def draw(folder):
    report = json.loads((folder/"report.json").read_text())
    ceiling = report["ceiling_mib"]
    top = 100*math.ceil(max(ceiling,max(r["peak_mib"] for r in report["trials"]))/100)
    print('<svg xmlns="http://www.w3.org/2000/svg" width="1180" height="1070" viewBox="0 0 1180 1070">')
    print('<title>File release and refill while SQL and the mapping worker compete for memory</title>')
    print('<rect width="100%" height="100%" fill="white"/><g font-family="DejaVu Sans,sans-serif">')
    text(32,42,"How quickly do the queues respond to a change in file charge?",25,bold=True)
    text(32,73,"Shading marks the time from the start of each file release to the start of its refill. Each row shows two runs of the same pair.",15)
    for x,label,color,w in ((32,"Cgroup charge",INK,2),(214,"File charge¹",FILE,2),
                            (380,f"{ceiling:,.0f} MiB ceiling",LIMIT,2),(590,"SQL permit",SQL,7),
                            (760,"Worker permit",WORKER,7),(952,"Guard refusal",LIMIT,7)):
        line(x,105,24,0,color,w)
        text(x+34,110,label)
    with gzip.open(folder/"trials.jsonl.gz","rt") as f:
        next(f)
        for i,trial in enumerate(report["trials"]):
            row = json.loads(next(f))
            start = row["start"]
            stop = start+LOAD
            left = 73+575*(i//4)
            base = 269+212*min(i,7-i)
            def x(t):
                return left+485*(t-start)/LOAD
            def y(mib):
                return base-98*mib/top
            text(left,base-118,f'Run {i+1}     {row["kind"].upper()}     {row["policy"].capitalize()}',16,bold=True)
            text(left+485,base-118,f'{trial["sql"]} SQL    {trial["chunks"]} chunks',14,anchor="end")
            for drop,prime in zip(row["moves"][::2],row["moves"][1::2]):
                print(f'<rect x="{x(drop[2]):.2f}" y="{base-98}" width="{x(prime[2])-x(drop[2]):.2f}" height="136" fill="#e5f3f6"/>')
            for tick in (0,5,10,15,20,25,30):
                px = x(start+tick*SECOND)
                line(px,base-98,0,136,"#dbe5e8")
                text(px,base+55,f"{tick}s",12,anchor="middle")
            for tick in (0,500,1000):
                line(left,y(tick),485,0,"#dbe5e8")
                text(left-7,y(tick)+4,tick,11,anchor="end")
            line(left,y(ceiling),485,0,LIMIT,1.4,"5 3")
            # Preserve the peak charge per 50 ms bin. File readings use the same sample.
            bins = {}
            for s in row["trace"]:
                if start<=s[0]<stop:
                    k = (s[0]-start)//50_000
                    if k not in bins or s[1]>bins[k][1]:
                        bins[k] = s
            for color in (INK,FILE):
                path = []
                for t,current,_,files,shmem in bins.values():
                    charge = shmem if row["kind"]=="ram" else files-shmem
                    path.append(f"{x(t):.2f},{y((current if color==INK else charge)/MIB):.2f}")
                print(f'<polyline points="{" ".join(path)}" fill="none" stroke="{color}" stroke-width="1.45"/>')
            grants,waits,_ = permits(row["events"])
            for side,color in enumerate((SQL,WORKER)):
                for a,b in grants[side]:
                    if a<stop:
                        line(x(a),base+10+12*side,x(min(stop,b))-x(a),0,color,7)
            for t,_,_ in waits:
                if t<stop:
                    line(x(t),base+30,0,7,LIMIT,1)
    text(32,1016,"¹ RAM uses shmem. Disk uses file minus shmem. Both counters cover the whole service. The vertical scale is MiB.",14)
    text(32,1043,"Lines show the highest driver charge in each 50 ms interval and the file reading at that point. Permit bars include idle holds.",14)
    print("</g></svg>")


if __name__=="__main__":
    draw(Path(sys.argv[1]))
