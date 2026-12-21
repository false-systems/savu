"""Show the individual stores and the mean of each scheduling and timing combination."""
import json
import math
from pathlib import Path
import sys

from cache_plan import ARMS, LOAD, SECOND, SIZE, MIB
from timeline import INK, SQL, WORKER, LIMIT, line, text


def draw(report):
    rows = [r for b in report["blocks"] for r in b["trials"]]
    cells = report["all_trials"]["cells"]
    print('<svg xmlns="http://www.w3.org/2000/svg" width="1180" height="510" viewBox="0 0 1180 510">')
    print('<title>Scheduling and headroom in four matched Ahti stores</title>')
    print('<rect width="100%" height="100%" fill="white"/><g font-family="DejaVu Sans,sans-serif">')
    text(32,42,"How much work fits under the same 512 MiB growth budget?",25,bold=True)
    text(32,74,f'Each run starts with an empty scratch file. We truncate {SIZE//MIB} MiB before or after the baseline and run both queues for {LOAD//SECOND} seconds.',15)
    for i,(policy,action) in enumerate(ARMS):
        y = 172+72*i
        if i%2==0:
            text(32,y-18,action.upper()+" BASELINE",12,"#4c6578",True)
        text(32,y+7,policy.capitalize(),18,bold=True)
        if i==1:
            line(32,y+32,1110,0,"#c6d4df")
    for j,(key,label,color,step) in enumerate([
            ("headroom_mib","Room at start (MiB)",INK,200), ("sql","SQL answers",SQL,20),
            ("chunks","Worker chunks",WORKER,20), ("shared_pct","Both permits (%)","#724896",20)]):
        x = 200+244*j
        width = 166
        ceiling = 100 if key=="shared_pct" else max(step,step*math.ceil(max(r[key] for r in rows)/step))
        text(x,121,label,16,color,True)
        for t in (0,0.5,1):
            line(x+t*width,140,0,276,"#e0e8ed")
            text(x+t*width,435,f'{ceiling*t:g}',12,"#4c6578",anchor="middle")
        for i,(policy,action) in enumerate(ARMS):
            y = 172+72*i
            value = cells[policy+"_"+action][key]
            line(x,y,width*value/ceiling,0,color,3)
            text(x+231,y+5,f"{value:.1f}",15,color,True,"end")
            for r in rows:
                if (r["policy"],r["action"])!=(policy,action):
                    continue
                px = x+width*r[key]/ceiling
                py = y+(-18,-7,7,18)[r["block"]-1]
                stroke = color if r["controlled"] else LIMIT
                print(f'<circle cx="{px:.2f}" cy="{py}" r="3.7" fill="white" stroke="{stroke}" stroke-width="2">'
                      f'<title>Store {r["block"]}, {label} {r[key]:.2f}</title></circle>')
    text(32,480,"Circles show stores 1 to 4 from top to bottom. Lines and numbers show means.",15)
    flagged = sum(not r["controlled"] for r in rows)
    text(1142,480,f"{flagged} runs outside tolerance (orange)" if flagged else "All runs within tolerance",
         15,LIMIT if flagged else WORKER,True,"end")
    print("</g></svg>")


if __name__=="__main__":
    draw(json.loads(Path(sys.argv[1]).read_text()))
