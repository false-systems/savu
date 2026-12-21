"""Pair file progress and service peaks at the same requested refill sizes."""
import json
from pathlib import Path
import sys

from writer_plan import SIZES
from timeline import INK, SQL, WORKER, LIMIT, line, text

GRID = "#dbe5e8"
ARMS = (("independent",SQL),("cooperative",WORKER))


def draw(report):
    ceiling = report["ceiling_mib"]
    example = report["cooperative"]["audit"]["last_example"]
    height = 1000 if example else 760
    print(f'<svg xmlns="http://www.w3.org/2000/svg" width="1160" height="{height}" viewBox="0 0 1160 {height}">')
    print('<title>File growth and peak service charge at each target size</title>')
    print('<rect width="100%" height="100%" fill="white"/><g font-family="DejaVu Sans,sans-serif">')
    text(32,43,"What fits when the writer requests a permit for each chunk?",25,bold=True)
    text(32,74,"Each group shows four attempts at the same file size. The writer has four seconds before the file is truncated.",15)
    for x,label,col in ((45,"Independent writer",SQL),(295,"64 MiB permits held until truncation",WORKER)):
        print(f'<circle cx="{x}" cy="106" r="5" fill="{col}"/>')
        text(x+13,111,label)
    line(755,106,32,0,LIMIT,2,"5 3")
    text(797,111,f"Fixed ceiling {ceiling:,.2f} MiB")
    for title,key,bottom,top,step in (("File size reached (MiB)","written_mib",367,896,128),
                                      ("Peak service charge (MiB)","peak_mib",650,1400,200)):
        text(32,bottom-205,title,18,bold=True)
        def y(v):
            return bottom-176*v/top
        for tick in range(0,top+1,step):
            line(88,y(tick),1010,0,GRID)
            text(77,y(tick)+4,tick,12,anchor="end")
        if key=="peak_mib":
            line(88,y(ceiling),1010,0,LIMIT,2,"5 3")
        for i,size in enumerate(SIZES):
            x = 151+126*i
            for j,(arm,color) in enumerate(ARMS):
                group = [p for t in report[arm]["trials"] for p in t["pulses"] if p["size_mib"]==size]
                for n,p in enumerate(group):
                    px,py = x+(j-.5)*53+11*(n-1.5),y(p[key])
                    print(f'<circle cx="{px}" cy="{py:.2f}" r="4.8" fill="{color}">'
                          f'<title>{arm}, {size} MiB target, attempt {n+1}, {p[key]:.2f} MiB</title></circle>')
            text(x,bottom+23,f"{size} MiB",13,anchor="middle")
    text(591,711,"Requested refill size",15,bold=True,anchor="middle")
    text(32,741,"Dots within each color follow run order. The peak covers the first request or write through the start of truncation.",14)
    if example:
        pending,available = example["pending_mib"],example["available_mib"]
        text(32,792,f'Three refusals in {example["span_ms"]:.2f} ms during trial {example["trial"]}, refill {example["refill"]}',19,bold=True)
        text(32,821,"Each reply reported the same available space. The second row removes only the completed writer promises.",14)
        for i,held in enumerate((pending,0)):
            y = 860+53*i
            room = available+pending-held
            text(32,y+4,"Recorded" if not i else "Recalculated",15,bold=True)
            x = 168
            for value,color in ((held,SQL),(room,WORKER)):
                if value:
                    width = 670*value/(available+pending)
                    line(x,y,width,0,color,30)
                    if width>185:
                        label = f"{value:g} MiB pending" if color==SQL else "Room for new reservations"
                        text(x+width/2,y+5,label,14,"white",True,"middle")
                    x += width
            text(858,y+5,f"{room:.4f} MiB available",15,WORKER,True)
        text(32,969,"The file stays charged in both rows. Recalculation holds all other inputs fixed and does not predict later grants.",14)
    print("</g></svg>")


if __name__=="__main__":
    draw(json.loads((Path(sys.argv[1])/"report.json").read_text()))
