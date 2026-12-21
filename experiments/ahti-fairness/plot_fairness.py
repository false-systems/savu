"""Show each side of the queue alongside completion and memory cost."""
import json
import math
from pathlib import Path
import sys

from fairness import POLICIES
from timeline import INK, SQL, WORKER, LIMIT, line, text

PALE = "#e7edf3"
NAMES = ("Retry","Alternate","Oldest")


def bars(x, y, width, value, limit, color):
    line(x,y,width,0,PALE,7)
    line(x,y,width*value/limit,0,color,7)


def draw(report):
    rows = report["policies"]
    wait_axis = math.ceil(max(max(v["median_sql_max_ms"],v["median_worker_max_ms"])
                              for v in rows.values())/1000)
    print('<svg xmlns="http://www.w3.org/2000/svg" width="1180" height="1070" viewBox="0 0 1180 1070">')
    print('<title>SQL and worker queue waits across three admission policies</title>')
    print('<rect width="100%" height="100%" fill="white"/><g font-family="DejaVu Sans,sans-serif">')
    text(28,42,"Who waits for the next permit?",27,bold=True)
    text(28,73,"Each row covers three bursts. Every burst has 16 SQL calls and 384 MiB of worker allocations.",16)
    for x,label,color in [(28,"Longest SQL wait",SQL),(255,"Longest chunk wait",WORKER)]:
        line(x,107,28,0,color,8)
        text(x+37,112,label,15)
    text(520,112,f"Both wait bars run from zero to {wait_axis} seconds. Shorter waits are better.",15)
    for x,label in [(28,"Chunk"),(124,"Policy"),(253,"Wait by side (s)"),(728,"Worst (s)"),
                    (839,"Both (s)"),(972,"Answers/s"),(1135,"Peak (MiB)")]:
        text(x,154,label,15,bold=True,anchor="end" if x>600 else "start")
    for section,arrival in enumerate(("start","late")):
        top = 174+390*section
        print(f'<rect x="22" y="{top}" width="1136" height="32" fill="#ecf1f6"/>')
        text(32,top+22,"Worker due with the first query" if section==0 else
             "Worker due one second into the SQL burst",16,bold=True)
        for group,size in enumerate((64,128,192)):
            base = top+57+group*116
            text(28,base+42,f"{size} MiB",15,bold=True)
            data = [rows[f"{arrival}_{size}_{policy}"] for policy in POLICIES]
            best = min(r["median_worst_ms"] for r in data)
            for i,(name,r) in enumerate(zip(NAMES,data,strict=True)):
                y = base+37*i
                text(124,y+5,name,15)
                for dy,key,color in [(-6,"median_sql_max_ms",SQL),(6,"median_worker_max_ms",WORKER)]:
                    value = r[key]/1000
                    bars(253,y+dy,288,value,wait_axis,color)
                    text(604,y+dy+4,f"{value:.3f}",12,color,anchor="end")
                win = r["median_worst_ms"] == best
                text(728,y+5,f'{r["median_worst_ms"]/1000:.2f}',15,INK,win,"end")
                text(839,y+5,f'{r["median_seconds"]:.2f}',15,anchor="end")
                text(972,y+5,f'{r["joint_sql_per_s"]:.2f}',15,anchor="end")
                text(1135,y+5,f'{r["peak_mib"]:.1f}',15,LIMIT if r["crossed"] else INK,anchor="end")
            line(24,base+95,1130,0,PALE)
    text(28,978,"Wait and completion times are medians. Worst takes the longer wait in each burst before taking the median.")
    text(28,1005,"Bold marks the smallest median worst wait in each group. Both measures time through completion of both workloads.")
    text(28,1032,"Answers/s includes time waiting for the worker. Peak shows the largest sampled rise above baseline against a 512 MiB budget.")
    print("</g></svg>")


if __name__ == "__main__":
    draw(json.loads(Path(sys.argv[1]).read_text()))
