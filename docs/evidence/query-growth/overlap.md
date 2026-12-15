# After the run, why did even the smaller result exceed its work grant?

This calculation uses the saved histories. It was made after measurement.
The [original checker](report.json) and its two v2 work misses stand.

The first eight cases have a final hash table of 1,048,576 buckets.
At the last replacement the old table has b = 524,288 buckets and room
for 458,752 entries. For both the 1,519 and 1,520 cases, batch 433 moves
from 458,743 to 459,804 groups. DataFusion interns keys before updating
COUNT. The old and new hash tables coexist during replacement. The
COUNT vector still has the capacity inherited from the preceding batch.

V2 used b slots each for keys and counts during that replacement.
With 1,520 groups in the first batch the predicted count capacity at
replacement is 778,240. That is **2,031,616 additional bytes**. The
observed work peak exceeded the full-first-batch control by exactly that
amount even though the final output was smaller. With 1,519 first groups,
the last batch triggered a further COUNT doubling. The larger final state
then dominates the revised two-term calculation.

## Retrospective comparison

Keep the v2 input, batch metadata, scratch and 2 MiB allowance unchanged.
Adjust stable storage by the difference in final buffer capacities.
Adjust replacement storage by 8 × (prior COUNT capacity − b). Use the
larger revised term. This leaves 1,964,134 bytes of headroom in nine
of the 11 traces, 2,001,038 for promote-1519 and 1,964,198 for holdout-wide.

A second calculation uses only the cap. Replace the final buffer estimate
with the component ceilings. At the last modeled doubling, bound prior
COUNT slots by max(4, 2 × (7b/8 − 1)). Apply the same rule to the largest
possible table even when the actual domain is smaller. On the first eight
cases this adds 3,887,072 bytes to the v2 work estimate. Both alternatives
cover these saved traces. Neither proves which event set the process peak.

Run this analysis from the repository root. It assumes the table sizes,
single partition and full batches of this schedule.

```sh
python3 - <<'PY'
import json
from pathlib import Path
root = Path("docs/evidence/query-growth")
cases = json.loads((root / "predictions.json").read_text())
report = json.loads((root / "report.json").read_text())
lines = (root / "observations.jsonl").read_text().splitlines()[1:]
for case, row, line in zip(cases, report, lines, strict=True):
    observed = json.loads(json.loads(line)["stdout"])["trace"]
    g = case["grant"]
    batch = case["job"]["input"]["batch_rows"]
    b = (g["engine_pool"] - g["result_capacity"] - 8 * batch) // 28
    threshold = 7 * b // 8
    prior = 0
    for groups in observed["arrivals"]:
        if groups > threshold:
            break
        if groups > prior:
            prior = max(4, groups, 2 * prior)
    def headroom(final_bytes, count_slots):
        stable = g["stable"] + final_bytes - g["result_capacity"]
        overlap = g["overlap"] + 8 * (count_slots - b)
        delta = max(stable, overlap) - max(g["stable"], g["overlap"])
        return row["v2_work_headroom"] + delta
    exact = headroom(row["result_bytes"], prior)
    blind = headroom(case["limits"]["result_bytes"], max(4, 2 * (threshold - 1)))
    print(row["id"], exact, blind)
PY
```

The next test should freeze the revised terms before trying fresh cases
that cross table and COUNT capacity thresholds in the same or adjacent
batches. Check allocation lifetimes at the replacement itself if an engine
witness is available. The present pool callback observes the state later.
