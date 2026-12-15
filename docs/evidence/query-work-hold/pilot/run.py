from experiment import invoke, decode
from work_hold import schedule, check
from pathlib import Path
import json, sys

binary = sys.argv[1]
case = next(c for c in schedule(binary) if c['batches']==448 and c['job']['handoff']['hold_small_work'])
record = invoke(binary, case)
with Path(__file__).with_name('record.json').open('x') as out:
    print(json.dumps(record), file=out)
print(record['exit'], record['stderr'][:350])
row = check(case, decode(case, record))
for field in ('id', 'failures', 'wait_ns', 'offset_ns', 'both_paid', 'encoded_before', 'dropped_before'):
    print(field, row[field])
