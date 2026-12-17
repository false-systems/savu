# When another worker consumes Ahti's memory budget

**Savu responded to pressure already present at admission. It could
still exceed the budget when an independent worker grew during a query.**
With 256 MiB held before dispatch, both guards stayed under budget in
all three bursts by starting just one query per burst. Size-only
completed 39 calls across those bursts and exceeded the budget every time.

We compared the [size-only queue](ahti-size-result.md), a fixed Savu
guard and [reuse-aware Savu](ahti-reuse-result.md). The same Ahti
server, guard and independent allocator shared a 6 GiB Linux cgroup
with swap disabled. Each burst started with a **512 MiB experimental
growth window** above the initial cgroup charge. We set the window
before the worker touched its pages. Crossing it did not imply an OOM
or a kernel limit hit.

![Completed queries, correct answers per second, peak growth and budget crossings](evidence/ahti-pressure/pressure.svg)

## What the queues gave up

Each cell shows **correct answers out of 48 planned**, followed by
**bursts over budget out of three**. Four clients each had a quota of
four calls per burst. New admission attempts stopped after five seconds.
A call already in progress could finish.

| Background worker | Size only | Fixed guard | Reuse-aware |
|---|---:|---:|---:|
| 0 MiB | 37 · 0/3 | 33 · 0/3 | 34 · 0/3 |
| 128 MiB held | 42 · 0/3 | 6 · 0/3 | 23 · 0/3 |
| 256 MiB held | 39 · 3/3 | 3 · 0/3 | 3 · 0/3 |
| 384 MiB held | 36 · 3/3 | 0 · 0/3 | 0 · 0/3 |
| Add 384 MiB during execution | 43 · 3/3 | 8 · 3/3 | 9 · 3/3 |
| Release 384 MiB during execution | 48 · 3/3 | 22 · 0/3 | 30 · 0/3 |

All 416 dispatched queries returned the correct distinct count of
131,072. Of the 448 planned calls that did not start, 150 were queued
at the five-second cutoff. The other 298 were never submitted. This
includes 21 whose preceding calls finished during drain. Counting only successful calls
would hide the cost of deferral.

* **At 128 MiB**, size-only stayed within budget on every run. The
  fixed guard completed just 2, 1 and 3 queries. Crediting potentially
  reusable pages raised that to 7, 7 and 9. Both guarded queues left
  substantial work waiting.
* **At 256 MiB**, the largest rise was 588.8 MiB for size-only,
  478.5 MiB for the fixed guard and 472.8 MiB with reuse credit.
  In each guarded burst, a client was still waiting after five seconds.
* **At 384 MiB**, roughly 128 MiB of the window remained. The first
  query asked for 224 MiB and there was no prior query to supply reuse
  credit. Both guards deferred every attempt. Size-only peaked at
  734.4 MiB of growth. The first observed steady-pressure crossing
  occurred at the 256 MiB test point. We did not locate an exact threshold.

## Pressure arriving during execution

One second into each sudden-pressure burst the worker started touching
384 MiB. A query was already in flight in all nine bursts. The worker
took 430–774 ms to finish touching pages.

The fixed guard deferred the next attempt 62–325 ms after allocation
began, before the first sampled crossing in each burst. It dispatched
no additional calls. The worker continued allocating and total growth
still reached 635–662 MiB. The reuse-aware guard dispatched one more
call during each allocation and peaked at 652–669 MiB. Neither guard
started another call after all pages were touched. Size-only started
30 more calls across those three bursts after the mapping was complete.

This distinguishes two events that matter operationally. A guard can
stop new work while total charge continues to rise. The independent
worker never asked Savu for a permit.

## Recovery

In the reverse test both guards held the first query until the worker
began releasing its 384 MiB mapping. The first dispatch followed the
start of release by **43–56 ms** for the fixed guard and **24–79 ms**
for reuse-aware Savu. All six dispatches occurred while the worker was
still closing its mapping. The timestamps cannot establish the exact
instant the kernel made enough headroom available.

The guarded queues stayed under budget in every recovery burst.
Size-only completed all 48 planned calls but crossed the window in
each burst before release began.

## Limits and next test

A host stall interrupted a pilot after 22 completed bursts. We kept
[the pilot](evidence/ahti-pressure/pilot.jsonl.gz) separate, added a host
memory check and restarted on a fresh store. A stricter CPU check kept
the replacement driver waiting before it seeded a store. We removed
that CPU cutoff and recorded CPU contention for every burst.

**The host was busy.** Ahti and the driver ran on different CPU sets,
but other work could share those cores. The highest competing activity
across the monitored sets exceeded 90% in 36 of 54 bursts. That makes
throughput a poor basis for a general speed ranking. The largest
Linux sample gap was 36 ms, so brief crossings could go unseen.
No cgroup memory-limit hits, OOM events or SQL errors occurred. The
final count was one million rows and readiness passed.

Next, give the background worker a permit from the same guard before
it touches pages. Repeat the sudden-pressure schedule and measure
whether the shared budget holds, how long each side waits and whether
both finish. This would test the value of cooperation directly.

[Method and replay](../experiments/ahti-pressure/README.md) ·
[Computed results](evidence/ahti-pressure/report.json) ·
[Compressed trace](evidence/ahti-pressure/trials.jsonl.gz)
