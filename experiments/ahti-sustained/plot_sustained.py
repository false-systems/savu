"""One common scale per row. Each pair of bars covers thirty seconds."""
import json
import math
from pathlib import Path
import sys

from sustained import POLICIES
sys.path.insert(0,str(Path(__file__).resolve().parents[1]/"ahti-coop"))
from timeline import INK, LIMIT, SQL, WORKER, line, text

FAINT = "#dae4ec"
GREY = "#5b7083"
WIDTH = 309
HEIGHT = 134
SIDES = ("sql","worker")
COLORS = (SQL,WORKER)


def frame(x,y,limit,lower=0):
    for i in range(3):
        at = y-HEIGHT*i/2
        line(x,at,WIDTH,0,FAINT)
        text(x-8,at+4,f"{lower+(limit-lower)*i/2:g}",12,GREY,anchor="end")
    for minute in range(6):
        tick = x+minute*WIDTH/5
        line(tick,y,0,4,GREY)
        text(tick,y+19,str(minute),12,GREY,anchor="middle")


def paired(x,y,values,limit):
    for j,pair in enumerate(values):
        for i,v in enumerate(pair):
            center = x+WIDTH*(j+.5)/10+12*(i-.5)
            if v is None:
                text(center,y-6,"×",13,COLORS[i],True,"middle")
            elif v==0:
                line(center-4,y-1,8,0,COLORS[i],2)
            else:
                line(center,y,0,-max(1.5,v*HEIGHT/limit),COLORS[i],10)


def draw(result):
    policies = [result["policies"][name] for name in POLICIES]
    bins = [b for p in policies for side in SIDES for b in p[side]["bins"]]
    jobs = max(10,10*math.ceil(max(b["completed"] for b in bins)/10))
    wait = max(1,math.ceil(max(b["p95_ms"] or 0 for b in bins)/1000))
    levels = [b[k+"_mib"]-p["memory"]["initial_"+k+"_mib"]
              for p in policies for b in p["memory"]["bins"] for k in ("anon","file")]
    levels += [b["median_mib"] for p in policies for b in p["memory"]["bins"]]
    levels += [p["memory"]["peak_mib"] for p in policies]
    high = max(512,128*math.ceil(max(levels)/128))
    low = min(0,128*math.floor(min(levels)/128))
    scale = HEIGHT/(high-low)
    origin = 801+low*scale
    print('<svg xmlns="http://www.w3.org/2000/svg" width="1190" height="1280" viewBox="0 0 1190 1280">')
    print('<title>Five minutes with continuously replenished SQL and mapping requests</title>')
    print('<rect width="100%" height="100%" fill="white"/><g font-family="DejaVu Sans,sans-serif">')
    text(32,42,"Can both queues keep moving for five minutes?",26,bold=True)
    text(32,74,"Four SQL clients and one 128 MiB worker. Each chart runs from minute 0 to minute 5 in 30-second intervals.",16)
    for x,label,color in [(32,"SQL queries",SQL),(222,"Worker chunks",WORKER)]:
        line(x,105,24,0,color,8)
        text(x+34,110,label,15)
    text(435,110,"Completion counts use permit releases. The final drain is excluded.",15)
    for y,label in [(179,"Completed requests"),(407,"Queue wait on dispatch, p95 in seconds"),
                    (635,"Cgroup change in MiB, median and sampled peak"),
                    (863,"Median change by memory type in MiB")]:
        text(32,y,label,16,bold=True)
        line(32,y+10,1122,0,FAINT)
    for x,label,color in [(550,"Anonymous","#7847a3"),(760,"File cache","#af660e")]:
        line(x,857,24,0,color,3)
        text(x+34,862,label,14)
    for i,(p,title) in enumerate(zip(policies,("Independent retries","Alternating turns","Oldest first"))):
        x = 68+i*386
        text(x+WIDTH/2,147,title,18,INK,True,"middle")
        frame(x,345,jobs)
        frame(x,573,wait)
        frame(x,801,high,low)
        frame(x,1029,high,low)
        for y in (origin,origin+228):
            line(x,y,WIDTH,0,GREY,1)
        pairs = list(zip(p["sql"]["bins"],p["worker"]["bins"],strict=True))
        paired(x,345,[[b["completed"] for b in pair] for pair in pairs],jobs)
        paired(x,573,[[None if b["p95_ms"] is None else b["p95_ms"]/1000 for b in pair]
                      for pair in pairs],wait)
        m = p["memory"]
        line(x,origin-512*scale,WIDTH,0,LIMIT,1.8,"5 3")
        for j,b in enumerate(m["bins"]):
            center = x+(j+.5)*WIDTH/10
            mid = b["median_mib"]*scale
            peak = b["peak_mib"]*scale
            line(center,origin,0,-mid,"#96b2c8",19)
            line(center,origin-mid,0,mid-peak,INK,1.6)
            line(center-8,origin-peak,16,0,INK,2.4)
        for key,color in (("anon","#7847a3"),("file","#af660e")):
            prior = (x,origin+228)
            for j,b in enumerate(m["bins"]):
                center = x+(j+.5)*WIDTH/10
                y = origin+228-(b[key+"_mib"]-m["initial_"+key+"_mib"])*scale
                line(*prior,center-prior[0],y-prior[1],color,2.4)
                print(f'<circle cx="{center:.1f}" cy="{y:.1f}" r="3" fill="{color}"/>')
                prior = center,y
        for j,side in enumerate(SIDES):
            t = p[side]
            text(x,1088+26*j,("SQL" if j==0 else "Worker")+f'   {t["completed"]} done   ·   longest gap {t["gap_s"]:.2f} s',
                 14,COLORS[j],True)
        text(x,1142,f'Peak {m["peak_mib"]:.1f} MiB   ·   drain {p["drain_s"]:.2f} s',14)
    line(32,1168,1122,0,FAINT)
    text(32,1195,"The dashed line marks 512 MiB of growth. The dark caps show the higher peak from the driver and server samples.")
    text(32,1222,"A cross indicates no dispatch. Requests still waiting at an interval boundary contribute to the age measurements in the report.")
    text(32,1249,"Longest gaps include the time before the first completion and after the last completion up to the cutoff.")
    print("</g></svg>")


if __name__ == "__main__":
    draw(json.loads(Path(sys.argv[1]).read_text()))
