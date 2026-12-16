# Does an overlap forecast generalize across growth boundaries?

Use the [previous work release study](../../query-work-hold-result.md)
to choose the intervention. Change the schedule to control the moment
of overlap. No production admission rules change. Freeze this plan,
the worker identity, checker, source and all forecasts before collecting
data. Two excluded 300-batch pilots checked coordination and telemetry.
Neither supplies model parameters.

## Design

Run three passes over 223–225, 447–449 and 895–897 full batches,
two or four persistent workers and two peer lifetimes. Rotate the size
blocks and alternate worker count and release order. Each adjacent
contrast uses two fresh Linux services under default glibc. All 108
services use zero swap, a 300 s deadline and 64 MiB above the rounded
mixed grant. Preserve every attempt and stop on invalid telemetry or
service failure. Keep forecast misses in the analysis.

One warm wave of small queries leaves residual pages. Release all work
and replies. Then run one large query and one or three small peers on
the same threads and host. Small and large batches have 4,096 and
8,192 sorted Int64 rows respectively, with eight rows per key.
Validate the aggregate plan, exact answers, engine peak, capacities,
host charges and zero final balance. All grants are prepaid. All mixed
scans meet before taking input. For the last large batch, wait until
all peers have either dropped their work (release) or encoded and kept
their work (hold). In either mode retain replies through completion.
Take current Linux charge, cumulative peak, logical reservation and
live Rust measurements before and after the batch. Signal held workers
only after sampling. Check clock order and grants on both sides.
Waits at synchronization points time out after five seconds.

## Model in bytes

For k completed batches of b rows out of n batches, g = kb/8. Let P
round up to a power of two and B = P(ceil(8(g+1)/7))/2. Active bytes
are 8nb input, 240n + 40P(n) metadata, 8b indices, 16P(g) value
buffers, and 17(2B) + 16 for the table. At its latest replacement
the two value buffers occupy 16B and the old table adds 17B + 16.
Use the larger of that replacement cost and active bytes as the
worker high. These formulas are specific to the tested sequences.

Use 4 MiB process overhead plus 1 MiB per worker. Assume one small
input's worth of pages remains per peer, its response costs 16g,
and keeping work adds the value buffers. The large input reuses
its own warm pages. These are hypotheses informed by the earlier
[parallel](../../query-parallel-result.md) and
[sustained](../../query-sustained-result.md) runs. Use no runtime
measurements to revise them.

Forecast current charge after the final batch as overhead plus large
active bytes and peer costs. Forecast cumulative service peak as
overhead plus the largest of four phases.

- Warm wave of small highs.
- Concurrent small highs with large work at ceil(n/2) batches.
- Large high plus peer costs at the finish.
- Large input, value buffers and reply plus peer residual and replies.

The half-progress approximation assumes similar row rates. Compare
with summing individual highs plus overhead, then adding another
small input per worker for a no-reuse stress estimate. Compare all
with the logical budget. No forecast enforces a physical limit.

## Scoring

Does the predicted added peer buffer size reduce mean
absolute error for the paired change in current charge versus predicting
zero? Report both worker counts. Test the same increment against live
Rust bytes separately. Compare the phase peak forecast with the sum of
independent highs on mean absolute error across all services. Also
report paired peak changes, counts and worst underestimates, logical
budget crossings, and results by size and worker count. A single
underprediction rules out using that estimate as a hard bound.
Clock and charge reads are sequential. The kernel peak includes startup
and the warm wave. Three repeats are descriptive.
