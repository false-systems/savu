# Five minutes with both queues continuously supplied

**Both sides finished work in every 30-second interval under all three
policies.** The longest interval without a completion was 5.04 seconds
for the worker under oldest-first. With alternating turns, the longest
gap for either side was 1.50 seconds. Memory available to the guard
changed dramatically during that run, so the timings cannot isolate
the effect of scheduling.

Each policy ran once for five minutes on the same Ahti service. Four
SQL clients kept one request each outstanding. A worker repeatedly
touched 128 MiB of anonymous pages, held them for a third of a second
and unmapped them. A release before cutoff immediately put the next
request in the queue. Unlike the [finite bursts](ahti-fairness-result.md),
neither side could run out of work during the load interval.

## Progress during load

| Policy | SQL answers | Worker chunks | Longest SQL gap | Longest worker gap | SQL queue p95 | Worker queue p95 |
|---|---:|---:|---:|---:|---:|---:|
| Independent retries | 145 | 608 | 3.87 s | 3.50 s | 10.73 s | 0.005 s |
| Alternating turns | 788 | 488 | 1.47 s | 1.50 s | 2.14 s | 0.219 s |
| Oldest first | 518 | 139 | 2.38 s | 5.04 s | 3.47 s | 3.192 s |

Completions use permit releases and exclude drain. Gaps include both
boundaries of the load interval. Queue p95 measures the wait from
arrival to dispatch for requests dispatched during load. Four SQL
clients can wait behind each other, so an individual query can wait
much longer than the gap between successive answers.

![SQL and worker completion, queue waits and memory at 30-second intervals](evidence/ahti-sustained/sustained.svg)

**Retry kept the worker busy while SQL clients waited.** The worker
could receive eight consecutive grants ahead of eligible SQL. SQL
could receive seven ahead of the worker. SQL queue p95 ranged from
8.87 to 11.23 seconds across the ten intervals. It stayed high without
a sustained upward trend. The oldest request still queued at cutoff
had waited 10.17 seconds.

**Alternating kept consecutive grants in check.** When both sides
were eligible and neither held a permit, neither side got passed
over twice in a row. SQL queue p95 fell from 3.26 seconds in the
first interval to 1.66 seconds in the last. Once a permit was live,
the other side could still run alongside it if Savu found enough room.

**Oldest-first favored the four waiting SQL clients.** Each new chunk
entered the queue with a fresh timestamp. Up to four older SQL
requests went first. The worker's longest wait was 3.94 seconds.
Its queue p95 fell from 3.94 seconds in the first interval to 1.26
seconds in the last, with fluctuations in between.

## What happened to memory

The highest sampled cgroup growth was 436.8 MiB. Neither sampling
stream saw a crossing of the **512 MiB** budget. The separate Linux
limit was 6 GiB with swap disabled. There were no limit hits or OOM
events.

| Policy | Starting cgroup charge | Peak rise | File charge, first → last 30 s¹ | Anonymous, first → last 30 s¹ | Time holding both permits |
|---|---:|---:|---:|---:|---:|
| Retry | 969.9 MiB | 430.3 MiB | 915 → 920 MiB | 340 → 338 MiB | 11.1% |
| Alternate | 980.4 MiB | 436.8 MiB | 921 → 147 MiB | 382 → 431 MiB | 83.6% |
| Oldest | 142.4 MiB | 419.9 MiB | 83 → 60 MiB | 295 → 336 MiB | 2.8% |

¹ Medians of the first and last 30-second intervals during load.

During alternating, Linux charged progressively fewer file-backed
bytes. Even as anonymous memory increased, the guard saw more
headroom. The share of time with both permits live rose from 11.6%
in the first interval to 96.2% in the last. This measures overlapping
grants, including time spent holding pages. It cannot establish how
much CPU work ran simultaneously or why Linux dropped file charges.

The guard reset its baseline at each policy change. Oldest-first
therefore started with a much lower absolute ceiling than alternating.
A fixed growth allowance alone did not give each trial equivalent
access to memory. CPU contention also varied. Competing work exceeded
90% on a monitored CPU set in some intervals. These conditions and
the single fixed order make a throughput ranking unreliable.

## Cutoff and recovery

At cutoff the dispatcher stopped replacing work. Four SQL requests
and one worker operation remained in each trial, counting requests
already in flight. All finished. The reported drain covers the time
from cutoff until both dispatch threads returned.

| Policy | Waiting at cutoff | In flight at cutoff | Drain | Anonymous before load → after 30 s idle |
|---|---|---|---:|---:|
| Retry | 4 SQL | Worker | 1.08 s | 50.8 → 53.7 MiB |
| Alternate | 3 SQL | 1 SQL and worker | 1.61 s | 53.8 → 53.5 MiB |
| Oldest | 3 SQL and worker | 1 SQL | 1.28 s | 53.6 → 53.9 MiB |

The final column compares the initial sample with the median in the
last second of recovery. Anonymous charge returned within 3 MiB of
its starting level in each trial. The observations give no evidence
of persistent anonymous growth over these windows. They cannot rule
out a slower leak. The largest driver sample gap was 43.1 ms, and the
largest gap between server probe starts was 284.2 ms. Brief peaks can
escape both samplers.

Including drain, the client checked **1,463 correct SQL answers** and
the worker completed **1,238 mappings**. The server remained ready
with one million rows. A five-minute run with bounded queues cannot
prove freedom from starvation or predict latency under an unbounded
arrival stream.

## Next comparison

Repeat with a fresh store per trial, rotate policy order and record
the file charge before admission. Compare runs with similar starting
charges and file-cache changes. Track time with simultaneous grants
alongside completion gaps. This would help separate the benefit of
taking turns from the benefit of memory becoming available.

[Method and replay](../experiments/ahti-sustained/README.md) ·
[Computed results](evidence/ahti-sustained/report.json) ·
[Compressed trace](evidence/ahti-sustained/trials.jsonl.gz)
