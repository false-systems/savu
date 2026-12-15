# One large pair was enough

With default glibc, **one pair of concurrent large queries** after
95 small pairs reproduced the memory jump in all four passes. Process
anonymous memory rose by 21.95–22.66 MB when the next small pair ran.
It stayed elevated for all 32 remaining small pairs, including that
first one. In the four small-only controls the largest step at the
same point was 0.02 MB.

The median increase in the final eight pairs was **23.88 MB after one
large pair** and **23.35 MB after 64**. Longer bursts showed no consistent
increase in the size of the effect.

![Each pass shows a roughly 23 MB step for every positive length with default glibc. With one arena, only one final window is elevated, after two large pairs.](evidence/query-burst-length/length.svg)

## How the runs scored

We [set two tests before measurement](evidence/query-burst-length/plan.md).
A jump required an increase of at least 16 MiB (16.78 MB) from pair 96
to 97. Sustained elevation required both the first and last eight small
pairs after the burst to reach that increase over baseline at the
median. Each test needed three hits in four passes and at most one hit
in four zero controls. The MB columns below give medians across the
four default runs.

| Large pairs | Default jumps | Default sustained | Default step (MB) | Default final eight above baseline (MB) | One-arena jumps | One-arena sustained |
|---:|---:|---:|---:|---:|---:|---:|
| 0 | 0/4 | 0/4 | 0.00 | 0.05 | 0/4 | 0/4 |
| 1 | 4/4 | 4/4 | 22.64 | 23.88 | 0/4 | 0/4 |
| 2 | 4/4 | 4/4 | 22.93 | 23.61 | 0/4 | 1/4 |
| 4 | 4/4 | 4/4 | 22.67 | 23.89 | 0/4 | 0/4 |
| 8 | 4/4 | 4/4 | 22.64 | 23.88 | 0/4 | 0/4 |
| 16 | 4/4 | 4/4 | 22.73 | 23.65 | 0/4 | 0/4 |
| 32 | 4/4 | 4/4 | 22.70 | 23.91 | 0/4 | 0/4 |
| 64 | 4/4 | 4/4 | 22.98 | 23.35 | 0/4 | 0/4 |

In all 28 default runs with a burst, memory immediately after the final
large pair was within 0.09 MB of baseline. After the first small pair,
all 896 readings through pair 128 were 21.99–23.95 MB above baseline.
These are repeated observations within 28 services.

With one arena, none of the lengths met either repeatability rule.
The exception worth tracking was pass four with two large pairs.
Memory was already 22.97 MB above baseline at pair 96, stayed level at
97 and ended 22.98 MB above baseline in the final window. In another
run, after four large pairs, the first window was 24.77 MB above
baseline and the final one only 0.11 MB above.

## What this tells the host

All 16,384 queries completed. SQL execution overlapped in all 8,192
pairs. Host reservations returned to zero after each pair. The tracked
live Rust allocation count in bytes matched the baseline at every
sample from pair 97 through 128 in every service. The default runs
ended with three glibc arenas and the capped runs with one.

In all four default runs with one large pair, the cgroup had already
reached its peak by pair 96. The next small pair changed how much
memory remained resident after release without setting a new peak.
No cgroup peak exceeded the host budget. The maximum was 103.44 MB
with default glibc and 100.62 MB with one arena. No OOM kills occurred.
These runs establish no general physical memory bound.

One large pair is the shortest positive exposure this design permits.
It still changes the workload on **both** workers at once. The [single-worker
study](query-single-worker-result.md) then kept one worker small.
One large query on either worker reproduced the sustained increase in
all eight mixed runs with default glibc.

## What changed

Each service ran 128 pairs of concurrent queries on two persistent
workers. Pair 97 was always small. In the zero control all pairs were
small. In the other runs the large pairs ended at 96. Each additional
large pair replaced a small one, so total work increased and the
small-query warmup shortened together. All runs used both plans and
the same 106,393,600 byte logical budget, including the zero controls.

We kept the [position study](query-burst-position-result.md) inputs.
Each query had 384 full batches, eight sorted rows per key, and
196,608 or 393,216 groups. All 64 services used one new release build.
We ran the lengths in ascending, descending, mixed and reversed mixed
order. We alternated which allocator ran first across passes.

Memory readings are process anonymous bytes from
`/proc/self/smaps_rollup` after dropping both replies. The shared
baseline is the median of pairs 25–32, the last eight small pairs
common to all initial schedules. The two tail windows cover pairs
97–104 and 121–128. All MB values use decimal units.

We ran on native x86-64 Linux with glibc 2.44 because the linux-dev
VM was unavailable. Each service had a fresh zero-swap cgroup with
64 MiB above the rounded host limit. The study changes the experimental
worker and leaves production admission and the ledger unchanged.

[Plan](evidence/query-burst-length/plan.md) ·
[Schedule](evidence/query-burst-length/predictions.json) ·
[Raw observations](evidence/query-burst-length/observations.jsonl) ·
[Checked results](evidence/query-burst-length/report.json) ·
[Comparisons](evidence/query-burst-length/comparisons.json) ·
[Replay instructions](../experiments/query-predictor-round2/README.md#varying-the-burst-length)
