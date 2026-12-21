# How far can an independent file write push Ahti past the ceiling?

**The first sampled crossing came at a 512 MiB refill.** Three of
four writes at that size pushed the service above its 961.25 MiB
experimental ceiling. All 20 larger writes crossed. Savu had already
deferred a SQL request before every first crossing.

The [previous study](ahti-refill-result.md) used 384 MiB refills.
Here a separate thread in the same service wrote a memory-backed
file without asking Savu for a permit. One guard served both the SQL
queue and the mapping worker for all eight trials. Each file size
ran twice under independent retries and twice under alternating
turns. The file started empty and the writer truncated it about
four seconds after it began each write.

## Where the crossings began

The margin columns show the lowest and highest observed peak minus
the ceiling across four writes. A negative value means that much
room remained. The final column counts writes with a high reading
after the last permit for that interval returned, before truncation.

| Refill | Crossings | Lowest margin | Highest margin | Above after last return |
|---|---:|---:|---:|---:|
| 384 MiB | 0/4 | −150.5 MiB | −92.5 MiB | 0/4 |
| 448 MiB | 0/4 | −92.6 MiB | −30.9 MiB | 0/4 |
| 512 MiB | 3/4 | −13.7 MiB | +48.1 MiB | 0/4 |
| 576 MiB | 4/4 | +0.6 MiB | +102.0 MiB | 0/4 |
| 640 MiB | 4/4 | +16.7 MiB | +138.0 MiB | 1/4 |
| 704 MiB | 4/4 | +83.6 MiB | +201.4 MiB | 4/4 |
| 768 MiB | 4/4 | +130.9 MiB | +274.3 MiB | 4/4 |
| 832 MiB | 4/4 | +183.8 MiB | +311.9 MiB | 4/4 |

The driver and server both saw 22 of the 23 crossings. The smallest
576 MiB crossing appeared in one driver reading, 0.62 MiB over the
ceiling. The largest driver and server sampling gaps were 31.5 and
73.0 ms. Short spikes could have escaped both.

![Peak charge at all eight sizes and the sequence of events in the highest run](evidence/ahti-margin/margin.svg)

## What was running when the ceiling was crossed?

Every first high reading arrived while the independent writer was
still filling the file. At 22 first crossings the worker held a
permit. Eight of those permits were live when the write started.
The worker acquired the other 14 during the write. At the remaining
crossing, a 640 MiB refill, neither side held a permit.

In **nine** cases the worker received its permit after Savu had
already deferred SQL. SQL asks for 224 MiB and the worker asks for
128 MiB. A smaller request can still fit after a larger one encounters
a refusal. Meanwhile the writer can keep consuming memory without
consulting the guard.

The highest peak was **1,273.2 MiB**, 311.9 MiB above the ceiling.
The lower plot follows this 832 MiB write in trial 3.

| Time from write start | Event |
|---:|---|
| 202 ms | Savu deferred a SQL request. |
| 286 ms | The worker acquired a replacement permit. |
| 439 ms | The first sample above the ceiling arrived. |
| 636 ms | The writer finished syncing the file. |
| 742 ms | The last permit returned. |
| About 4 s | The writer began truncation. The last sample before truncation was still high. |

For every 704, 768 and 832 MiB refill, no new grant arrived between
completion of the write and truncation. All 12 still had high readings
after the last permit returned. A permit return ends the guard's
reservation. The service can remain charged for the independent
file and memory retained by other work. The measurements cannot
attribute every remaining byte to an allocator.

## Recovery and limits

Both permits were live again a median **82.7 ms** after truncation
started, with a range of 26.3–292.9 ms across all 32 releases.
Including drain, the client verified 655 correct SQL answers and the
worker completed 332 mappings. Every queue drained within 1.26 seconds.
The store remained ready with one million rows. There were no hits
on the separate Linux 6 GiB limit and no OOM events.

All 32 file changes passed the charge checks. One machine and store
served all trials. Competing work occupied an estimated 6.4–96.5% of
the busiest monitored CPU set. The guard calibrated once with a
384 MiB file and allowed another 512 MiB above that reading.
Available room at the start of the empty-file trials ranged from
886.9 to 896.7 MiB. The observed transition depends on those
conditions and on how quickly the writer and queues run. Four clean
448 MiB trials cannot establish a safe maximum.

The next test should make the writer request permits for bounded
chunks, hold each permit until its pages are released, and measure
how much write progress is possible within the same ceiling. A
timeout must release partial work so a writer cannot wait forever
while holding the memory needed to finish.

[Method and replay](../experiments/ahti-margin/README.md) ·
[Computed results](evidence/ahti-margin/report.json) ·
[Compressed trace](evidence/ahti-margin/trials.jsonl.gz)
