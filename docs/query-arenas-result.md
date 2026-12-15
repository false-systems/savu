# Does one glibc arena reduce the cost of switching threads?

The [thread placement study](query-retention-result.md) found an extra
20.5–40.2 MB at peak when the first query ran on the main thread and
the next two ran on fresh workers. We tested whether keeping allocations
in a single glibc arena would reduce that increase.

**One arena removed most of the extra peak in all four mixed runs.**
Peak cgroup charges fell by 20.7 MB at 229,376 groups and 38.0 MB at
458,752 groups. Peak live Rust growth matched byte for byte within all
16 pairs. All 96 queries completed, returned correct results and released
their reservations. No OOM kills occurred.

![Mean peak Linux charges by placement and arena setting. The largest change was in the large mixed runs, from 126.0 to 87.9 MB.](evidence/query-arenas/peaks.svg)

## What the controls tell us

The mixed run placed the first query on the main thread and the next
two on fresh workers. The fresh control placed all three on fresh workers.
The gap is the mixed peak minus the fresh peak under the same allocator
setting. The last column isolates the change in the mixed run itself.
All entries are bytes.

| Groups | Pass | Default gap | One-arena gap | Reduction in mixed peak |
|---:|---:|---:|---:|---:|
| 229,376 | 1 | 21,422,080 | 393,216 | 20,656,128 |
| 229,376 | 2 | 21,065,728 | 417,792 | 20,701,184 |
| 458,752 | 1 | 40,398,848 | 2,170,880 | 38,027,264 |
| 458,752 | 2 | 38,678,528 | 2,252,800 | 38,035,456 |

With the default setting, glibc reported one arena when every query
ran on the main thread and two whenever workers participated. All 16
capped processes reported one arena. The peak change for each of the
other three placements was under 1.7 MB in either direction. All four
predeclared comparisons passed at both sizes on both passes.

This supports separate allocator arenas as a major contributor to the
switching cost on this build. **Every Linux peak still exceeded the
logical host grant.** The largest excess fell from 41,454,576 bytes with
the default allocator to 3,419,120 bytes with one arena. These are sample
maxima. Neither establishes a physical safety margin.

## What remained after release

The large reused-worker case shows why the peak and the idle footprint
need separate checks. We measured anonymous bytes above the process
baseline 500 ms after all replies dropped and all workers joined. Then
we ran the same [trim probe](query-retention-result.md#after-the-last-release)
as in the placement study and measured again after 250 ms.

| Pass | Setting | Cgroup peak | Idle anonymous growth | Anonymous growth after trim |
|---:|---|---:|---:|---:|
| 1 | Default | 87,498,752 | 62,492,672 | 16,424,960 |
| 1 | One arena | 87,613,440 | 80,273,408 | 221,184 |
| 2 | Default | 87,384,064 | 62,488,576 | 16,420,864 |
| 2 | One arena | 87,736,320 | 80,273,408 | 233,472 |

With one arena the process retained about **17.8 MB more** before trim
on both passes. After trim it retained about 16.2 MB less. The allocator
setting alone did not deliver the post-trim footprint. The probe ran
after execution, so it could not prevent the earlier peak.

## What to test next

Keep the allocator choice experimental. No two SQL queries ran in
parallel here. Next, run two admitted queries concurrently against a
shared host, with enough budget for both. Compare peak charges, elapsed
time and throughput under both settings to measure the cost of making
active workers share one arena.

The [parallel SQL experiment](query-parallel-result.md) ran that comparison.
With two active workers, one arena reduced median paired throughput by
13.8–15.5% and saved about 1.0–2.3 MB at peak.

## What changed between runs

The [launcher](../experiments/query-predictor-round2/examples/enforce/arenas.rs)
replaced itself in each isolated service, clearing inherited allocator
settings in both cases. In one process per pair it set
[`glibc.malloc.arena_max=1`](https://sourceware.org/glibc/manual/latest/html_node/Memory-Allocation-Tunables.html)
before starting the worker. After the final memory measurement, the worker
captured [glibc's arena report](https://man7.org/linux/man-pages/man3/malloc_info.3.html).
That report gives the arena count at the end of the run.

We ran each pair back to back with the same executable. On the second
pass we reversed the order of the settings and the thread placements.
Each process ran three sequential queries. Every query counted eight
copies of each non-null Int64 key with one partition and spill disabled.
The host held one earlier response during the second and third queries.
The main thread dropped every response. We checked thread identities,
reservations, result contents and buffer capacities in every process.

The host granted 43,447,312 bytes at 229,376 groups and 84,669,456 bytes
at 458,752 groups. Each service had zero swap and a physical limit 64 MiB
above the rounded host budget. We used native x86-64 Linux with glibc
2.44 because the linux-dev VM was unavailable. All allocator settings
were confined to the experiment processes.

[Plan](evidence/query-arenas/plan.md) ·
[Schedule](evidence/query-arenas/predictions.json) ·
[Raw observations and arena reports](evidence/query-arenas/observations.jsonl) ·
[Checked results](evidence/query-arenas/report.json) ·
[Comparisons](evidence/query-arenas/comparisons.json) ·
[Replay instructions](../experiments/query-predictor-round2/README.md#one-glibc-arena)
