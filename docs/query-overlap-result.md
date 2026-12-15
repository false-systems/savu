# A duplicate key can trigger hash-table replacement

**At 229,376 distinct groups the query exceeded its entire logical grant
by 1,441,633 bytes.** Adding one more group changed the measured work peak
by only 304 bytes. The table had already grown. A repeated lookup at full
capacity triggered the larger allocation.

On this pinned path, a host with a guaranteed group cap M should allow for
**M + 1 possible hash entries**. Keep M for the key vector, COUNT vector and
response length. This correction covered all eight fresh follow-up traces.
Whole-query admission remains experimental.

## What we predicted and what failed

The [first schedule](evidence/query-overlap/plan.md) tested the two
calculations proposed after the [group arrival study](query-growth-result.md).
One used the known input history. The other used the dimensions and domain
available to a host before execution. Both allowed for the old and new
tables to coexist with the COUNT capacity from the preceding batch.

Both work estimates covered all 12 measured peaks. The allocator reached
the work peak at replacement in 11 cases. In the predicted exception,
`late-double`, live growth was 89,023,681 bytes at replacement and peaked
at 90,653,937 bytes later.

**Only one of 12 cases passed every frozen check.** The original model
expected the table to grow when a new distinct key exceeded the load
threshold. DataFusion uses hashbrown's `entry` for every non-null key.
Hashbrown reserves room for a possible insertion before looking for a
match. When the table is full, a duplicate can therefore trigger growth
one batch earlier than predicted. That changed pool levels and callback
timing. It also reversed the predicted order of COUNT and table growth in
two cases. The [first verdicts](evidence/query-overlap/report.json) stand.

The [source analysis](evidence/query-overlap/postmortem.md) explains why
repeated final keys matter. The revised rule matched all 12 traces in
[retrospective replay](evidence/query-overlap/retrospective.json). We then
froze [eight new cases](evidence/query-overlap/duplicate/plan.md) before
running them with the same worker.

## The fresh test

The revised forecast matched **all eight cases and 162 positive pool
levels**, both output capacities, the sizes live at replacement, and the
allocation order within the predicted callback intervals. The worker
still admitted the original dimensions-only grant. We compared the new
forecasts against the same measurements. No service enforced the revised
grant in these runs.

### Moving COUNT growth across the replacement

These queries each contained 749,991 groups with eight rows per key and
8,192 rows per batch. Only the initial key order changed. The table grew
in the interval predicted for batch 448. COUNT growth in the same interval
happened after release of the old table.

| Groups in first batch | Expected COUNT growth batch | COUNT bytes at replacement | Measured work peak |
|---:|---:|---:|---:|
| 1,787 | 447 | 7,319,552 | 86,732,881 |
| 1,788 | 448 | 3,661,824 | 83,075,153 |
| 1,793 | 449 | 3,672,064 | 83,085,393 |

The first two runs differed by **3,657,728 bytes** in COUNT capacity at
replacement and by exactly that much in work peak. Their final COUNT
buffers differed by only 4,096 bytes. The allocation order explains why
sizing from the finished result alone can miss the peak.

### Ending exactly at capacity

At 4,096 rows per batch, the following three inputs differ by one group
at each step. Each group appears eight times. The grant uses a domain
equal to actual cardinality. All amounts are bytes.

| Groups | Engine peak | Work peak | Original work grant | Corrected work estimate |
|---:|---:|---:|---:|---:|
| 229,375 | 9,465,856 | 25,225,937 | 27,194,288 | 27,194,288 |
| 229,376 | 13,135,872 | 32,306,017 | 27,194,368 | 36,107,280 |
| 229,377 | 13,135,872 | 32,306,321 | 36,107,584 | 36,107,584 |

At equality, work exceeded the grant by 5,111,649 bytes. Even the prepaid
3,670,016-byte response allowance could not cover the excess. The revised
work estimate left 3,801,263 bytes. At a second equality boundary of
114,688 groups, work exceeded the original estimate by 1,574,753 bytes.
There the response allowance concealed the shortfall in the combined total.

### What the observer actually saw

In the 229,376-group run, the [raw event log](evidence/query-overlap/duplicate/observations.jsonl)
shows three consecutive allocator events.

| Ordinal | Change | Live Rust growth after event |
|---:|---|---:|
| 26,040 | Allocate 8,912,912 bytes with the new table layout | 32,306,017 |
| 26,041 | Free 4,456,464 bytes with the old table layout | 27,849,553 |
| 26,042 | Grow COUNT from 1,832,960 to 3,665,920 bytes | 29,682,513 |

The [observer](../experiments/query-predictor-round2/examples/overlap/events.rs)
links the actual Arrow value buffers to allocation IDs across reallocations.
It identifies the table requests by their unique pinned layout sizes.
There are no engine type tags in allocator events. The pool exposes positive
growth, so batch numbers are inferred from the matched reservation sequence.
Internal realloc copies, native memory outside the Rust allocator and
physical page charges are separate questions.

## Scope and next decision

All 20 queries returned correct results, released reservations and reported
zero OOM kills. They ran once each on native x86-64 Linux, with no spill,
one partition, non-null Int64 COUNT, and separate zero-swap cgroups with
64 MiB above rounded logical budgets. The local SHA-256 freezes preserve
the forecasts and inputs. They do not authenticate the evidence.

An exact prediction for a general stream needs to know whether another
lookup follows the last distinct insertion. The next controlled comparison
should keep both row and group counts fixed and place the last new key
either on the very last row or just before a duplicate. Until that distinction
is guaranteed, use the additional possible hash slot for capacity estimates.
The fixed runtime allowance and physical safety remain unproved.

[Follow-up report](evidence/query-overlap/duplicate/report.json) ·
[First observations](evidence/query-overlap/observations.jsonl) ·
[Predictor and replay commands](../experiments/query-predictor-round2/README.md#table-replacement-and-duplicate-lookups)

The [admission experiment](query-enforcement-result.md) ran that comparison
with the corrected grant. Swapping the final two rows changed the peak
DataFusion reservation by 3,670,016 bytes.
