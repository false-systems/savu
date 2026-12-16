# Ahti at 100 million records

**Ahti accepted 100 million occurrences and returned the exact SQL count.
The longest gap between write acknowledgements was 134 seconds.** All
130 point lookups started during that gap succeeded. A client that has to
keep up with a steady stream of incoming events needs to handle long
pauses, even though the last 90 million rows averaged 22,469 rows/s.

This was one growing plain release server on a shared Linux machine.
Four gRPC writers sent batches of up to 1,024 rows while one HTTP reader
looked up previously accepted records. We paused writes at each milestone
for a separate four-reader test. There was no Savu instrumentation.

## What the clients saw

| Rows in store | New rows/s | Batch p99 | Longest gap between acknowledgements | Median lookup during writes | Peak server memory so far |
|---:|---:|---:|---:|---:|---:|
| 1M | 45,236 | 192 ms | 0.21 s | 24 ms | 1.19 GiB |
| 10M | 28,725 | 307 ms | 14.10 s | 85 ms | 3.26 GiB |
| 100M | 22,469 | 500 ms | 134.20 s | 485 ms | 4.30 GiB |

Each row covers the increment since the previous milestone. The first
starts after a 512-row seed. Throughput includes retries and time spent
waiting. Batch percentiles cover successful RPCs only. Across all three
increments, 4,243 of 4,243 lookups succeeded. The server cgroup had a
6 GiB limit and zero swap. Linux reported no memory-limit hits, OOM
events or OOM kills.

![Write rate, median lookup latency and host CPU activity by million rows](evidence/ahti-scale/scale.svg)

## What happened when writes stopped

The [earlier driver](evidence/ahti-scale/no-retry.py.txt) stopped on the
first write error. At 19,081,856 acknowledged records, all four writers
reported that the hot tier was full. Ahti checks this condition before
writing the batch to the WAL in `ahti-store/src/record_store.rs` at the
pinned revision. We started over with the same server limits and added
bounded retries for that refusal alone.

* **Recovery.** In the complete run, 16 batches needed retries. All
  eventually succeeded. The 168 refused attempts covered 172,032 row
  attempts, matching both Ahti's storage backpressure and append failure
  counters. The first refusal came before 10M. There is no single row
  count at which the hot tier fills.
* **Longest pause.** After 77,481,600 acknowledgements there were 120
  refusals in 134.20 seconds. Six consecutive samples showed 755,712 hot
  rows occupying 538,013,808 bytes, just above the 512 MiB threshold,
  and 1,131 cold files throughout. The median lookup took 634 ms during
  this period. Writes resumed after the hot row count fell.
* **Checkpoint timing.** During the 10M to 100M load, 33 of 44 gaps
  longer than one second ended in the roughly 20-second intervals in
  which a checkpoint completed. Those intervals covered 17% of load
  time. The longest gap spanned several samples and ended outside such
  an interval. These observations cannot isolate WAL compaction,
  rollover, scheduling or the writers' own backoff as the cause.

## Concurrent reads

Three clients looked up random record IDs while a fourth repeatedly
counted all occurrences. Each client waited for a response before
starting its next query. We issued work for 60 seconds and allowed
outstanding requests to finish.

| Rows | Successful point reads | Busy (HTTP 429) | Point p50 | Point p99 | Successful counts | Isolated count before concurrency |
|---:|---:|---:|---:|---:|---:|---:|
| 1M | 4,179 | 16 | 41 ms | 97 ms | 86 | 0.55 s |
| 10M | 1,526 | 11 | 112 ms | 232 ms | 9 | 8.45 s |
| 100M | 301 | 0 | 610 ms | 828 ms | 2 | 59.56 s |

All successful SQL responses matched the requested ID or exact count.
At 100M the two concurrent counts took 54.60 and 56.14 seconds. The
second finished after the request window closed. Including that drain,
the phase lasted 110.74 seconds. Two observations cannot establish tail
latency. The isolated count finished less than half a second below the
configured 60-second timeout.

One separate `COUNT(DISTINCT payload)` at each size returned HTTP 507.
Ahti classified each as a query memory-limit error. A subsequent lookup
succeeded each time. This workload has a distinct payload per record,
a 256 MiB query pool and no spill. The observed limits apply to that
combination.

## How far this result travels

The host was busy for 34%, 69% and 76% of the respective load phases,
including the experiment. The wall clock jumped forward twice during
the final load. Rates and gaps use monotonic elapsed time, excluding
those jumps. The 90M-row increment took 4,005.55 measured seconds.
The graph shows pronounced variation within that increment. Dataset
size alone cannot explain the changes. The test used loopback,
compressible synthetic JSON and four disjoint sequential ID ranges.
It does not establish a production latency guarantee or a sustainable
arrival rate for an open-ended queue.

The most useful next test would hold the arrival rate fixed and trace
checkpoint start and finish, WAL compaction, hot-tier rollover and
queue depth together. Measure time to drain the backlog after a stall.

[Run or replay the experiment](../experiments/ahti-scale/README.md) ·
[Computed results and binary hashes](evidence/ahti-scale/report.json) ·
[Checksums](evidence/ahti-scale/manifest.sha256)
