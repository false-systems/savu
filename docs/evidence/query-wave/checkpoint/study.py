"""Fresh replication of the post-hoc last-batch pattern. Run with the wave package on PYTHONPATH."""
from pathlib import Path
import json
from statistics import median
import sys

from enforce import case
from experiment import decode, digest, emit, forecast, invoke
from growth import power
from wave import MIB, check


def increment(n):
    def buckets(k):
        return power((8*(1024*k+1)+6)//7)
    return 17*buckets(n) if buckets(n) > buckets(n-1) else 0


def schedule(binary=None):
    cases = []
    for repeat in (1, 2, 3):
        for i in range(3):
            edge = (896, 224, 448)[(i+repeat-1)%3]
            for w in (4, 2):
                for n in (edge-2, edge):
                    for hold in ((True, False) if (repeat+i+w//2+n//2)%2 else (False, True)):
                        tag = f"checkpoint-{repeat}-{n}-{w}-{int(hold)}"
                        a, b = [case(f"{tag}-{j}", n*k//8, k, "exact") for j,k in enumerate((4096,8192))]
                        budget = (w-1)*a["plan"]["total"] + b["plan"]["total"]
                        job = dict(a["job"], budget=budget,
                                   handoff=dict(workers=w, hold=hold, large=b["job"]["input"]))
                        if binary:
                            for q in (a, b):
                                if forecast(binary, q["job"]["input"]) != dict(classification="estimated", plan=q["plan"]):
                                    raise ValueError("unexpected grant")
                        cases.append(dict(job=job, grant=dict(budget=budget), additional="default",
                                          batches=n, repeat=repeat, queries=[a,b],
                                          prediction=dict(increment=increment(n))))
    return cases


def score(c, record):
    out = decode(c, record)
    r = check(c, out)
    prior = out["phases"][0]["marks"][3]["peak"]
    estimate = r["before"] + c["prediction"]["increment"]
    ceiling = max(prior, estimate)
    return dict(id=r["id"], batches=r["batches"], workers=r["workers"], hold=r["hold"],
                prior_peak=prior, before=r["before"], current=r["current"], peak=r["peak"],
                increment=increment(r["batches"]), error=r["current"]-estimate,
                peak_error=r["peak"]-ceiling, boundary_error=r["boundary_peak"]-ceiling)


def summarize(rows, field):
    values = [r[field] for r in rows]
    return dict(count=len(values), median=median(values), max_absolute=max(map(abs, values)),
                mae=sum(map(abs, values))/len(values), under=sum(v > 0 for v in values),
                outside=sum(abs(v) > MIB for v in values))


def main(cmd, *args):
    if cmd == "predict":
        binary, = args
        emit(dict(binary_sha256=digest(Path(binary).read_bytes()), cases=schedule(binary)))
        return
    path, raw, *worker = args
    data = Path(path).read_bytes()
    plan = json.loads(data)
    if plan["cases"] != schedule():
        raise ValueError("schedule mismatch")
    header = dict(binary_sha256=plan["binary_sha256"], predictions_sha256=digest(data))
    if cmd == "run":
        binary, = worker
        if digest(Path(binary).read_bytes()) != plan["binary_sha256"]:
            raise ValueError("binary mismatch")
        with Path(raw).open("x") as f:
            print(json.dumps(header), file=f, flush=True)
            for c in plan["cases"]:
                obs = invoke(binary, c)
                print(json.dumps(obs), file=f, flush=True)
                score(c, obs)
    elif cmd == "check":
        with Path(raw).open() as f:
            if json.loads(next(f)) != header:
                raise ValueError("binary or predictions mismatch")
            rows = [score(c, json.loads(line)) for c,line in zip(plan["cases"], f, strict=True)]
        emit(dict(metrics={k:summarize(rows,k) for k in ("error","boundary_error","peak_error")}, rows=rows))
    else:
        raise ValueError(cmd)


if __name__ == "__main__":
    main(*sys.argv[1:])
