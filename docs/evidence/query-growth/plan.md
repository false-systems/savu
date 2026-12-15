# Does group arrival order predict separate output capacities?

This local prospective study follows the [sorted-wide failure](../query-predictor-round2/v2/postmortem.md).
Freeze the plan, schedule, predictions, code, lockfiles, checker and binary
digest before data collection. Do not retry or tune. This is separate from
the frozen v2 schedules and uses the same base SQL, no spill, one partition,
one non-null Int64 key and a single COUNT. Use the native Linux x86-64 build.
The reference plan and encoder check shape, every key and every count.

## Three comparisons

1. Given the designed arrival history, predict the key and COUNT value buffer
   capacities separately and every positive pool level, in order. Require
   exact equality. Compare the digest of the entire cumulative group sequence
   at input batch boundaries with the one independently observed while building
   input. Missing telemetry, bad results, wrong grants or a changed fixture
   invalidate an attempt. A pool growth callback need not expose the batch
   number or time of the underlying allocation.
2. Given only rows, batch size and a guaranteed group cap, test conditional
   component ceilings on both buffers, their sum and the highest pool level.
   No realized group count or arrival history enters this calculation.
3. Retain the v2 work and response grants. Compare v2 estimates to measured
   capacities, pool peak and Rust request growth descriptively. Preserve
   shortfalls. They cannot establish where an allocation occurred or
   contradict individual named components via the process counter.

## Test construction

The first eight cases have 6,000,123 rows, batches of 8,192, exactly 777,777
groups and a declared domain of 800,000. Start with sorted key at position
r equal to floor(r × groups / rows). Promote one occurrence of each of the
first D keys to the front, leaving the rest sorted. For burst cases, also
move the first occurrence of each of the next 8,192 keys into batch two.
The first batch still fills entirely from the first D keys in these cases.
No row is duplicated or removed. The output must match the original sorted
histogram. As all first introductions are consecutive, cumulative groups
at a batch end equal the larger of the original sorted count there and the
number of keys promoted through that batch.

Use full first-batch diversity as the control. Sorted and promote-1062
should have matching histories despite different within-batch order. For
promote-1519 and promote-1520 the histories should agree from batch two
onward. Predict **6,217,728 fewer COUNT bytes** for the latter. At equal
first-batch diversity, the burst changes later arrivals and should change
the result capacity. The last three cases are predetermined holdouts with
different row, batch and domain sizes. All numbers and the order are in
[predictions.json](predictions.json).

## Derivation and conditions

Use the [container inventory](../../datasheets/int64-count.md) and hashed
sources in dependencies.sha256. DataFusion 55.2.0 physical-plan
aggregates/group_values/single_group_by/primitive.rs 122–181 and 194–216
starts key storage at 128 slots, pushes and moves it to the result. In
functions-aggregate count.rs 642–660, 700–707 and 777–779, counts start
empty, resize per batch, move into output and report allocated storage.
For g groups so far, predict K = next power of two above or equal to
max(128,g). For COUNT begin at C = 0. Whenever g exceeds C, replace C
with max(4,g,2C). Otherwise keep C. The pinned Rust resize assumption is
checked directly in a small Vec test. The toolchain's Rust source component
is unavailable locally. Allocation policy can change across builds.

For positive G up to a guaranteed cap M, the last COUNT growth before the
end has prior capacity at most M−1 and requests at most M. Consequently
max(4,2(M−1)) slots suffice under that recurrence. For a known exact
final G, the lower limit is G slots. Without an exact final G use the
initial nonempty minimum of four. Bound key storage monotonically using M.
These wide intervals cover only the specified component capacities.

For q = next power of two at least ceil(8 × max(128,g) / 7), pool bytes
are 14q + 8K + 8C + 8N with N the full batch capacity. The map starts
with room for 128 entries. hashbrown 0.17.1 raw.rs 104–190 gives seven
usable entries per eight buckets, each reported at 16 bytes.
physical-plan aggregates/aggregate_hash_table/common.rs 188–213 and
271–287 accounts for key state, counts and index capacity. single_stream.rs
395–466 updates after aggregation. Emit only changes in the monotone series.
Use the same expression with the cap and the COUNT ceiling for the blind
pool ceiling. This holds conditionally on the pinned resize, table, index,
batching and emission rules. It excludes temporary allocations, including
replacement overlap. Direct Arrow buffer capacity uses immutable.rs 190
on each unsliced full-output values buffer.

## Execution

Run the first control once. Stop if a direct comparison fails there, or
if any worker fails or returns invalid evidence. Preserve other failures
and continue. Each worker uses the unchanged 100% v2 grant before input
construction with 64 MiB above the rounded total in an isolated zero-swap
cgroup and a 300 s timeout. Preallocate the arrival and reservation logs
before baseline. No sampler thread. The process counter excludes realloc
internals. The observer sees positive reservation growth, delegates shrinks
and cannot identify the caller or a zero-byte free. No retirement inference.
The worker checks engine and host balances and verifies that the response
retains its grant. Record command status, raw output, cgroup peak, limits
and OOM kills. No production safety conclusion follows.
