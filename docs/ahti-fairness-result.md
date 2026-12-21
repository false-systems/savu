# Who gets the next permit?

**Alternating turns kept either side from being passed over twice in a
row in these runs. Oldest-first usually shortened the longest SQL queue
wait, but more than doubled median worker completion time compared
with independent retries.** The choice depends on whose wait matters.

All 54 bursts finished before the 45-second admission cutoff. Ahti
returned the correct distinct count of 131,072 on all 864 calls. The
worker touched and released 198 mappings. The largest sampled rise
was **491.1 MiB** against a 512 MiB experimental growth budget. Neither
sampler saw a crossing. There were no SQL errors, kernel memory-limit
hits or OOM events. Ahti passed readiness with one million rows.

## What each policy bought

We extended the [chunk study](ahti-chunks-result.md) with three ways
to choose who can ask the same Savu guard for the next physical permit.
Retry lets the two threads compete. Alternate favors the side opposite
the last grant. Oldest favors the earlier queue entry, with a new age
for each worker chunk. When one side already has a permit, the other
can ask to run alongside it under all three policies.

| Policy | SQL latency p95 | Longest SQL wait¹ | Longest chunk wait¹ | Worker elapsed¹ | Both done¹ | Answers/s |
|---|---:|---:|---:|---:|---:|---:|
| Retry | 2.96 s | 2.50 s | 0.39 s | 2.05 s | 6.51 s | 2.38 |
| Alternate | 2.86 s | 2.34 s | 0.38 s | 2.36 s | 6.48 s | 2.45 |
| Oldest | 2.75 s | 2.01 s | 1.60 s | 4.47 s | 6.78 s | 2.29 |

¹ Medians across 18 bursts per policy. SQL wait ends at dispatch.
Latency includes the HTTP call and pools 288 calls per policy. Worker
elapsed runs from scheduled arrival to the last unmap. Throughput
includes time until both sides finish.

![Waits, joint completion, throughput and peak charge by policy, size and arrival](evidence/ahti-fairness/fairness.svg)

Each burst ran 16 SQL calls alongside a worker touching 384 MiB in
64, 128 or 192 MiB chunks. It arrived with the first query or one
second later. Three blocks rotated policy order within each size and
arrival combination. Each comparison below pairs runs from the same
block, size and arrival. The longest SQL wait exceeded the longest
single chunk wait in all 54 bursts.

- **Alternate** shortened the longest SQL wait in 10 of 18 pairs
  against retry. The median paired reduction was 67 ms. The longest
  observed SQL wait under alternate still reached 3.17 s, compared
  with 3.01 s under retry. A limit on consecutive turns alone gives
  no time bound.
- **Oldest** shortened the longest SQL wait in 13 of 18 pairs, with a
  median paired reduction of 548 ms. The longest worker wait increased
  in 16 of 18 pairs, with a median increase of 1.02 s. By five seconds
  oldest had returned 196 answers and finished 9 workers, alternate
  189 answers and 17 workers, and retry 184 answers and 18 workers.

## Why age and turn order differ

Four SQL clients can already be waiting when the next chunk enters
the queue. Oldest can therefore favor several queries before giving
the worker another grant. With retry, a worker sometimes acquired
all six 64 MiB grants while SQL was waiting.

| Policy | Most consecutive grants ahead of waiting SQL | Most consecutive grants ahead of a waiting chunk |
|---|---:|---:|
| Retry | 6 | 5 |
| Alternate | 1 | 1 |
| Oldest | 1 | 4 |

We counted a grant ahead of a waiting request only when both sides
were eligible and neither held a permit. Guard refusals do not count
as grants. No request timed out. These finite bursts cannot establish
freedom from starvation under continuous arrivals.

## Where the workload mattered

In the late 128 MiB trials, oldest reduced the median longest SQL
wait from 2.56 to 1.43 s. At 192 MiB with the same arrival time the
corresponding waits were 2.50 and 2.53 s. When the worker arrived
late, collection overlapped page touching in five of nine 64 MiB
bursts and none of the 18 larger-chunk bursts. Every simultaneous
start showed overlap.

Competing CPU activity exceeded 90% on a monitored CPU set in 12 of
54 bursts. Each size and arrival combination has three repeats per
policy. The small differences in aggregate throughput are inconclusive.
The largest gaps between driver readings and server probe starts were
20.1 and 109.8 ms respectively. Brief peaks could escape observation.
The separate Linux cgroup limit was 6 GiB.

**Next test.** Keep both queues supplied for a fixed interval, then
stop arrivals and measure the drain. Compare alternating turns with
oldest-first under sustained load. Record each side's longest gap
between completions, pending ages at cutoff and completed work.
That would show whether either side loses progress when the queue
never empties.

[Method and replay](../experiments/ahti-fairness/README.md) ·
[Computed results](evidence/ahti-fairness/report.json) ·
[Compressed trace](evidence/ahti-fairness/trials.jsonl.gz)
