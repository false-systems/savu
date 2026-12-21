# What changed when Linux released file cache?

**Extra headroom let both queues run together under either scheduler.**
Across eight 30-second trials with the extra room, Savu refused zero
reservation attempts. SQL and the worker held permits together for
96.2–97.9% of each trial. With about 512 MiB available, overlap ranged
from 1.0% to 22.2%. Alternating turns then shortened SQL waits at a
cost to worker throughput.

In the [earlier five-minute run](ahti-sustained-result.md), file
charge fell during the alternating trial and SQL throughput rose.
This time we varied the timing of a file release independently of
the scheduler. On each of four fresh million-row Ahti stores we ran
all four combinations in a different order.

## Same growth allowance, different room to run

We wrote and synced a private 384 MiB scratch file, then truncated it
to zero **before** or **after** Savu recorded the cgroup charge.
The guard set its ceiling to that reading plus 512 MiB. Both queues
started with the file empty. When the baseline included the file,
its release gave the guard more room for subsequent growth.

The table gives means across four stores. Four SQL clients and one
worker kept their queues supplied. SQL ran one request at a time
with a 224 MiB permit. Each worker chunk held 128 MiB of touched
anonymous pages for at least a third of a second. Completions
exclude drain. Overlap includes time holding pages idle.

| File released | Scheduler | Initial room | SQL answers | Worker chunks | Both permits live | Longest SQL wait¹ |
|---|---|---:|---:|---:|---:|---:|
| Before baseline | Retry | 511.9 MiB | 18.75 | 52.25 | 15.6% | 9.73 s |
| Before baseline | Alternate | 511.9 MiB | 35.75 | 35.25 | 4.1% | 3.67 s |
| After baseline | Retry | 879.5 MiB | 94.00 | 53.25 | 97.1% | 1.57 s |
| After baseline | Alternate | 893.4 MiB | 90.00 | 51.25 | 97.1% | 1.54 s |

¹ Mean of the four longest observed queue waits, one per trial.
A request still waiting at cutoff contributes the time already spent
waiting.

![Individual stores and means for headroom, SQL answers, worker chunks and overlapping permits](evidence/ahti-cache/cache.svg)

## What the scheduler changed

With about 512 MiB available, alternating changed SQL completions by
**+15, 0, +28 and +25** across the stores. Worker completions changed
by **−20, −5, −21 and −22**. On average, SQL gained 17 answers and the
worker gave up 17 chunks. The longest observed SQL wait fell on every
store. On store 2 under retry, SQL received 20 consecutive grants
ahead of an eligible worker and the worker went 11.25 seconds without
a completion. Alternating limited consecutive bypasses to one.

With extra room, the SQL differences were **−17, −21, +1 and +21**.
The guard never refused either side and the alternating dispatcher
yielded only twice across these four trials. With about 512 MiB
available the guard refused 7,234 attempts across both policies.
A request can retry many times. Every SQL call eventually succeeded.

Moving the release past the baseline added 75.25 SQL answers under
retry and 54.25 under alternating. Both policies improved on every
store. The estimated scheduling difference changed from +17 to −4
answers, an interaction of −21. Taking turns mattered most when
both sides had to wait for room. The extra room alone reproduced
high overlap under retry.

## How much confidence to put in the comparison

Two of 16 trials missed the 32 MiB file-charge tolerance. Store 2
under retry after baseline gained 313.4 MiB on priming. Store 4
under alternate before baseline gained 336.6 MiB. Both remain in the
table. Restricting the comparison to stores 1 and 3, where all four
trials met tolerance, gives **3,655 refusals before and zero after**.
Releasing after baseline added 78.5 SQL answers under retry and 49
under alternating in that subset.

A separate [pilot](evidence/ahti-cache/pilot.jsonl.gz) tried to
keep the file cached throughout load. File charge fell by as much
as 204 and 222 MiB in its two controls. We excluded that design and
archived its four traces and original source.

Competing work used an estimated 35.5–99.1% of the busiest monitored
CPU set. Each store ran each combination once. The artificial release
happened before dispatch, while the earlier run lost file charge
gradually during load. These measurements cannot tell us what fraction
of that earlier throughput gain came from scheduling, or which
scheduler will be faster on an idle host.

## Checks and next test

Including drain, the client verified **1,018 correct SQL answers** and
the worker completed **784 mappings**. All outstanding work finished
within 2.35 seconds of cutoff. All stores remained ready with one
million rows. There were no kernel limit hits or OOM events.

Peak sampled growth above the guard baseline was 420.0 MiB. Growth
in current charge minus file charge reached 460.2 MiB during load.
A low net peak can hide an increase elsewhere when cache disappears.
The largest driver sampling gap was 29.6 ms and the largest server
probe gap was 515.2 ms. Brief peaks could escape observation.

The next test should hold the absolute ceiling fixed across trials,
then release and refill a known file during load. Measure how quickly
each queue resumes, how many new requests Savu defers on refill and
what happens to work already admitted.

[Method and replay](../experiments/ahti-cache/README.md) ·
[Computed results](evidence/ahti-cache/report.json) ·
[Evidence hashes](evidence/ahti-cache/manifest.sha256)
