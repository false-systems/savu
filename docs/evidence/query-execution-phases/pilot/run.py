from experiment import invoke, decode
from release_order import fixture
from release_repeat import check, dimensions
from pathlib import Path
import json, sys
n=448
case=fixture("LS",1,"default","A",dimensions=dimensions(n),tag="pilot")
case["batches"]=n
case["job"]["handoff"].update(trace_batches=True,sample_held=True)
record=invoke(sys.argv[1],case)
Path(__file__).with_name("record.json").write_text(json.dumps(record)+"\n")
print(record["exit"],record["stderr"][:400])
out=decode(case,record)
print(check(case,out)["failures"][:5])
for side in out["phases"]:
    marks=side["marks"]
    print(len(marks))
    prev=None
    for m in marks:
        if m["stage"]!="batch" or prev!=m["engine"] or m["completed"] in (223,446,447,448):
            print(m["stage"],m["completed"],m["engine"],m["current"],m["peak"],round(m["end_ns"]*1e-6,2))
        prev=m["engine"]
