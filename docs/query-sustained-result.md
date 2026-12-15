# A cold pair missed five later memory peaks

**All 16 services stayed within their logical host budget on the first
pair. Five crossed it later.** All five used the default allocator.
Both large-only runs crossed, at pairs 23 and 55. The largest excess
was 12,220,384 bytes. None of the eight one-arena runs crossed, and all
eight processed fewer queries per second than their matched defaults.

The [previous study](query-parallel-result.md) showed a throughput
advantage for the default allocator on a single pair. We kept each
host and both worker threads alive for 128 pairs to see whether that
advantage came with a longer-term memory cost.

![Both large default runs crossed the host budget. When small queries resumed after a burst, anonymous memory remained elevated under the default allocator.](evidence/query-sustained/memory.svg)

## What happened between pairs

All 4,096 queries returned the expected results. Each pair held two
responses, released them in order and returned the host balance to
zero before the next dispatch. Live Rust growth after release stayed
below 63 KB, varying by at most 192 bytes within a service. The largest
observed Rust peak was 129,693,372 bytes. The Rust observer measures
live allocation growth from the service baseline. Linux charges the
entire cgroup.

No post-release sample of `memory.current` exceeded the logical budget.
For example, the first burst run showed 53,198,848 bytes after pair 48
and 53,862,400 after pair 49. Between those readings the cumulative
Linux peak rose from 148,582,400 to **163,491,840 bytes**, crossing the
154,658,848-byte budget. A check of the idle charge alone would have
missed that excursion.

The table gives the two passes in order. Peak columns are cumulative
cgroup peaks in decimal MB. Throughput includes sampling and release.

| Workload | Default peak | One-arena peak | First crossing, default | Default queries/s | One-arena queries/s |
|---|---:|---:|---|---:|---:|
| Small | 77.8 / 77.9 | 75.7 / 75.1 | Neither | 74.8 / 71.7 | 69.5 / 63.9 |
| Large | 166.5 / 166.9 | 145.0 / 144.9 | 23 / 55 | 44.0 / 40.7 | 35.3 / 33.2 |
| Alternating | 166.9 / 166.2 | 144.6 / 144.8 | 40 / 70 | 58.4 / 56.4 | 42.2 / 49.7 |
| Burst | 166.3 / 147.9 | 144.8 / 144.4 | 49 / none | 49.5 / 49.6 | 42.1 / 42.6 |

## Did memory stabilize?

In 15 of 16 services, the cumulative peak grew by less than 4 MiB from
pair 64 to pair 128. The exception was the second alternating default
run. Its peak grew by 18,313,216 bytes in that interval.

Post-release anonymous memory showed a different pattern. We compared
the medians for pairs 17–32 and 113–128. Ten services changed by less
than 4 MiB in absolute value. The clearest effect was in the burst
workload, where both windows contained identical small queries with
64 large pairs in between.

| Setting | Pass | Before burst (bytes) | After burst (bytes) | Change (bytes) |
|---|---:|---:|---:|---:|
| Default | 1 | 34,381,824 | 94,920,704 | +60,538,880 |
| Default | 2 | 34,390,016 | 77,123,584 | +42,733,568 |
| One arena | 1 | 34,209,792 | 34,248,704 | +38,912 |
| One arena | 2 | 34,193,408 | 34,254,848 | +61,440 |

Small-only controls changed by less than 70 KB on both settings.
The history of larger requests mattered even though the same small
workload resumed and live Rust growth returned to its earlier level.
These observations support a retention effect. They cannot establish
a leak or an upper bound on future growth.

## Decision and scope

The default allocator remains the faster choice here. On the large
workload, one arena lowered the peak by 21.5–22.0 MB and cost 18–20%
of throughput. Neither setting establishes a safe physical limit.
The next test should replay an admission policy against individual
pair peaks, recording both unsafe admissions and unnecessary refusals.
That requires a separate peak measurement for each interval because
a cumulative high-water mark hides later, smaller excursions.

The [three-pass repeat](query-sustained-repeat-result.md) used 384
batches per query. Only the extra pass caught a budget crossing.
In all three default-allocator burst runs, retained anonymous memory
jumped when the first small pair followed the large queries.

The [worker](../experiments/query-predictor-round2/examples/enforce/sustained.rs)
used an optimized Linux x86-64 build with glibc 2.44. The linux-dev VM
was unavailable. Each pair ran concurrent non-null Int64 COUNT queries,
one partition each, without spill. The same two threads created fresh
runtimes and engine pools for each pair. The shared host stayed fixed
at twice the largest query grant, 79,554,592 bytes for small-only and
154,658,848 otherwise. Small and large used 229,376 and 458,752 groups.
Alternating and burst runs contained the same number of each size.

All 2,048 pairs overlapped during physical execution. Summed worker CPU
time exceeded 1.1 times the collection wall span for every pair. No
explicit heap trim ran. Each service had zero swap and 64 MiB above its
rounded logical limit. There were no OOM kills. Production is unchanged.

[Plan](evidence/query-sustained/plan.md) ·
[Schedule](evidence/query-sustained/predictions.json) ·
[Raw observations](evidence/query-sustained/observations.jsonl) ·
[Checked results](evidence/query-sustained/report.json) ·
[Comparisons](evidence/query-sustained/comparisons.json) ·
[Replay instructions](../experiments/query-predictor-round2/README.md#sustained-execution)
