# The peak difference was visible before either reply dropped

We ran the full release-order experiment three more times, at **320,
447 and 448 batches per query**. With default glibc, within each size,
every two-step rise had a higher cgroup peak than every delayed rise.
The difference was visible while both replies were still held, before
the controller released either one. The order of the drops cannot
explain that earlier separation.

The bigger change came at the [table-growth boundary](query-overlap-result.md).
Adding one batch from 447 to 448 raised the median extra anonymous
memory in the final window from **23.82 to 41.95 MB**. The measured
large-query engine peak rose from 15.79 to 23.13 MB. The host grant
also changed. These measurements do not identify which allocations
kept pages resident.

![Cgroup peaks before release form separate groups for two-step and delayed rises with default glibc at all three sizes. The final window rises sharply at 448 batches.](evidence/query-release-repeat/sizes.svg)

## Peak ranges under default glibc

Each row covers 16 services. The gap is the lowest two-step peak minus
the highest delayed peak, computed in bytes before rounding. The last
column shows the median change in anonymous memory across services.

| Batches | Small / large groups | Two-step peaks (MB) | Delayed peaks (MB) | Gap (MB) | Final eight above baseline (MB) |
|---:|---:|---:|---:|---:|---:|
| 320 | 163,840 / 327,680 | 68.88–71.23 (11) | 59.29–60.24 (5) | 8.64 | 23.43 |
| 447 | 228,864 / 457,728 | 83.16–84.13 (8) | 71.27–72.30 (8) | 10.86 | 23.82 |
| 448 | 229,376 / 458,752 | 110.69–112.79 (10) | 91.56–92.29 (6) | 18.40 | 41.95 |

All 48 default services showed sustained elevation. Every one of
their 1,536 post-probe samples was at least 16 MiB above baseline.
These are repeated observations from the same services.

The **current** reading while replies were held gave a different
picture. At 320 and 447 batches, process anonymous memory was higher
in all two-step runs than in any delayed run of that size. At 448,
two of the ten two-step runs were already down to 54.92 and 55.51 MB
while both replies were held. The other eight were above 92 MB.
All six delayed runs were near 72.46 MB. The cumulative peak preserved
a distinction that a single current reading missed.

## What repeated when we reversed the order

The [plan](evidence/query-release-repeat/plan.md) required at least
three two-step rises in four passes for one release order and at most
one in four for the opposite order, under **both** worker assignments.
The table gives two-step counts out of four with default glibc.

| Batches | A large, large first | A large, small first | B large, large first | B large, small first |
|---:|---:|---:|---:|---:|
| 320 | 3 | 4 | 1 | 3 |
| 447 | 3 | 1 | 3 | 1 |
| 448 | 2 | 2 | 2 | 4 |

Only 447 met the reply-size rule. That association did not repeat at
the other sizes, and the 447 peak ranges had already separated before
the first drop. No size met the rule for releasing worker A or worker
B first across both assignments.

## One arena

With glibc capped at one arena, one of 48 services met the sustained
threshold. At 448 batches it ended 39.99 MB above baseline. A separate
320-batch service ended 20.41 MB above baseline after a late rise, but
its first eight pairs were only 4.20 MB above baseline.

| Batches | Two-step | Delayed | Other | Sustained | Median final change (MB) |
|---:|---:|---:|---:|---:|---:|
| 320 | 1 | 1 | 14 | 0 | 0.07 |
| 447 | 2 | 0 | 14 | 0 | 0.11 |
| 448 | 0 | 3 | 13 | 1 | 0.09 |

At 320, the only two-step peak was 67.62 MB and the only delayed peak
was 68.91 MB. That ordering reverses the default result. The other
sizes lacked one of the classes, so the range comparison is inconclusive.
Neither order rule held with one arena.

## Verification and interruption

The 96 saved services completed 24,576 queries. SQL execution overlapped
in all 12,288 pairs. Every pre-release reservation matched both response
grants, every intermediate balance matched the remaining reply, and
every pair finished at zero reserved bytes. The tracked live Rust bytes
after release were unchanged from pair 95 through 97. All 96 services
had reached their final cgroup peak before the pair 96 drops. No
recorded peak exceeded its logical budget and no OOM kills were recorded.
These runs establish no general safety margin.

The runner exited with status 143 after saving 51 services. Service 52
had started but produced no record. We preserved and verified the
original prefix and [documented a replacement](evidence/query-release-repeat/interruption.md)
before resuming. This deviates from the no-retry plan. Excluding the
replacement alone or both services in the affected comparison leaves
a positive 8.72 MB gap at 320 batches. Excluding both leaves ten
two-step and four delayed runs, all sustained. The other two sizes
are unaffected.

The [follow-up traces](query-execution-phases-result.md) locate the
peak gap during execution and measure the small worker's work release
separately from reply release.

## Protocol and limits

We repeated the [release-order experiment](query-release-order-result.md)
three times with different numbers of full batches. Within each size,
32 services cover both worker assignments, both drop orders, both
allocator settings and four passes. Each comparison kept the large
query on the same worker and ran both drop orders in adjacent fresh
services. We rotated the leading size to spread the comparisons over
the run. Each service kept its host and two workers for 128 pairs of
overlapping queries. Only pair 96 mixed one large query with one small
one. Dispatch and collection always ran A then B.

Small batches held 4,096 rows and large batches 8,192. Each key occurred
eight times in sorted order. The host limit covered two of the large
grants. Each service ran on native x86-64 Linux with glibc 2.44, in a
fresh zero-swap cgroup with 64 MiB above the rounded host limit.

The new sample at pair 96 comes after both workers finish and before
either reply drops. It includes the cumulative cgroup peak, current
cgroup charge, process anonymous memory and host reservations. The
extra read can influence timing. We used one executable across the
three sizes and treated the earlier run as historical.

A two-step rise needs at least 8 MiB increases in post-release
anonymous memory from pair 95 to 96 and from 96 to 97. A delayed rise
needs an absolute first change below 8 MiB and a second increase of
at least 16 MiB. Other outcomes stay separate. Sustained elevation
requires both the first eight and last eight small pairs after 96 to
reach at least 16 MiB above baseline at the median. Each service's
baseline is the median of pairs 25–32. MB values are decimal.

[Plan](evidence/query-release-repeat/plan.md) ·
[Schedule](evidence/query-release-repeat/predictions.json) ·
[Raw observations](evidence/query-release-repeat/observations.jsonl) ·
[Checked results](evidence/query-release-repeat/report.json) ·
[Comparisons](evidence/query-release-repeat/comparisons.json) ·
[Replay instructions](../experiments/query-predictor-round2/README.md#release-order-at-three-sizes)
