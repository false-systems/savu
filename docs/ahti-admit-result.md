# Can Savu reduce overlapping Ahti memory peaks?

**Savu kept sampled growth within the experimental 384 MiB budget
in all eight heavy pairs. Immediate dispatch exceeded it four times.**
A fixed 15-second pause also stayed within budget in all eight pairs.
For heavy requests, this test gives little reason to prefer Savu over
the timer on speed alone. The clearest difference was how quickly
Savu allowed small requests through.

The [delay experiment](ahti-delay-result.md) showed higher peaks in
all 18 pairs with a wait of two seconds or less. This time Savu's
`PressureGuard` controlled when the driver sent a request to Ahti.
We tested a plain Ahti release with one million rows. A separate
guard process shared its 6 GiB cgroup. The dispatcher controlled the
only SQL client in this experiment.

| Second request | Median time to dispatch | Median peak growth | Largest growth | Above 384 MiB |
|---|---:|---:|---:|---:|
| Heavy, immediate | 0.011 s | 374.5 MiB | 438.2 MiB | 4/8 |
| Heavy, fixed pause | 15.001 s | 290.0 MiB | 374.1 MiB | 0/8 |
| Heavy, Savu | 14.633 s | 311.3 MiB | 361.4 MiB | 0/8 |
| Small lookup, Savu | 0.015 s | 266.4 MiB | 383.5 MiB | 0/8 |

Time to dispatch starts when the first client call returns. Growth is
the largest sampled rise in total cgroup charge above the start of the
pair. It covers both queries and the intervening wait. The lookup row
includes the initial heavy query in every trial.

![Dispatch times and cgroup growth for each of the 32 trials](evidence/ahti-admit/admission.svg)

## What waiting changed

* **Compared with immediate dispatch**, Savu lowered peak growth in
  seven of eight matched blocks. The median within-block reduction was
  71.2 MiB. The median second-query anonymous peak was 340.8 MiB with
  Savu and 436.4 MiB with immediate dispatch.
* **Compared with the timer**, Savu dispatched earlier in five blocks
  and later in three. The wait ranged from 10.18 to 16.62 seconds.
  Median paired time saved was 0.37 seconds. Savu had lower peak
  growth in four of eight blocks.
* **Small requests** received a permit on the first attempt seven
  times. One waited 1.09 seconds. All eight returned the requested ID.
  These were separate trials. The test did not run a lookup ahead of
  a heavy query already in a queue.

## What the guard knew

Before each pair we set the allowance so Savu had 384 MiB of growth
available above the initial charge. This experimental window was
well below the 6 GiB kernel limit. In the previous study, the largest
sampled increase in total charge for a first query was 361.9 MiB.
We rounded up to 368 MiB for each heavy request and chose 16 MiB for
a lookup. The guard held the reservation through the client response.
On insufficient room, the driver retried every 100 ms for up to
25 seconds. No request timed out.

**The estimate was too small for five of the 56 heavy calls.** Four
first queries and one fixed-pause second query grew by more than
368 MiB from their own pre-call readings. The largest increase was
383.7 MiB. A permit depends on the caller's growth estimate. These
observations cannot establish a safe bound.

The guard reads total charge, including file cache. In the first
guarded heavy pair, file charge fell by 107 MiB from the start of
the first query to the start of the second. The guard allowed the
second query while anonymous memory was still about 119 MiB higher
than at the first start. The next decision depends on what Linux
currently charges, even if the earlier allocation has been released.

## Scope of the result

Every heavy query was a distinct count over unique payloads. Ahti
returned HTTP 507 for all 56 and classified them as memory-limit
errors in its 256 MiB query pool with spill disabled. Savu decided
when to submit the requests. It did not raise Ahti's query budget.
A practical next test should include heavy queries that can finish
and measure successful work per second and queueing delay.

This was one shared Linux host, one server and eight blocks. The run
recorded 4,392 in-request Linux samples. The longest gap between sample
starts was 17.2 ms. Brief peaks could escape observation. There were
no cgroup limit hits or OOM events. A final SQL count verified all
one million rows.

[Method and replay](../experiments/ahti-admit/README.md) ·
[Per-trial results](evidence/ahti-admit/report.json) ·
[Compressed trace](evidence/ahti-admit/trials.jsonl.gz)
