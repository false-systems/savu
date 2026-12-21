"""Show the timing, completion and observed memory tradeoffs at each requested size."""
import json
from pathlib import Path
import sys

from materialized import SIZES
from timeline import INK, SQL, WORKER, LIMIT, line, text

ARMS = (("independent","Independent", "#727a89"),
        ("held","Hold until truncation",SQL),("observed","Return after confirmation",WORKER))
GRID = "#dde5eb"


def draw(report):
    print('<svg xmlns="http://www.w3.org/2000/svg" width="1160" height="850" viewBox="0 0 1160 850">')
    print('<title>File growth, completion and peak charge across three permit policies</title>')
    print('<rect width="100%" height="100%" fill="white"/><g font-family="DejaVu Sans,sans-serif">')
    text(32,43,"What changes when the writer returns each permit sooner?",25,bold=True)
    text(32,74,"Four attempts at each size per policy. The two cooperative writers request 64 MiB per append.",15)
    for x,(_,title,color) in zip((44,246,493),ARMS):
        line(x,107,18,0,color,10)
        text(x+27,112,title,15)
    line(835,107,30,0,LIMIT,2,"5 3")
    text(877,112,f"Ceiling {report['ceiling_mib']:.2f} MiB",15)
    def x(i):
        return 151+126*i
    for label,bottom,top,step in (("Mean written (MiB)",340,896,128),
                                  ("Highest sampled charge across four refills (MiB)",602,1400,200)):
        text(32,bottom-185,label,17,bold=True)
        def y(v):
            return bottom-151*v/top
        for tick in range(0,top+1,step):
            line(88,y(tick),1010,0,GRID)
            text(77,y(tick)+4,tick,12,anchor="end")
        for i,size in enumerate(SIZES):
            for j,(key,_,color) in enumerate(ARMS):
                group = report[key]["by_size"][str(size)]
                value = group["written_mib"]/group["n"] if bottom==340 else group["peak"]["maximum"]
                px = x(i)+27*(j-1)
                line(px,bottom,0,y(value)-bottom,color,21)
                if bottom==602 and key=="observed" and group["crossed"]:
                    text(px,y(value)-10,f'+{(value-report["ceiling_mib"])*1024:g} KiB',12,LIMIT,True,"middle")
            text(x(i),bottom+23,f"{size} MiB",13,anchor="middle")
        if bottom==602:
            line(88,y(report["ceiling_mib"]),1010,0,LIMIT,2,"5 3")
    text(32,676,"Full refills by the deadline",17,bold=True)
    text(32,701,"Each column uses the requested size above. The three numbers follow the legend order.",14)
    for i,size in enumerate(SIZES):
        for j,(key,_,color) in enumerate(ARMS):
            group = report[key]["by_size"][str(size)]
            text(x(i)+36*(j-1),745,f'{group["by_deadline"]}/{group["n"]}',15,color,True,"middle")
    line(32,773,1090,0,GRID)
    text(32,807,"Peak bars show the largest reading across four refill intervals. The ceiling applies to the whole service, including SQL and mappings.",14)
    print("</g></svg>")


if __name__=="__main__":
    draw(json.loads((Path(sys.argv[1])/"report.json").read_text()))
