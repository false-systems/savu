# The memory jump moves with the first small pair

With default glibc, moving the end of the burst moved the memory jump.
**11 of 12 returns to small queries** raised process anonymous memory
by at least 16 MiB in one pair. **None of 36 control readings** crossed
that threshold. Pair 97 produced four jumps when it was the switch
and zero in the 12 runs where it was a control.

![The default allocator had 3, 4 and 4 jumps at returns 81, 97 and 113. One arena had none. All 12 default runs stayed elevated in both windows.](evidence/query-burst-position/jumps.svg)

## A step and a sustained increase

The table shows the change from the last large pair to the first small
pair in decimal MB. We [set the threshold](evidence/query-burst-position/plan.md)
at 16 MiB (16.78 MB) before running. Each return position needed at
least three hits in four passes. Each other cell, including all three
probes in the no-return schedule, could have at most one hit in four.

| Allocator | Return at pair | Pass 1 | Pass 2 | Pass 3 | Pass 4 | Hits |
|---|---:|---:|---:|---:|---:|---:|
| Default | 81 | 11.39 | 22.68 | 23.31 | 23.27 | 3/4 |
| Default | 97 | 23.27 | 22.74 | 22.73 | 23.25 | 4/4 |
| Default | 113 | 22.67 | 23.29 | 23.85 | 22.65 | 4/4 |
| One arena | 81 | 0 | 0 | 3.15 | 3.15 | 0/4 |
| One arena | 97 | 0 | 3.15 | 0 | 0 | 0/4 |
| One arena | 113 | 0 | 0 | 0 | 0 | 0/4 |

The one default miss explains why we also measured persistence. On the
first pass with a return at 81, the eight small pairs before the burst
had a median of 30.13 MB. Memory had already reached 42.70 MB by pair
80. Pair 81 took it to 54.10 MB. The step was only 11.39 MB, yet the
first eight small pairs after the burst were 23.97 MB above baseline
at the median.

Across all 12 default runs, the first eight small pairs had medians
22.71–23.97 MB above their own pre-burst baselines. The final eight
were 23.28–24.57 MB above. Looking beyond the planned windows, **every
one of the 384 post-burst readings** was 22.68–24.58 MB above baseline,
including tails as long as 48 pairs.

With one arena, neither the 12 returns nor the 36 controls showed a
qualifying jump. Three runs still had elevated first-eight medians.
Only one remained elevated in the final eight. In that run, anonymous
memory was already at 56.00 MB on the last large pair and stayed there
on the first small pair.

## What the host can infer

All 8,192 queries completed. SQL execution overlapped in all 4,096 pairs.
The host returned to zero reservations after each pair. With either
allocator, tracked live Rust bytes after every post-burst small pair
equaled their pre-burst median. The default allocator showed three
arenas at the end of every service. The capped runs showed one.

The host can reuse the logical grant while the process still has more
anonymous memory resident. The allocator setting makes a difference
here, but these observations cannot tell us which allocations kept the
pages resident. The [length study](query-burst-length-result.md)
then held the return at pair 97 and found that one large pair was
enough to reproduce the jump on all four default passes.

No cgroup peak exceeded the 106,393,600-byte logical budget. The highest
peaks were 104.10 MB with default glibc and 101.36 MB with one arena.
There were no OOM kills. These observations establish no general safety
margin.

## How to read the test

Each of the 32 fresh services ran 128 pairs of concurrent SQL queries
on the same two workers and host. We moved a run of 64 large pairs
among 64 small pairs. All queries used 384 full batches, eight sorted
rows per key and either 196,608 or 393,216 groups. We varied the order
over four passes and alternated which allocator ran first. All four
schedules used the same new release build, including the schedule from
the [earlier study](query-sustained-repeat-result.md).

We read anonymous memory from `/proc/self/smaps_rollup` after dropping
both replies. We scored the change from the previous pair at **all
three** probes in every run. When the burst ended at 128, the service
had no return to small pairs. All three probes then fell within the
burst. The 36 control readings per allocator include repeated measures
within services. The rule is a descriptive check on this workload.

We ran on native x86-64 Linux with glibc 2.44 because the linux-dev VM
was unavailable. Each service had a fresh zero-swap cgroup with 64 MiB
above the rounded host budget. The experiment leaves production
admission and the ledger unchanged.

[Plan](evidence/query-burst-position/plan.md) ·
[Schedule](evidence/query-burst-position/predictions.json) ·
[Raw observations](evidence/query-burst-position/observations.jsonl) ·
[Checked results](evidence/query-burst-position/report.json) ·
[Comparisons](evidence/query-burst-position/comparisons.json) ·
[Replay instructions](../experiments/query-predictor-round2/README.md#moving-the-burst)
