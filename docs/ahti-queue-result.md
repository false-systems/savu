# Four clients sharing the Ahti query pool

**A one-slot queue was the best choice for this workload when every
answer mattered.** It returned all 128 correct results at 5.65 answers
per second. The Savu queue returned 127 at 2.05 per second with similar
peak growth. Two slots delivered 9.51 answers per second but lost 12
requests to query memory limits.

Four clients each submitted four requests per burst. We ran eight
bursts per policy on one plain release server. Each query counted
distinct payloads in the same range of 131,072 out of one million rows.
The driver checked every successful answer against that exact count.

| Policy | Correct | HTTP 507 | Correct/s | Queue p95 | Successful latency p95 | Median peak growth |
|---|---:|---:|---:|---:|---:|---:|
| Immediate, four slots | 70/128 | 58 | 9.67 | 0.1 ms | 350 ms | 587.3 MiB |
| One slot | 128/128 | 0 | 5.65 | 615 ms | 821 ms | 326.4 MiB |
| Two slots | 116/128 | 12 | 9.51 | 261 ms | 465 ms | 451.0 MiB |
| Savu FIFO | 127/128 | 1 | 2.05 | 5,082 ms | 5,272 ms | 329.8 MiB |

Throughput divides correct answers by total burst time, including
waits and errors. The latency column includes queue time for successful
requests. There were no retries of failed SQL, HTTP 429 responses or
queue expirations. When a request fails quickly, the same client can
submit its next request sooner. These are closed-loop burst rates.
The cost of retrying failed work in production remains unmeasured.

![Useful throughput, reliability, queue delay and peak charge by policy](evidence/ahti-queue/throughput.svg)

## Why the guarded queue was slow

The dispatcher waited with work queued and **no query running for
37.84 of its 62.08 seconds (60.9%)**. That counts time between a
Savu deferral with zero pending permits and the next decision,
including polling. The longest single request waited 6.38 seconds.

A single successful calibration call raised total charge by 201.6 MiB.
We asked Savu to reserve 224 MiB per request. At the start of each
burst we allowed 512 MiB of growth over the current cgroup charge.
This left room for two initial permits. Once the rise exceeded 288 MiB,
even an empty set of permits could leave too little headroom for the
next request. Pages retained after completion might have been reusable.
The guard had no proof that an incoming query would reuse them.

The previous [paired study](ahti-admit-result.md) used 384 MiB of
growth room and a 368 MiB request estimate for a much larger query
that always failed. This experiment used a smaller query and enough
room for two overlapping estimates. The policies within this run used
the same store, SQL and 512 MiB comparison threshold.

## Why a guarded query still failed

In block seven Savu granted two permits totaling 448 MiB. The calls
started about 2 ms apart. Ahti returned HTTP 507 for the first after
189 ms and the correct answer for the second. Its counters recorded
a query memory-limit error. Sampled growth over the entire burst was
324 MiB, below the physical growth budget.

Ahti's separate 256 MiB query pool had its own admission decisions.
The external dispatcher checked cgroup room and outstanding physical
promises. It had no reservation in that query pool. The initial
calibration also showed variable outcomes with concurrency. One and
two calls succeeded at this range, but only three of four simultaneous
calls succeeded. The [calibration records](evidence/ahti-queue/report.json)
include both a failed LIMIT-based approach and the record-ID ranges.

## What held up across blocks

* The Savu queue completed more queries and used less peak growth than
  immediate dispatch in all eight matched blocks. It was slower in all
  eight. Immediate dispatch crossed the experimental growth threshold
  in every burst. None of the other policies crossed it.
* The one-slot queue beat Savu on throughput in every block. Savu had
  lower peak growth than one slot in three of eight blocks. The worst
  sampled increase was 335.5 MiB for one slot and 347.2 MiB for Savu.
* Each policy ran twice in each position. The server and guard shared
  a 6 GiB cgroup with zero swap. No cgroup limit hits or OOM events
  occurred. Sampling may miss brief spikes. The largest interval between
  sample times was 16 ms. Final SQL count and readiness checks passed.

For the next experiment, keep the one-slot queue as the reliability
baseline. Compare a mix of small and heavy queries and measure how long
small requests sit behind heavy ones. Record Ahti's logical pool
occupancy alongside physical headroom before changing the grant policy.

[Workload and replay](../experiments/ahti-queue/README.md) ·
[Computed results](evidence/ahti-queue/report.json) ·
[Compressed trace](evidence/ahti-queue/trials.jsonl.gz)
