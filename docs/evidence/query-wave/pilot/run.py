from pathlib import Path
import sys,json
from experiment import invoke,decode
from enforce import case
for hold in (False,True):
    a,b=[case(f"pilot-{i}",300*k//8,k,"exact") for i,k in enumerate((4096,8192))]
    budget=a["plan"]["total"]*3+b["plan"]["total"]
    a["job"].update(handoff=dict(workers=4,hold=hold,large=b["job"]["input"]),budget=budget)
    a.update(grant=dict(budget=budget),additional="default")
    record=invoke(sys.argv[1],a)
    with Path(__file__).with_name(f'pilot{int(hold)}.json').open('x') as out:
        print(json.dumps(record),file=out)
    print("hold",hold,"exit",record["exit"],record["stderr"][:240])
    r=decode(a,record)
    print("counts", [len(t["marks"]) for t in r["phases"]])
    assert r['before'][0]==r['after'][0]==budget-(0 if hold else 3*a['plan']['work'])
    assert all(t['released']['reserved']==0 for t in r['rounds'])
