# Can query sizes alone match reuse-aware Savu?

**Yes, for these two known query sizes with ample physical headroom.**
A FIFO using only size estimates returned every correct answer. It
ran 4.7% faster than reuse-aware Savu in heavy bursts and 1.5% faster
in mixed bursts. The heavy advantage held in all seven qualifying
pairs. The mixed result was close and changed direction across blocks.

The simple queue assigns 144 MiB to a heavy request and 48 MiB to a
small one. It admits the head request if all outstanding estimates
including that request fit 256 MiB. [Reuse-aware Savu](ahti-reuse-result.md)
uses those same estimates and also checks live pool use, Linux
headroom and memory that jemalloc might reuse. Both ran on the same
instrumented Ahti server. Only Savu used live telemetry to admit work.

| Workload | Queue | Correct | Correct/s | Queue p95 | Median peak growth |
|---|---|---:|---:|---:|---:|
| Heavy | Size only | 112/112 | 5.15 | 671 ms | 309.9 MiB |
| Heavy | Reuse-aware Savu | 112/112 | 4.92 | 722 ms | 298.9 MiB |
| Mixed | Size only | 96/96 | 9.44 | 286 ms | 326.7 MiB |
| Mixed | Reuse-aware Savu | 96/96 | 9.30 | 289 ms | 333.5 MiB |

Each burst had four clients sending four queries each. A heavy query
counted distinct payloads in the first 131,072 of one million rows.
In mixed bursts, two clients used the first 32,768 rows instead.
Both policies ran one heavy query at a time and reached three concurrent
requests in mixed bursts. Size-only had lower peak growth in three
of seven heavy pairs and three of six mixed pairs.

![Differences in throughput and peak memory by matched block](evidence/ahti-size/pairs.svg)

## Where the heavy queue saved time

Over 112 calls per queue, size-only saved 1.030 seconds. The 105 gaps
between consecutive calls within bursts accounted for **0.891 seconds,
or 87% of the difference**.

| Time across seven heavy bursts | Size only | Reuse-aware Savu |
|---|---:|---:|
| HTTP calls including answer checks | 21.711 s | 21.832 s |
| Gaps between calls | 0.037 s | 0.929 s |
| Before the first and after the last call | 0.003 s | 0.021 s |
| Total | 21.751 s | 22.781 s |

Savu needed a sample taken after the previous permit was released
before it could give reuse credit. From release acknowledgment to
the next decision reading took 598 ms in total. From that reading to
the guard's reply took another 246 ms. These intervals include driver
work and scheduling. No heavy request was deferred by the physical
guard in these pairs. The earlier study's idle-wait metric starts
after a deferral, so it misses this cost of successful grants.

In mixed bursts, Savu recorded 40 physical deferrals. The size-only
queue delivered similar throughput with no physical check. Across
both workloads, the sampled pool reading never caused a logical
deferral that the estimated sizes alone would have allowed.

## How much CPU interference remained?

We pinned Ahti and the helper to four physical cores and the driver to
two others. The host could still schedule unrelated work on those cores
or their SMT siblings. We estimated competing activity on each CPU
set and required at most 10% in each set for both members of a pair.
We repeated a failed pair up to twice. No service throttling occurred.

The comparison above includes **13 of 29 attempted pairs**, covering
13 of 16 planned workload and block combinations. Block seven had no
qualifying pair for either workload, and block eight had none for mixed
queries. We kept the threshold fixed and retained every attempt.
All 928 queries across the 58 bursts returned the correct answer.

| Pairs counted | Heavy size only | Heavy Savu | Mixed size only | Mixed Savu |
|---|---:|---:|---:|---:|
| Qualifying | 5.15 | 4.92 | 9.44 | 9.30 |
| First attempt in every block | 5.10 | 4.85 | 9.27 | 9.07 |
| Every attempt including repeats | 5.07 | 4.85 | 9.11 | 8.90 |

The rates count correct answers per second. Repeats give busy blocks
more weight in the last row. Size-only was faster in all 15 heavy
attempts and ten of 14 mixed attempts. These are repeated measurements
on one machine. CPU affinity cannot eliminate contention, and the
small mixed difference deserves caution.

## What to use next

Use the size-only FIFO as the baseline for known workloads. The
largest sampled rise across all attempts was 366.9 MiB against a
512 MiB experimental growth window. Linux sampling gaps reached
12.3 ms. The 6 GiB service cgroup had no memory-limit hits or OOM
events. The final count and readiness checks passed.

This run leaves open whether the physical check protects a workload
when other memory users consume headroom. The next comparison should
hold query sizes fixed and introduce bounded background allocations
inside the same cgroup. Measure how often Savu avoids a budget overrun
and what it costs in queue time.

[Method and replay](../experiments/ahti-size/README.md) ·
[Computed results](evidence/ahti-size/report.json) ·
[Compressed trace](evidence/ahti-size/trials.jsonl.gz)
