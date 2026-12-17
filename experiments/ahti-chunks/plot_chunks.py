"""Render all measured intervals, with server-confirmed overlap counts."""
import gzip
import json
import math
from pathlib import Path
import sys

from chunks import ARMS
from replay_chunks import report
from timeline import INK, SQL, WORKER, LIMIT, line, text

WAIT = "#8795a7"
HELD = "#9cd6c8"
GRID = "#dce4ec"


def draw(rows, trials):
    duration = 4*math.ceil(max(r["seconds"] for r in trials)/4)
    print('<svg xmlns="http://www.w3.org/2000/svg" width="1190" height="1050" viewBox="0 0 1190 1050">')
    print('<title>SQL activity and a competing worker in sixteen Ahti bursts</title>')
    print('<rect width="100%" height="100%" fill="white"/><g font-family="DejaVu Sans,sans-serif">')
    text(28,39,"One large allocation or three smaller ones?",26,bold=True)
    text(28,69,"Each burst has 16 SQL queries, 384 MiB of worker allocations and a 512 MiB growth budget.",16)
    for x,label,color in [(28,"SQL request",SQL),(205,"Worker waiting",WAIT),
                          (405,"Mapping and touching pages",WORKER),(716,"Pages held",HELD)]:
        line(x,101,28,0,color,8)
        text(x+38,106,label)
    for x,label in [(28,"Run"),(86,"Worker"),(955,"Wait (s)"),(1055,"Peak (MiB)"),(1155,"Samples")]:
        text(x,148,label,14,bold=True,anchor="end" if x>900 else "start")
    left,width = 206,638
    for tick in range(0,duration+1,4):
        text(left+tick*width/duration,148,f"{tick}s",13,anchor="middle")
    for section,tag in enumerate(("start","late")):
        top = 168+394*section
        print(f'<rect x="22" y="{top}" width="1140" height="30" fill="#ecf1f6"/>')
        title = "Worker due alongside the first query" if section==0 else "Worker due one second into the SQL burst"
        text(32,top+21,title,15,bold=True)
        for tick in range(0,duration+1,4):
            line(left+tick*width/duration,top+30,0,346,GRID)
        for r,t in zip(rows,trials,strict=True):
            if not r["arm"].startswith(tag):
                continue
            offset, count = ARMS[r["arm"]]
            y = top+57+(r["block"]-1)*86+int(count==3)*38
            if count == 1:
                text(36,y+5,r["block"],15,bold=True)
                line(24,y+60,1138,0,GRID)
            text(86,y+5,"1 × 384" if count==1 else "3 × 128",14,bold=True)
            def bar(a,b,track,color):
                line(left+(a-r["start"])*width/(1e6*duration),y+track,
                     (b-a)*width/(1e6*duration),0,color,8)
            for job in r["jobs"]:
                bar(*job["reply"][:2],-6,SQL)
            ready = r["start"]+offset
            releases = [end for at,end,n,reply in r["events"] if reply[:2]==["released",16]]
            grants = [end for at,end,n,reply in r["events"] if reply[:2]==["admit",16]]
            for (load,free,grant,release) in zip(r["moves"][::2],r["moves"][1::2],grants,releases,strict=True):
                bar(ready,grant,6,WAIT)
                bar(load[1],load[2],6,WORKER)
                bar(load[2],free[1],6,HELD)
                ready = release
            wait = t["worker_grant_wait_ms"]
            text(955,y+5,f"{wait/1000:.3f}" if wait is not None else "timeout",14,anchor="end")
            peak = max(t["growth_mib"],t["probe_growth_mib"])
            text(1055,y+5,f"{peak:.1f}",14,LIMIT if t["crossed"] else INK,anchor="end")
            hits = t["mapping_collect_samples"]
            text(1155,y+5,hits,15,WORKER if hits else WAIT,True,"end")
    text(28,981,"Wait sums all worker permit delays. Peak is the highest sampled growth over the starting cgroup charge.")
    text(28,1009,"Samples count Ahti collection probes entirely inside both an HTTP call and a mapping interval. Holding pages alone does not count.")
    text(28,1034,"Gaps include unmapping and dispatch. All rows use the same time scale.")
    print("</g></svg>")


if __name__ == "__main__":
    folder = Path(sys.argv[1])
    with gzip.open(folder/"trials.jsonl.gz","rt") as f:
        rows = list(map(json.loads,f))[:-1]
    draw(rows,report(folder)["trials"])
