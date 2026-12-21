# Holding a permit until truncation kept file growth below the ceiling

**Savu saw no sampled crossings with the cooperative writer, but only
4 of 32 refills finished in full.** All four were the smallest target,
384 MiB. The writer reached 384 MiB in 31 attempts and 320 MiB once.
It wrote 62.8% of the requested bytes before the deadlines.

We repeated the [independent sweep](ahti-margin-result.md) with the
same 32 targets, schedules, Ahti server, SQL client and 961.25 MiB
experimental ceiling. One guard served SQL, a mapping worker and a
writer appending 64 MiB at a time. The writer held every permit
until it truncated the file at the end of each four-second interval.
On timeout it discarded the partial file and released its grants.

| Measurement | Independent writer | Cooperative writer |
|---|---:|---:|
| Refills reaching target by deadline | 32/32 | 4/32 |
| Temporary file bytes written | 19,456 MiB | 12,224 MiB |
| Refills with a sampled crossing | 23/32 | 0/32 |
| Highest service charge | 1,273.2 MiB | 750.0 MiB |
| Refills with no new SQL grant | 4/32 | 19/32 |
| Neither queue completed work in the final two seconds | 17/32 | 24/32 |
| Median time to both permits after truncation | 82.7 ms | 81.3 ms |

![All 32 attempts in each study, showing achieved file size and peak service charge](evidence/ahti-writer/writer.svg)

**The two writers delivered different amounts of work.** Even at
448 MiB the independent writer finished four times without a sampled
crossing, while the cooperative writer timed out four times. The
absence of crossings tells us little about the cost of completing
the larger writes because none of them finished.

## Why the writer stopped

Savu subtracts outstanding growth promises from the headroom it reads
from Linux. A permit protects an operation while its pages are still
being allocated and touched. In this experiment we deliberately kept
that promise outstanding for the lifetime of the file. Once Linux
charged the file, the same bytes could also appear in the pending
total.

One second before truncation, **23 of 32 attempts** showed 384 MiB
of additional shared memory, 384 MiB of writer permits and no other
permit. In one 832 MiB attempt, the service had 355.75 MiB of room
below the ceiling at this point. Subtracting the 384 MiB still
promised to the writer left no room for another 64 MiB grant.

The guard's own replies confirm the writer kept asking. All 28
incomplete attempts received a refusal in the last second. At the
last such refusal, available room ranged from 0 to 43.875 MiB.
In 27 cases the writer alone held 384 MiB of permits. In the other
case it held 320 MiB alongside the mapping worker's 128 MiB.

## Why progress stalled at six chunks

Once six 64 MiB chunks are charged and all six permits are still
live, the file accounts for 384 MiB in Linux and 384 MiB in pending
promises. That leaves at most **193.25 MiB** of the 961.25 MiB ceiling
before counting the rest of the service. A tighter ancestor can
reduce that further.

| Next request | Needs | Room left for all other charges and promises |
|---|---:|---:|
| Writer | 64 MiB | 129.25 MiB |
| Mapping worker | 128 MiB | 65.25 MiB |
| SQL | 224 MiB | Already short by 30.75 MiB |

**SQL cannot fit in this state even if the host gives it every turn.**
After the sixth append finished, neither SQL nor the mapping worker
received another grant before truncation in any of the 31 cases.
With alternating turns, the worker yielded 1,002 times while SQL
received 966 refusals. Under retry the worker tried directly and
received 678 refusals. In both groups the largest available value
in any of these SQL refusals was below 44 MiB.

## Which decisions would have changed?

In trial 8, refill 4, three consecutive requests arrived within
8.784 ms. SQL asked for 224 MiB, the mapping worker for 128 MiB and
the writer for 64 MiB. Each reply reported **8.4375 MiB available**
and 384 MiB pending, all from completed file writes. The surrounding
shared-memory readings were also 384 MiB.

Keep each kernel observation fixed. Removing just one 64 MiB promise
would leave 72.4375 MiB available, enough for the next chunk.
Removing all six would leave **392.4375 MiB**. Each request would
fit individually. Together they would need 416 MiB, so they could
not all be promised at once on that reading.

The replay checks this arithmetic for every refusal after the last
append of each refill. It requires a positive available value and
shared-memory readings matching the file length on both sides of the
call. The count below is the number of refill intervals with at least
one such decision where subtracting completed writer promises would
have made the request fit.

| Queue | Refills with a refusal | Refills with a decision that would change |
|---|---:|---:|
| Writer | 28 | 25 |
| SQL | 32 | 29 |
| Mapping worker | 15 | 13 |

In **25 of the 28 timeouts**, returning one completed writer permit
would have been sufficient for at least one more admission at the
recorded observation. The other three had only zero-available replies
for the writer after its final append. Savu clamps negative room to
zero, so we cannot recover the deficit from those replies. A changed
grant would change the later workload. These counts cannot predict
how many full refills an earlier release policy would finish.

## What would justify returning a permit?

A [growth permit](../crates/savu/src/pressure.rs) covers physical
growth that can still happen. The host can return it when all covered
growth has materialized or been abandoned. It must keep accounting
for the live file separately. Returning the permit does not free
the file. The [DataFusion integration](memory-admission.md) has less
information because a logical reservation does not report when pages
are fully materialized.

Waiting for a 64 MiB rise in total cgroup charge can miss a completed
append. For 143 writes, the surrounding samples isolated the append
and showed exactly 64 MiB of shared-memory growth. In 50 of them,
total charge rose by less than 64 MiB or fell. In three it fell.
During trial 2, refill 1, the third append added 64 MiB of shared
memory while anonymous charge fell by 127.82 MiB. Total charge
**fell by 63.75 MiB**.

The reverse inference is unsafe too. Another allocation could raise
the total while the writer still has pages left to touch. For this
specific writer the useful evidence starts with the completed write,
its exact byte count and the absence of deferred work. Counter
visibility is a separate check. An aggregate reading alone cannot
identify which operation used the memory.

## Did either queue stop making progress?

Both queues completed at least one operation in every refill interval.
Some operations had already started when the writer arrived. **SQL
completed nothing in the last two seconds of all 32 refills.** The
mapping worker also had no completion in that period in 24 cases.
The longest gap between completions was 4.33 seconds for SQL and
3.83 seconds for the mapping worker.

Both queues held permits together again within 188 ms of every
truncation. All eight trials drained in under one second. Including
drain, the client verified 692 correct answers and the worker
completed 338 mappings. The service remained ready with one million
rows and no kernel limit hits or OOM events. These observations show
recovery under a deadline. They cannot establish progress if the
writer keeps its partial file indefinitely.

## Limits and next test

The experiment used a fresh service and a guard helper compiled with
the earlier absolute ceiling. Savu's admission logic was unchanged.
All file charge checks passed. The largest driver and server sampling
gaps were 17.6 and 54.8 ms. Brief crossings could escape observation.
Competing work on the busiest monitored CPU set ranged from 9.0 to
47.9% here and 6.4 to 96.5% in the earlier run. Aggregate throughput
across the two runs cannot isolate the effect of the permit policy.

The next comparison should change only the permit lifetime. Hold
each grant through writing and touching the entire chunk, verify
that the charge is visible, then return that grant while keeping the
file. Track outstanding promises, file charge, completed bytes and
queue gaps together. Keep the four-second cutoff for partial writes.

[Method and replay](../experiments/ahti-writer/README.md) ·
[Computed comparison](evidence/ahti-writer/report.json) ·
[Compressed trace](evidence/ahti-writer/trials.jsonl.gz)
