# Leaving room for growth during file writes

**No sample exceeded 961.25 MiB in 128 refills, including the 32
with no extra allowance.** The 1 MiB setting finished the most
refills. Scheduling showed a larger difference. Alternating turns
finished 52 of 64 refills versus 32 of 64 with retry, while the
mapping worker completed fewer jobs.

We repeated the [confirmed writer experiment](ahti-materialized-result.md)
on one fresh Ahti store. We rotated four allowances through the same
eight workloads, changing the shared guard's budget only between
trials. Each setting got 32 four-second refill windows and 19,456 MiB
of requested writes. The Linux limit stayed at 6 GiB with swap off.

## What did the allowance cost?

| Extra allowance | Working limit | Peak service charge | Full by cutoff | Synced by cutoff | Writer refusals that would fit without the extra allowance |
|---:|---:|---:|---:|---:|---:|
| 0 MiB | 961.25 MiB | 960.16 MiB | 20/32 | 17,792 MiB | 0/1,745 |
| 1 MiB | 960.25 MiB | 960.20 MiB | 24/32 | 17,984 MiB | 14/1,650 |
| 4 MiB | 957.25 MiB | 957.18 MiB | 20/32 | 17,792 MiB | 50/1,586 |
| 16 MiB | 945.25 MiB | 944.24 MiB | 20/32 | 17,728 MiB | 195/1,836 |

The 1 MiB setting synced three more 64 MiB chunks than the control.
It wrote more in five matched refills, less in four and the same in
23. None of the four settings reached 832 MiB in any attempt.
The earlier zero-allowance run had 22 full refills and a 112 KiB
crossing. The fresh control had 20 and no crossing. These runs
cannot establish that any allowance prevents a crossing.

At 16 MiB, the extra allowance changed at least one writer refusal
in 25 of 32 refills. Only two final refusals would have fit without
it. In one, 49.22 MiB was available with no pending permits just
8.46 ms before truncation. Adding 16 MiB would have admitted the
64 MiB request at that instant. Whether it could sync by cutoff is
a separate question. Each refusal uses the actual charge and pending
promises at that decision. Repeated retries can refer to one chunk.

![Completion by scheduler, peak service charge and extra memory per append](evidence/ahti-allowance/allowance.svg)

## How often did charge grow faster than the file?

We sampled the service after each grant just before sending the
append command and again after the worker synced the file. Of 1,119
appends, 925 overlapped a SQL or mapping permit. In those overlapping
intervals, charge sometimes grew by over 180 MiB beyond the file
growth. The largest such change coincided with both permits and
roughly 181 MiB of additional anonymous memory.

For the **194 appends without another live queue permit**, the
difference between total charge growth and the 64 MiB write was
positive 76 times, zero 37 times and negative 81 times. The exact
256 KiB increase seen in the earlier crossing recurred 53 times.
The maximum was **512 KiB**. It stayed at 512 KiB when restricted
to the 153 pairs where shmem matched both file lengths exactly.
In 37 cases the pre-write reading left at most 16 MiB beyond the
chunk. Eleven of those grew by more than the chunk.

One example comes from trial 11, refill 4, chunk 9. Charge rose
from 870.117 to 934.617 MiB. Shmem grew by exactly 64 MiB, anonymous
memory held steady and kernel memory rose 144 KiB. That leaves
368 KiB unexplained by those counter changes. The counters update
and are read separately. The pre-write reading also follows the
guard decision. These data cannot identify an allocation responsible
for every extra byte. In particular, 512 KiB is a sampled maximum.

## When the smaller job could fit

| During the refill windows | Retry | Alternating turns |
|---|---:|---:|
| Full by cutoff | 32/64 | 52/64 |
| Synced by cutoff | 33,536 MiB | 37,760 MiB |
| SQL completions | 154 | 243 |
| Mapping completions | 491 | 214 |
| Neither queue completed work in the last two seconds | 0/64 | 37/64 |
| Appends with no overlapping queue permit | 3/529 | 191/590 |

With retry, the mapping worker completed work in the last two
seconds of every refill. SQL completed none in that interval.
All 27 final writer refusals under retry had 128 MiB pending,
the mapping request size.

Alternating turns can leave the smaller job waiting behind a
224 MiB SQL request. In **13 of the 37 quiet endings**, replay
found three consecutive events after the writer finished. The
mapping worker yielded, SQL was refused with zero pending and
at least 128 MiB available, then the worker yielded again.
The remaining quiet endings lack this evidence.

The clearest case was **576 MiB**. All eight alternating-turn
refills reached the target within 1.63 seconds of the first
request. Neither queue completed anything in the final two seconds.
Each refill contained 44–72 of those sequences with room for a
mapping. With retry, five of eight reached the target and the
worker completed three or four mappings in each final two seconds.
The observations show repeated chances to try the smaller request.
Only a fresh guard decision could admit it.

## Confidence and next test

All 32 trials drained. Including drain, Ahti returned 2,471 correct
SQL answers and the worker completed 1,568 mappings. The store
remained ready with one million rows. Five appends synced late and
kept their permits through truncation. Three had no independent
post-sync sample before truncation. We retained all attempts.
The other 125 passed the independent file-charge check.

This is one store with a deterministic order. Retry ran in the
first and last blocks and alternating turns in the middle four.
Estimated competing CPU use ranged from 6% to 99%. Driver sampling
gaps reached 67 ms and server probe gaps 581 ms. The added probes
also take time. These measurements cannot establish a throughput
ranking or exclude unsampled peaks.

For the next test, keep 1 MiB as an experimental allowance and
compare alternating turns with one bounded exception at 576 and
640 MiB. Once the writer finishes, let a waiting mapping try the
guard once if SQL was refused with enough room for the smaller
request. Give SQL the next turn. Measure whether the worker makes
progress, how long SQL waits after truncation and whether peak
charge or file completion changes. Rotate the schedulers within
each workload.

[Method and replay](../experiments/ahti-allowance/README.md) ·
[Computed comparison](evidence/ahti-allowance/report.json) ·
[Compressed trace](evidence/ahti-allowance/trials.jsonl.gz)
