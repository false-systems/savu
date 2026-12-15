# Three passes with 384 batches per query

**The extra pass caught the only budget crossing in 24 runs.** On
pass three, the small workload with the default allocator first exceeded
its 55,406,592-byte budget at pair 78. The peak reached 55,926,784 bytes
at pair 119, an excess of 520,192 bytes. The two earlier passes finished
286,720 and 487,424 bytes below budget.

The most repeatable change came when large queries stopped. With the
default allocator, anonymous memory rose by about 23 MB at **pair 97,
the first small pair after the burst**, on all three passes.

![Anonymous memory after each pair on the three passes. All default runs jump at the return to small queries. The one-arena runs diverge.](evidence/query-sustained-repeat/burst.svg)

## What repeated after a burst

Every burst service ran 32 small pairs, 64 large pairs and 32 more
small pairs. We sampled process anonymous memory after both responses
dropped. The first two numeric columns are single observations, in
decimal MB. The last column compares the medians of small pairs 113–128
and 17–32.

| Allocator | Pass | Last large pair (96) | Next small pair (97) | Change between small windows |
|---|---:|---:|---:|---:|
| Default | 1 | 30.19 | 52.89 | +23.38 |
| Default | 2 | 30.18 | 53.43 | +23.33 |
| Default | 3 | 30.19 | 52.84 | +23.30 |
| One arena | 1 | 54.27 | 54.27 | +24.31 |
| One arena | 2 | 54.67 | 54.67 | +0.06 |
| One arena | 3 | 30.01 | 30.01 | +0.06 |

The small-only controls changed by less than 0.1 MB in every run.
In the [earlier study](query-sustained-result.md), the default allocator
also retained more memory after the burst, with increases of 42.7 and
60.5 MB. Both earlier one-arena runs returned close to baseline.
The new first pass shows that a single arena can also retain substantial
memory. These measurements locate the change in time. They do not
identify which allocations caused it.

## Peaks and throughput

Each cell lists passes one, two and three in order. Peak columns show
the cumulative Linux cgroup charge in decimal MB. Throughput includes
sampling and release. Small-only services had 55.41 MB available and
all others had 106.39 MB.

| Workload | Default peak | One-arena peak | Default queries/s | One-arena queries/s |
|---|---:|---:|---:|---:|
| Small | 55.12 / 54.92 / 55.93 | 53.60 / 53.01 / 53.42 | 91.1 / 87.1 / 90.7 | 83.5 / 78.0 / 83.0 |
| Large | 104.05 / 104.05 / 104.47 | 100.10 / 100.05 / 100.34 | 48.0 / 38.9 / 45.7 | 43.7 / 36.9 / 43.2 |
| Alternating | 103.38 / 103.46 / 103.00 | 100.99 / 99.94 / 100.86 | 65.3 / 56.5 / 59.9 | 56.3 / 54.0 / 59.5 |
| Burst | 102.54 / 103.44 / 102.49 | 100.11 / 100.38 / 100.30 | 56.8 / 51.1 / 56.8 | 53.9 / 44.1 / 53.0 |

**One arena reduced both peak memory and throughput in all 12 matched
comparisons.** Its median paired throughput cost was 7.5%, compared
with 14.4% in the earlier eight comparisons. The two studies used
different sizes and budgets, so those percentages describe the runs
we observed.

The default allocator crossed the budget in one of 12 services here
and five of eight earlier. Neither study saw a crossing with one arena.
All first pairs fit. All new runs met the predeclared threshold of less
than 4 MiB of peak growth after pair 64. Even the run that crossed the
budget met that threshold. A nearly flat peak offers little protection
when the remaining margin is smaller still.

## What changed and what stayed fixed

We used the identical release executable from the earlier study and
reduced each query from 448 to 384 full batches. Small queries used
196,608 groups instead of 229,376. Large queries used 393,216 instead
of 458,752. Each key still occurred eight times in sorted order.
The lower counts avoid the last [table expansion](query-overlap-result.md).
The observed engine peaks fell to 7,897,088 and 15,794,176 bytes while
the Arrow output buffer capacities stayed the same. Row counts fell
14.3% and the computed budgets fell about 30–31%.

All 6,144 queries completed correctly. The same two workers executed
128 consecutive pairs in each service. All 3,072 pairs overlapped during
SQL execution and released all host reservations. No post-release
cgroup reading exceeded the logical budget. No OOM kills occurred.
Each service had zero swap and 64 MiB above its rounded logical budget.
We used native x86-64 Linux with glibc 2.44 because the linux-dev VM
was unavailable. These runs do not establish physical safety.

The [burst-position study](query-burst-position-result.md) moved the
return to pairs 81, 97 and 113. With default glibc the jump followed
the return in 11 of 12 runs and appeared in none of the 36 controls.

[Plan](evidence/query-sustained-repeat/plan.md) ·
[Schedule](evidence/query-sustained-repeat/predictions.json) ·
[Raw observations](evidence/query-sustained-repeat/observations.jsonl) ·
[Checked results](evidence/query-sustained-repeat/report.json) ·
[Comparisons](evidence/query-sustained-repeat/comparisons.json) ·
[Replay instructions](../experiments/query-predictor-round2/README.md#three-passes-at-smaller-group-counts)
