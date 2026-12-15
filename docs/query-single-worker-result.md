# One large query was enough when its peer stayed small

Under default glibc, **all eight mixed runs** finished with about as
much extra anonymous memory as the two-large control. The median
increase in the final eight pairs was **23.89 MB** with only A large,
**23.33 MB** with only B large, and **23.64 MB** with both large.
The small-only control moved by **0.07 MB**. This experiment still ran
two concurrent queries in every pair.

![With default glibc, either worker running one large query left about 23 MB extra. Two mixed one-arena runs spiked briefly and all finished close to baseline.](evidence/query-single-worker/workers.svg)

## Timing varied more than the final amount

In six of the eight mixed default runs, memory rose in two steps.
It was already 11.34–11.94 MB above baseline after pair 96, when
one worker ran the large query. The next small pair added another
11.31–11.92 MB. In the other two runs, both with B large, almost
the entire rise came at pair 97. With both workers large, all four
rises came at 97.

The table counts hits out of four passes. Each step compares the
post-release readings at pairs 96 and 97. Sustained elevation compares
both the first and final eight small pairs after the intervention
with the same early baseline. The final column is the median across
passes.

| Allocator | Large at 96 | Step ≥8 MiB | Step ≥16 MiB | Sustained ≥8 MiB | Sustained ≥16 MiB | Final eight above baseline (MB) |
|---|---|---:|---:|---:|---:|---:|
| Default | Neither | 0 | 0 | 0 | 0 | 0.07 |
| Default | A | 4 | 0 | 4 | 4 | 23.89 |
| Default | B | 4 | 2 | 4 | 4 | 23.33 |
| Default | Both | 4 | 4 | 4 | 4 | 23.64 |
| One arena | Neither | 0 | 0 | 0 | 0 | 0.07 |
| One arena | A | 1 | 1 | 0 | 0 | 0.07 |
| One arena | B | 1 | 0 | 0 | 0 | 0.08 |
| One arena | Both | 0 | 0 | 0 | 0 | 0.06 |

The default median step was 11.34 MB for A and 16.94 MB for B. The
midpoint of the two control medians was 11.32 MB. B's median falls
between two distinct patterns. The four paired differences (A minus B)
were −10.62, −0.03, −0.02 and −11.38 MB. For the final eight pairs,
the differences were +0.32, −0.59, +0.58 and +0.55 MB. Both roles
ended well above the 11.86 MB midpoint of the controls. Four passes
per role leave the source of the timing variation open.

With one arena the median step for each mixed assignment was within
0.01 MB of the control midpoint of zero. Both final medians were
within 0.02 MB of the 0.07 MB midpoint. Two mixed runs rose by
16.98 and 15.93 MB at pair 97. Both returned close to baseline in
the final window.

## What changes for admission

Across the eight mixed default runs, **all 256 post-probe samples**
were 22.01–23.92 MB above baseline. Every mixed service reached its
cgroup peak at pair 96. Under default glibc those peaks were
65.96–77.93 MB, compared with 97.51–98.70 MB when both workers ran
large queries. A smaller peak gave little indication of how much
memory would remain resident.

All 8,192 queries completed, with SQL overlap in all 4,096 pairs.
Every pair released all host reservations. Tracked live Rust bytes
matched baseline throughout pairs 97–128. No cgroup peak exceeded
the logical budget and no OOM kills occurred. This experiment leaves
the production ledger and admission rules unchanged.

Process readings cannot tell us which arena held the pages. The
[release-order study](query-release-order-result.md) then varied
which reply dropped first. Two-step rises occurred with both orders
under both worker assignments.

## What the experiment checks

The [burst-length study](query-burst-length-result.md) changed both
workers together. This run kept the same 95 small pairs, varied
each worker's input at pair 96, then ran 32 more small pairs. Both
workers stayed alive on one host. A was dispatched first and its
reply was dropped first, so a role difference could include either
ordering effect. The two query sizes used 196,608 and 393,216 groups,
384 batches and eight sorted rows per key.

Each assignment ran four times under default glibc and four times
with a one-arena cap. We rotated the assignment order and alternated
which allocator ran first. All 32 services used the same new release
build. We used native x86-64 Linux with glibc 2.44 because linux-dev
was unavailable. Each service had a fresh zero-swap cgroup with 64 MiB
above the rounded host limit.

The host kept a 106,393,600 byte budget. The worker now checks the
other worker's actual grant at admission. For a mixed pair the checker
expects 80,900,096 bytes at both query factories and 9,437,184 bytes
after both work grants drop. After dropping A's reply, B holds
3,145,728 bytes if small and 6,291,456 if large. After dropping B's
reply the host should have zero reserved bytes.

All memory changes use anonymous bytes from `/proc/self/smaps_rollup`
after both replies drop. Each service's baseline is its own median for
pairs 25–32. MB values use decimal units. The [plan](evidence/query-single-worker/plan.md)
scores the step from pair 96 to 97 and sustained elevation separately.
The latter requires both the first eight and last eight small pairs
after the probe to reach the cutoff at the median above baseline.
We kept 16 MiB and added 8 MiB to detect a possible half-sized step.
Each measure must qualify in at least three of four passes with at
most one hit in the corresponding small-only control.

[Schedule](evidence/query-single-worker/predictions.json) ·
[Raw observations](evidence/query-single-worker/observations.jsonl) ·
[Checked results](evidence/query-single-worker/report.json) ·
[Comparisons](evidence/query-single-worker/comparisons.json) ·
[Replay instructions](../experiments/query-predictor-round2/README.md#one-large-query-on-either-worker)
