# What batch ownership predicts, and where v2 still fails

**The batch metadata prediction matched all nine ownership cases.** On
seven fresh SQL holdouts, adding that term covered all measured work and
combined Rust allocation peaks. Six of seven passed every check. The seventh
broke separate engine and Arrow capacity predictions by 311,296 bytes each.
Keep v2 advisory.

[Replay the experiments](../experiments/query-predictor-round2/README.md)
or inspect the [ownership report](evidence/query-predictor-round2/report.json)
and [holdout report](evidence/query-predictor-round2/v2/report.json).
These are two local SHA-256 freezes, one before each schedule. Each case
ran once on native x86-64 Linux. The schedules used independent zero-swap
cgroups and the same DataFusion 55.2.0 Int64 COUNT shape. All 16 queries
returned correct results with zero final reservations and no reported OOM kills.

## Did the predicted jumps happen?

Yes. The [first schedule](evidence/query-predictor-round2/plan.md) held
40,000 groups fixed, using 1,024 rows per batch. For B batches and C slots
in the original list, the [roadmap](query-memory-roadmap.md) predicted
184B + 40C bytes above payload for the original list and another 56B for a
list clone sharing the arrays. The probe measured those two operations
separately before registration. All clone probes released their metadata.

| Batches | Original slots | Predicted original + clone | Measured original + clone | Work peak |
|---:|---:|---:|---:|---:|
| 1,023 | 1,024 | 286,480 | 286,480 | 11,008,573 |
| 1,024 | 1,024 | 286,720 | 286,720 | 11,017,005 |
| 1,025 | 2,048 | 327,920 | 327,920 | 11,066,397 |
| 2,048 | 2,048 | 573,440 | 573,440 | 19,692,333 |
| 2,049 | 4,096 | 655,600 | 655,600 | 19,782,685 |

Each transition adds 8,192 bytes of payload. Subtract that from the change
in work peak and the 1,025th batch adds **41,200 bytes**. The 2,049th adds
**82,160 bytes**. Between 1,023 and 1,024 the same calculation gives just
240 bytes. All sizes here and below are bytes.

### Change one thing at 1,025 batches

| Intervention relative to push | Predicted change in input metadata during polling | Measured change in work peak |
|---|---:|---:|
| Preallocate exactly 1,025 slots | −40,920 | −40,920 |
| Hold an extra list until collection finishes | +57,400 | +57,400 |
| Drop that clone before polling | 0 | 0 |
| Sort keys | 0 | +61,504 |

The sorted input still measured 327,920 bytes with one clone. Identical
metadata can coexist with different execution peaks. The work peak column
is descriptive. No exact whole-process peak was required for these checks.

The [trace](evidence/query-predictor-round2/observations.jsonl) checked array
identity at registration and in the plan. For the push cases, every input
array had one strong reference after registration, two after planning and
stream open, one after collection, and zero after context drop. Holding the
extra clone raised the polling count to three. Releasing it early restored
two. Each case had a growth callback that saw the eventual work high-water
mark. At that callback the first, middle and last arrays had the expected
counts. A callback can trail the allocating event. These readings cannot
identify the exact owners at that earlier instant.

## Does the term transfer to fresh queries?

The [v2 plan](evidence/query-predictor-round2/v2/plan.md) added only
240B + 40C to the work grant, keeping the 2 MiB allowance. Predictions
used declared dimensions before joining the fixtures. The original v1
execution function ran without the ownership probes, with its sampler
restored and the larger work grant. The figures below subtract the
observed work peak from each forecast's work allowance. Both columns
use the same v2 trace. Negative numbers show a shortfall.

| Holdout | Added metadata | v1 work headroom | v2 work headroom | v2 component misses |
|---|---:|---:|---:|---|
| edge | 450,800 | 1,512,471 | 1,963,271 | None |
| hot | 225,520 | 1,737,751 | 1,963,271 | None |
| sorted | 69,040 | 1,894,167 | 1,963,207 | None |
| sorted-wide | 216,880 | 1,590,679 | 1,807,559 | Pool and result |
| one-past | 2,621,680 | −658,409 | 1,963,271 | None |
| many-small | 3,655,600 | −1,692,330 | 1,963,270 | None |
| half-batches | 2,085,680 | −122,410 | 1,963,270 | None |

The v1 forecast would miss three work peaks, including two peaks above
even its combined grant. No separate v1 rerun took place. The
[original misses](query-predictor-result.md) remain on record.

### The remaining counterexample

On sorted-wide, the first 8,192 rows introduced 1,062 groups. The key
vector grows one item at a time. COUNT resizes to the cumulative group
count each batch. A [separate Rust replay](evidence/query-predictor-round2/v2/postmortem.md)
of those growth histories produced 1,048,576 key slots and 1,087,488 count
slots. That reproduces the full 311,296-byte difference in both reported
pool usage and Arrow capacity. The SQL measurements recorded their sums.
The individual vector sizes are a post-hoc explanation.

The next test should hold row count, batch size and final cardinality
constant while varying early group arrivals. Record key and count buffer
capacities separately. For admission without access to the keys, derive
a conservative capacity range from the allowed arrival histories.

The [group arrival study](query-growth-result.md) ran that comparison.
It measured the two buffers separately and tested ceilings that require
only the input dimensions and a guaranteed group cap.

### Scope

The allocator measures net live Rust requests relative to a baseline.
Physical limits included a separate 64 MiB test margin. The host can still
face allocator retention, unobserved allocations or kernel pressure.
These runs establish no bound for other plans, concurrent execution or
physical memory. The ownership study and the v2 forecast are experimental.
