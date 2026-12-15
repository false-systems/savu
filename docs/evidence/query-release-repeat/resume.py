"""Append a bounded range to this interrupted study without replacing saved rows."""
from pathlib import Path
import json
import sys

from experiment import digest, invoke, validate
from release_repeat import check, schedule

binary, start, end = sys.argv[1:]
start, end = int(start), int(end)
p = Path(__file__).parent
records = p / "observations.jsonl"
raw = (p / "predictions.json").read_bytes()
cases = json.loads(raw)
h, *done = map(json.loads, records.read_bytes().splitlines())
if (h != dict(predictions_sha256=digest(raw), binary_sha256=digest(Path(binary).read_bytes()))
        or cases != schedule(binary) or len(done)+1 != start or not start <= end <= len(cases)):
    raise SystemExit("schedule, binary or continuation point changed")
for c, r in zip(cases, done):
    if validate(c, r, check).get("invalid"):
        raise SystemExit("invalid recorded telemetry")
with records.open("a") as f:
    for c in cases[start-1:end]:
        print(c["job"]["input"]["id"], file=sys.stderr, flush=True)
        record = invoke(binary, c)
        print(json.dumps(record), file=f, flush=True)
        if validate(c, record, check).get("invalid"):
            raise SystemExit("invalid telemetry")
