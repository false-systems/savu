# How much work fits while SQL waits?

**Shrinking every mapping to 64 MiB traded worker progress for SQL
progress.** Over equal load time on two stores, SQL completed 35%
more requests and the worker mapped 37% fewer bytes. In all twelve
matched blocks the smaller worker finished more jobs and covered
fewer bytes.

**Sizing only the extra job adaptively reduced quiet endings from
27 to 15 in 48 refills.** Total mapped bytes increased by just
0.68%. The gain was small compared with the variation between
trials. I would keep 128 MiB for ordinary mappings and keep the
adaptive exception experimental.

## What we measured

The [earlier timing experiment](ahti-backfill-result.md) let one
smaller request try the guard when SQL was blocked. This time we
changed the size of that mapping and the amount of background
file memory. We ran 192 refills on two fresh Ahti stores, then
added 48 on a third store after observing Linux reclaim file pages.

Each mapping touched one byte per page, held the allocation for
at least a third of a second and unmapped it. We counted its full
size once at permit return. **Mapped MiB measures the footprint
of completed synthetic jobs.** A real query or compactor could
spend very different amounts of CPU time per byte.

All policies kept the same four SQL clients, 224 MiB SQL request,
64 MiB file appends and 1 MiB allowance inside a 961.25 MiB service
ceiling. When the writer had returned every permit, a recent SQL
refusal could trigger one extra mapping attempt. It had to start
in the final two seconds with at least 750 ms left. Every attempt
required its own grant from Savu.

## Two stores with reclaimable file pages

Each row covers twelve 30-second trials. Counts stop at the load
cutoff. Response time includes queueing and the final drain.

| Ordinary / extra mapping | Mapping jobs | Mapped MiB | SQL answers | SQL response p95 | Full refills | Quiet endings |
|---|---:|---:|---:|---:|---:|---:|
| 128 / 128 MiB | 369 | 47,232 | 450 | 5.88 s | 46/48 | 27/48 |
| 128 / 64 MiB | 385 | 47,488 | 458 | 5.85 s | 44/48 | 14/48 |
| 128 / adaptive | 384 | 47,552 | 457 | 5.71 s | 45/48 | 15/48 |
| 64 / 64 MiB | 464 | 29,696 | 607 | 5.37 s | 43/48 | 20/48 |

![Completed mapping sizes, SQL answers and response times under each policy](evidence/ahti-sizing/sizing.svg)

With 64 MiB throughout, SQL and the worker held permits together
for 50.3% of load time, up from 36.4% with 128 MiB throughout.
Each smaller mapping still paid the same minimum hold time.
The extra 95 job completions did not compensate for halving the
size of every job.

### What changed during the refills?

A quiet ending means neither queue completed work in the two seconds
before truncation. Avoiding one can reflect a change in timing alone.
We measured completed bytes in the refill windows and specifically
from the extra mappings.

| Ordinary / extra | Extra grants | Of which 64 MiB | Extra MiB finished before truncation | All mapped MiB during refills | File MiB synced by cutoff |
|---|---:|---:|---:|---:|---:|
| 128 / 128 | 17 | 0 | 2,176 | 14,336 | 22,912 |
| 128 / 64 | 28 | 28 | 1,792 | 13,952 | 22,784 |
| 128 / adaptive | 31 | 25 | 2,368 | 14,912 | 22,848 |
| 64 / 64 | 27 | 27 | 1,728 | 9,088 | 22,720 |

The adaptive policy took the largest size that fit at the first
eligible opportunity. It chose 64 MiB 25 times and 128 MiB six
times. All 31 finished before truncation. Against 128 MiB throughout,
adaptive completed 576 MiB more during refills and 320 MiB more
over the full load. Counting only extra jobs would miss changes
elsewhere in the schedule.

Shrinking just the extra job to a fixed 64 MiB yielded the fewest
quiet endings. It completed 11 more extra jobs than the 128 MiB
baseline, yet those jobs covered 384 MiB fewer bytes. A host that
needs visible progress can prefer a different rule than one that
needs more bytes processed.

### How closely did the service hold the target?

Before each trial we measured file memory outside shmem and added
enough ordinary file pages to approach the assigned level. The
worker synced the private file and kept it open through recovery.
Linux could reclaim its pages. Residency checks found fewer pages
than written at setup in 9 of 48 trials and at the final check in
39. The final check occurred after recovery, so we measured file
charge during each refill separately.

| Assigned background | Median measured | Range of refill medians | Within 8 MiB of target |
|---|---:|---:|---:|
| 128 MiB | 125.0 MiB | 100.1–128.9 MiB | 45/64 |
| 192 MiB | 185.9 MiB | 108.2–202.2 MiB | 30/64 |
| 256 MiB | 232.0 MiB | 154.3–256.7 MiB | 20/64 |

