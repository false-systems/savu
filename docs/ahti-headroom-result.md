# SQL starts while the scratch file is shrinking

**In 204 stalls, Savu granted SQL after truncation began and before
the command returned.** The median grant arrived 31 ms after the
start of truncation. Ahti occupied a SQL slot while a median of
320 MiB of scratch memory was still charged at the next sample.

**The 96 MiB cutoff depends on when we look.** When we began observing
earlier in the same refills, 34 stalls started below 96 MiB available
and still recovered before truncation. A single memory reading cannot
tell a host how long the queue will remain blocked.

## Following the same SQL request

We replayed 624 refills from nine stores on one Linux host. We found
382 refills in which a worker could consider asking for at least
64 MiB after a confirmed file refill and a refusal of a 224 MiB SQL
request with no pending permits. The worker could be yielding or
making an extra request. The remaining refills are outside this
comparison.

First we used the [selective waiting study's](ahti-selective-result.md)
final two seconds, requiring at least 750 ms left for a fresh attempt.
Then we moved the start of observation earlier, leaving every job
and every grant untouched. In all 382 refills the three observations
led to the same next SQL grant. The initial reading could change.

| Start observing after publication, within the final | Stalls starting at 64 to below 96 MiB | Of those, SQL granted before truncation |
|---|---:|---:|
| 2 seconds | 204 | 0 |
| 3 seconds | 268 | 26 |
| 4 seconds | 279 | 34 |

![Time available at first refusal and scratch memory after SQL slot occupancy](evidence/ahti-headroom/headroom.svg)

All 34 early recoveries began with at least 2.67 seconds left. By
the first qualifying turn in the final two seconds, their available
room had risen by a median 57.1 MiB. Over that interval, median
anonymous memory fell by 55.6 MiB and jemalloc resident minus active
bytes fell by 68.0 MiB. File memory changed by a median +0.02 MiB.
These counters overlap and cannot be added together. The observations
are consistent with memory returning while the file stayed in place.

One example comes from the [strict queue](ahti-backfill-result.md)
on store 2, trial 4, refill 2. The worker made no extra attempt.
With 2.84 seconds left the guard reported 88.27 MiB available.
At 1.98 seconds it reported 149.94 MiB. SQL secured its 224 MiB
grant 309 ms before truncation. Observing only the later reading
would hide how little room the stall started with.

## What kept the other requests waiting?

For the final two-second observation, the counts were consistent
across the four studies.

| Initial available room | SQL granted before truncation | Fraction |
|---|---:|---:|
| 64 to below 96 MiB | 0/204 | 0% |
| 96 to below 128 MiB | 16/63 | 25% |
| 128 to below 160 MiB | 50/65 | 77% |
| 160 to below 224 MiB | 49/50 | 98% |

The lowest band included 38 cases from [selective waiting](ahti-selective-result.md),
54 from [fixed waiting](ahti-patience-result.md), 75 from
[mapping sizes](ahti-sizing-result.md) and 37 from
[backfill](ahti-backfill-result.md). The worker made no extra
attempt in 43 of those 204 cases. Skipping the exception alone
did not make SQL fit in those traces.

Savu had a 960.25 MiB working limit. With no pending promises, a
224 MiB SQL permit needed service charge at or below 736.25 MiB.
In 142 of the 204 cases, holding file memory fixed and substituting
the trial's idle non-file charge would have left enough room.
That calculation assumes memory can return to idle in time.
The best actual zero-pending refusal still fell short by a median
73.49 MiB.

We also checked the **last** such refusal, a median 14.11 ms before
truncation. Holding all other charges fixed, another 64 MiB of room
would have covered 73 of the 204 deficits, 128 MiB would have
covered 195, and 192 MiB would have covered all 204. This arithmetic
does not authorize a grant or predict the outcome of an earlier
file release.

## What actually overlapped?

The truncate command took a median 117.67 ms. The SQL reservation
call started and returned inside that command in all 204 cases.
A median 89.63 ms remained at grant time. These medians summarize
different paired intervals and need not add up.

| Observation before the truncate command returned | Cases | Median scratch charge at the next driver sample |
|---|---:|---:|
| Savu granted SQL | 204 | 344.67 MiB |
| Ahti reported an occupied SQL slot | 204 | 319.97 MiB |
| An occupied slot coincided with a positive DataFusion pool reservation | 35 | 60.55 MiB across 33 follow-up samples |

For 29 of those 35 pool observations, a subsequent driver reading
still showed scratch memory above the pre-refill baseline. Four
showed zero and two had no follow-up reading inside both intervals.
An occupied slot is evidence of request handling. The stricter pool
check captures a smaller set. Sampling can miss short reservations.

We also looked **before** the SQL call. In 166 cases the driver
observed service charge low enough for SQL while part of the scratch
file remained charged. The median scratch reduction at the first
such sample was 88.10 MiB. The total charge reduction tracked it
within 1 MiB in 136 cases. The other 38 of 204 lack a qualifying
sample under the timing and balance checks. A command interval
includes scheduling and communication time. We cannot infer the
exact instant Linux released each page.

### A near miss with no extra mapping

On backfill store 1, trial 16, refill 4, SQL was just 1.44 MiB
short at the final refusal. This was the strict queue with a
512 MiB scratch file.

| Time from truncation start | Observation |
|---:|---|
| −2.57 ms | Savu refused SQL with 222.56 MiB available. |
| +1.91 ms | Linux showed sufficient room and 506.43 MiB of scratch charge remaining. |
| +32.45 ms | Savu granted the request. |
| +45.14 ms | Ahti had an occupied SQL slot by this point. The next sample showed 433.65 MiB still charged. |
| +175.04 ms | A probe showed an occupied slot and positive pool bytes. The next sample showed 73.37 MiB still charged. |
| +214.11 ms | The truncate command returned. |

## What to test next

Preserve the fresh guard call. The host can already admit work as
soon as enough charge has disappeared. Waiting for the truncate
command to return would give up some of that overlap.

The next live comparison should test whether the writer can release
an **already disposable** 64 or 128 MiB portion earlier, while holding
the remaining file until the usual cutoff. Keep an unchanged control,
hold CPU contention steady and measure SQL time to grant, total worker
bytes, file progress and peak charge. A host must know the data is
safe to discard. This replay made no change to file lifetime, the
dispatcher or the ledger.

[Protocol](../experiments/ahti-headroom/README.md) ·
[Computed observations](evidence/ahti-headroom/report.json) ·
[Reproducible inputs](evidence/ahti-headroom/manifest.sha256)
