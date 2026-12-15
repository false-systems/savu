# Two admitted COUNT queries in parallel

**Keep the default allocator for this workload.** With two queries
running together, one glibc arena cost 15.5% of throughput at 229,376
groups and 13.8% at 458,752 groups. The corresponding median savings
in peak Linux charges were 972,800 and 2,326,528 bytes. One arena was
slower in 21 of 24 concurrent comparisons, including every large pair.

The [previous experiment](query-arenas-result.md) found a substantial
peak reduction when sequential execution moved from the main thread to
workers. Here both queries ran on fresh workers. The smaller savings
and higher service times argue against a process-wide one-arena default.

![One arena reduced concurrent throughput in 21 of 24 comparisons. Serial measurements fell on both sides of zero.](evidence/query-parallel/throughput.svg)

## What changed when SQL overlapped

With the default allocator, parallel pairs completed about **1.61 times
as many queries per second** as serial pairs at both sizes. Each worker
spent about 23–24% longer serving its query. With one arena the throughput
gain fell to 1.36–1.38 times and service time rose by 43–45%. Parallel
execution improved throughput in all 48 matched comparisons.

Each row below summarizes 12 processes with two requests each. Service
time runs from worker start through admission, input construction, SQL
and response encoding. Pair time includes dispatch and both joins.
Serial service time excludes the second request's wait for dispatch.
Throughput is two divided by pair time. All columns after the setting
are medians, with decimal MB for the whole cgroup peak.

| Groups | Execution | Arenas | Queries/s | Service (ms) | Pair (ms) | Peak (MB) |
|---:|---|---|---:|---:|---:|---:|
| 229,376 | Serial | Default | 35.6 | 25.9 | 56.2 | 43.1 |
| 229,376 | Serial | One | 36.5 | 25.6 | 54.8 | 43.0 |
| 229,376 | Concurrent | Default | 58.1 | 34.0 | 34.4 | 72.4 |
| 229,376 | Concurrent | One | 50.2 | 39.0 | 39.9 | 71.2 |
| 458,752 | Serial | Default | 19.4 | 49.4 | 103.3 | 83.1 |
| 458,752 | Serial | One | 19.8 | 49.9 | 101.1 | 82.8 |
| 458,752 | Concurrent | Default | 31.3 | 62.9 | 63.8 | 139.9 |
| 458,752 | Concurrent | One | 27.5 | 70.9 | 72.7 | 136.9 |

We calculated ratios and peak differences within each matched block
before taking their medians. That gives different numbers from dividing
or subtracting the table medians. Under concurrency, one arena increased
mean worker service time by 17.7% and 16.0% respectively. The serial
controls showed a small throughput gain with one arena and mixed results
across repetitions. We did not measure allocator lock waits directly.

## Evidence of parallel work

The [worker](../experiments/query-predictor-round2/examples/enforce/parallel.rs)
used separate threads and single-thread runtimes. After each worker
obtained its full grant, the concurrent workers exchanged acknowledgments
before building input. We timed physical plan collection separately on
each thread. The two intervals overlapped for at least 99.48% of the
shorter interval in every concurrent run. No serial intervals overlapped.

In all 48 concurrent runs, the sum of the two workers'
[Linux scheduler CPU times](https://docs.kernel.org/scheduler/sched-stats.html)
exceeded 1.81 times the wall span from the first collection start to the
last finish. That provides evidence of simultaneous CPU work. glibc
reported three arenas under the concurrent default, two under the serial
default and one in every capped process.

## What the host can rely on

All 192 queries returned correct keys and counts. Both responses stayed
charged through the joins. Releasing one returned exactly one response
grant, and releasing the second brought the balance to zero. No OOM
kills occurred.

The shared logical budget covered **two full grants** in every run.
At 229,376 groups the largest cgroup peak was 73,146,368 bytes against
79,554,592 available. At 458,752 groups it was 140,320,768 against
154,658,848. These results do not establish an OOM guarantee. Each
zero-swap service had 64 MiB above the rounded logical budget.

This study used an optimized release build on native x86-64 Linux with
glibc 2.44. The linux-dev VM was unavailable. Earlier runs used a
different build and budget. The instrumented allocator counted Rust
allocations in every condition. Each process began cold and ran one
pair with sorted Int64 keys, one partition per query and no spill.
These brief runs cannot predict sustained throughput or tail latency.
The next test should keep the workers alive across repeated pairs and
measure whether idle memory stabilizes as the host reuses its grants.

The [sustained study](query-sustained-result.md) ran 128 pairs per
service. Five default-allocator services crossed their logical budgets
after a first pair that fit.

[Plan](evidence/query-parallel/plan.md) ·
[Schedule](evidence/query-parallel/predictions.json) ·
[Raw observations](evidence/query-parallel/observations.jsonl) ·
[Checked results](evidence/query-parallel/report.json) ·
[Comparisons](evidence/query-parallel/comparisons.json) ·
[Replay instructions](../experiments/query-predictor-round2/README.md#two-admitted-queries-in-parallel)