Only eight matched sets of four refills had all policies within
8 MiB of the same target. In that subset the 128 MiB baseline
covered 2,432 MiB during refills, adaptive covered 2,368 MiB and
64 MiB throughout covered 1,536 MiB. Just one complete block
passed this check at every file size. The primary results retain
all attempts. The small matched subset cautions against ranking
the extra-job policies by total bytes.

### How much did paired trials vary?

Each comparison keeps all four policies together within a store,
background target and file order. The table shows mean differences
per trial against 128 MiB throughout. Brackets give the middle 95%
of 4,096 resampled means from the twelve matched blocks.

| Outcome | Adaptive extra | 64 MiB throughout |
|---|---:|---:|
| Completed mapped MiB | +27 [−101, +155] | −1,461 [−1,680, −1,243] |
| Mapped MiB during refills | +48 [+11, +85] | −437 [−544, −331] |
| SQL answers | +0.6 [−1.7, +2.8] | +13.1 [+5.2, +21.0] |
| Per-trial SQL response p95 | +2 ms [−227, +232] | −543 ms [−749, −338] |
| Quiet endings | −1.00 [−1.33, −0.67] | −0.58 [−0.75, −0.42] |

Adaptive reduced quiet endings in nine blocks and tied in three.
Its pooled SQL p95 was lower, while the mean paired change in
per-trial p95 was close to zero. Pooling weights busy trials more
heavily. These ranges describe sensitivity to the blocks we ran,
with deterministic order on a single Linux host.

## Independent check with fixed resident increments

We added a separate memory-backed file on a third store and kept
swap disabled. Its full 64, 128 or 192 MiB increment was resident at
both checks in every trial. The guard saw the full charge. Other
service file pages could still change. For instance, with the
128 MiB increment, median total background ranged from 189 to
240 MiB across the four policies.

| Ordinary / extra | Mapped MiB | SQL answers | SQL response p95 | Quiet endings | Full refills |
|---|---:|---:|---:|---:|---:|
| 128 / 128 | 11,136 | 93 | 6.20 s | 8/12 | 10/12 |
| 128 / 64 | 10,432 | 85 | 6.62 s | 5/12 | 9/12 |
| 128 / adaptive | 9,216 | 68 | 7.11 s | 4/12 | 9/12 |
| 64 / 64 | 6,528 | 101 | 6.62 s | 6/12 | 9/12 |

The broad tradeoff repeated for 64 MiB throughout. SQL finished
more requests while mapped bytes fell. Its p95 latency advantage
did not repeat. Adaptive reduced quiet endings again, but completed
fewer bytes and fewer SQL requests than the baseline. This check
had only one block per increment and median competing CPU use on
the busiest monitored set reached 96%. It cannot settle the ranking.

### A counterexample to the timing assumption

In trial 1 on the third store, the 448 MiB refill had 147.63 MiB
available when SQL was refused. The worker requested 128 MiB with
826 ms left. Its grant lasted 859 ms, and the worker returned it
**38 ms after truncation began**. The rule allowed the request
because 826 ms exceeded the required 750 ms. That rule limits when
work can start. It cannot guarantee when the job will finish.

## What held across all 240 refills

* All three stores remained ready with one million rows. Including
  drain, the clients verified 2,559 correct SQL answers and the worker
  finished 2,007 mappings. No errors or queued jobs remained.
* Peak sampled charge was 960.66 MiB. Seven refill windows used
  part of the 1 MiB allowance. No sample crossed 961.25 MiB.
  Driver gaps reached 54 ms and server probe gaps reached 271 ms.
  Unsampled peaks remain possible.
* Six appends lacked confirmation before cutoff. All kept their
  permits until truncation. Four finished syncing late on the third
  store, leaving no independent post-sync sample before truncation.
  The other 236 refills passed the independent file-charge check.

## Next decision

Keep ordinary mappings at 128 MiB when mapped bytes matter. Consider
64 MiB throughout only when SQL progress justifies the cost. The next
experiment for adaptive sizing should vary how long the worker waits
for a larger grant while holding total background charge steady.
Measure completed bytes and SQL tail latency together. A replay
cannot tell us what later grants a different first choice would
have produced.

[Protocol and replay](../experiments/ahti-sizing/README.md) ·
[Computed report](evidence/ahti-sizing/report.json) ·
[Store 1](evidence/ahti-sizing/store1/trials.jsonl.gz) ·
[Store 2](evidence/ahti-sizing/store2/trials.jsonl.gz) ·
[Fixed increments](evidence/ahti-sizing/store3/trials.jsonl.gz)
