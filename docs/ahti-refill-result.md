# How Savu responded to live file release and refill

**After each of 16 refills, Savu deferred the first reservation
attempt made after the write and sync finished.** At the start of
every refill, one SQL call and one mapping operation were active.
All 32 finished successfully. The highest sampled service charge
was 909.2 MiB under a fixed 1,044.0 MiB ceiling.

In the [earlier comparison](ahti-cache-result.md), the file was
empty before either queue started. This time one Ahti service ran
eight 30-second trials under one guard. During each trial an
independent thread truncated a 384 MiB file at 5 and 17 seconds and
wrote it back at 10 and 22 seconds. It never requested a permit.
Four trials used a memory-backed file and four used a disk file.
Each file type ran twice with independent retries and twice with
alternating turns.

![Eight timelines with service charge, file charge, SQL and worker permits and guard refusals](evidence/ahti-refill/refill.svg)

## When room became available

At seven releases both sides already held permits. In the other
nine, the time from the start of truncation to holding both permits
was **10.8–80.4 ms**, with a median of **30.5 ms**.

| Side missing a permit at release | Cases | Median to next grant | Longest |
|---|---:|---:|---:|
| SQL | 8 | 34.7 ms | 80.4 ms |
| Mapping worker | 1 | 15.7 ms | 15.7 ms |

After truncation completed, the queues held permits together for
96.1–97.9% of each interval until the next refill. No reservation
attempt started after truncation finished and before refill received
a refusal. A grant can span time spent holding pages idle.

## When the file filled again

A refill took 342 ms at the median. New work could get in while
the thread was writing. Savu admitted the first attempt after
refill **started** in 11 of 16 cases. In 13 cases the first refusal
also arrived before the write and sync completed.

| Interval | Median | Range |
|---|---:|---:|
| Refill start to first reservation attempt | 73.4 ms | 5.3–290.0 ms |
| Refill start to first refusal reply | 237.6 ms | 141.7–460.2 ms |
| First refused call, send to reply | 3.34 ms | 1.90–6.08 ms |
| Refill completion to next refusal reply | 24.6 ms | 12.3–147.5 ms |

The 237.6 ms includes time for the file charge to rise and for a
queue to ask again. The 3.34 ms includes local socket and scheduling
time. Neither measurement identifies the exact moment Linux charged
the page that changed an admission decision.

Across the refill intervals, **206 requests** received one or more
refusals, 170 SQL requests and 36 worker chunks. Retries generated
3,077 refusal replies. These intervals start with the write and end
at the next release or the 30-second cutoff. The dispatcher paused
25 ms after each refusal or scheduling yield.

| Scheduling | Refill intervals | Requests deferred | Refusal replies | Median overlap after write and sync |
|---|---:|---:|---:|---:|
| Retry | 8 | 69 | 1,484 | 27.4% |
| Alternate | 8 | 137 | 1,593 | 19.8% |

These are closed queues. Completing work sooner creates more requests.
The counts alone cannot rank the policies by fairness or latency.

## Limits of this result

All 32 changes met the 32 MiB tolerance around a 384 MiB change in
the relevant cgroup counter. The effective room at dispatch varied
from 511.6 to 570.6 MiB as other charges changed. Competing work
used an estimated 22.9–93.8% of the busiest monitored CPU set.
All cycles shared one million-row store. Disk trials were grouped
in the middle, so the file types also experienced different host
conditions.

The client checked **664 correct SQL answers** and the worker
finished **458 mappings**, including drain. All outstanding work
finished within 1.54 seconds of cutoff. Ahti remained ready with one
million rows. No kernel limit hits or OOM events were recorded.
The longest driver and server sampling gaps were 23.4 and 241.9 ms.
Brief crossings could escape observation.

The peak left about 135 MiB to spare. These trials show that Savu
can defer the next request while admitted work finishes. They leave
open what happens when an independent refill consumes that remaining
margin. The next comparison should vary refill size under the same
ceiling and track charge until the last outstanding permit returns.

[Method and replay](../experiments/ahti-refill/README.md) ·
[Computed results](evidence/ahti-refill/report.json) ·
[Compressed trace](evidence/ahti-refill/trials.jsonl.gz)
