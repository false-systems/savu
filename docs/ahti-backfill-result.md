# When can a smaller job run while SQL waits?

**Time remaining mattered as much as available memory.** With at
least 750 ms left, all 16 extra mappings finished before file
truncation. Asking as soon as the mapping fit admitted 22, of which
four ran past truncation. Both policies reduced the number of refills
where neither queue completed anything in the last two seconds.

The strongest repeatable result was at **512 MiB**. At 576 MiB,
the size that motivated the [previous investigation](ahti-allowance-result.md),
the opportunity moved by more than a second across runs. Memory
outside the test file helps explain why.

## What we changed

We ran 144 refills in 36 trials across two fresh Ahti stores with
one million rows each. Each block ran all three policies on the
same four targets. Each store used every possible policy ordering
once. The 6 GiB Linux limit, 961.25 MiB experimental ceiling,
1 MiB extra allowance and original Savu guard stayed fixed.

When both queues are waiting, strict alternation can make a 128 MiB
mapping yield while the guard refuses a 224 MiB SQL request.
We tested two ways to let the mapping try once after the writer
finished and returned every permit.

* **Immediate** allows one fresh guard call if the immediately
  preceding SQL refusal showed at least 128 MiB free, no pending
  promises and a reply at most 100 ms old.
* **Timed** also requires the refusal request to start in the
  last two seconds and the mapping request to start with at least
  750 ms left before scheduled truncation.

A refusal consumes the exception. After a grant, SQL gets the next
turn. These are experimental host policies. Savu's production code
and ledger are unchanged.

## Progress and cost

| Measurement | Strict | Immediate | Timed |
|---|---:|---:|---:|
| Quiet endings across all targets | 41/48 | **26/48** | 31/48 |
| Quiet endings at 576 MiB | 10/12 | **4/12** | 8/12 |
| Mappings completed during refills | 124 | 137 | **141** |
| SQL answers during refills | 137 | 140 | 145 |
| Extra mappings still holding permits at truncation | — | 4/22 | **0/16** |
| Full file synced by cutoff | 47/48 | 46/48 | 47/48 |
| Synced by cutoff out of 29,184 MiB | 29,120 | 29,056 | 29,120 |
| First new SQL grant after truncation, p95 | 129 ms | 177 ms | 102 ms |
| First new SQL grant after truncation, maximum | 228 ms | 185 ms | 290 ms |
| SQL response including queue time, pooled p95 | 4.71 s | 4.68 s | 4.55 s |
| Peak service charge | 960.46 MiB | 960.56 MiB | 960.33 MiB |

![Quiet endings by target and the actual lifetime of every extra mapping](evidence/ahti-backfill/backfill.svg)

The timed policy had fewer quiet endings than strict in nine
matched blocks, tied in two and had more in one. It gained 17
mapping completions during refills. The immediate policy gained 13.
These are differences in totals. Other mappings and SQL requests
can change position after a grant.

The four immediate overruns lasted 121–235 ms past truncation start.
In three cases SQL received its next grant while the mapping still
held its permit. The remaining case involved an 815 ms mapping.
Even a request with 750 ms left could outlast the file. The smallest
observed cushion for a timed mapping was 327 ms.

## Why the 576 MiB result changed

With a 960.25 MiB working limit, a fully written 576 MiB file and
zero other pending promises, **256.25 MiB** is the most the rest of
the service can occupy for a 128 MiB mapping to fit. At 512 MiB that
budget is 320.25 MiB. At 640 MiB it shrinks to 192.25 MiB.

We replayed the strict traces and asked when a qualifying SQL
refusal was immediately followed by a worker yield. Each cell counts
refills with at least one such opportunity in the last two seconds.

| Target | Any time left | At least 250 ms | At least 500 ms | At least 750 ms | At least 1 s |
|---|---:|---:|---:|---:|---:|
| 512 MiB | 12 | 12 | 12 | 12 | 11 |
| 576 MiB | 11 | 8 | 4 | 3 | 3 |
| 640 MiB | 1 | 0 | 0 | 0 | 0 |
| 704 MiB | 0 | 0 | 0 | 0 | 0 |

At 576 MiB, the first opportunity arrived with a median **443 ms**
left among the eleven refills with one. The earlier eight refills
had a median **1,492 ms** left. All eight would have met the
750 ms timing rule. Only two of those eight used the same 1 MiB
allowance. We kept the old traces out of the matched policy results.

We then measured charge one second before cutoff, restricting the
comparison to intervals with the complete file, no intervening
grant and a nearby driver sample. Each memory column is a separate
median. File memory outside shmem includes other charged file pages.

| 576 MiB controls | Samples | Charge outside test file | Anonymous | File outside shmem | Opportunities with 750 ms left |
|---|---:|---:|---:|---:|---:|
| Earlier sweep, all allowances | 8/8 | 226.3 MiB | 208.7 MiB | 14.9 MiB | 8/8 |
| Earlier sweep, 1 MiB only | 2/2 | 230.8 MiB | 212.4 MiB | 14.0 MiB | 2/2 |
| New store 1 | 6/6 | 303.1 MiB | 222.3 MiB | 71.4 MiB | 0/6 |
| New store 2 | 5/6 | 250.8 MiB | 232.2 MiB | 19.8 MiB | 3/6 |

Store 1 carried about 52 MiB more file memory outside shmem than
store 2 at that point. On store 1 even the lowest sampled charge
outside the test file was 273.4 MiB, already above the 256.25 MiB
budget. The live timed policy admitted zero extra mappings at 576 MiB
on store 1 and four on store 2.

Within the twelve new strict 576 MiB refills, anonymous charge
fell a median 94.4 MiB between the first and last qualifying
zero-pending SQL refusals. File charge changed by a median
0.04 MiB. These intervals had no intervening grant and the reported
shmem stayed equal to file length. This helps explain how a mapping
could become affordable late while the writer did nothing. The
counters cannot tell us which allocator released memory or why
background file charge differed across stores.

## What the margin absorbed

No periodic, confirmation or append sample crossed 961.25 MiB.
Eight refill windows had periodic readings above the 960.25 MiB
working limit. The largest excess over that limit was 320 KiB.
Only one extra mapping had an above-working-limit sample during
its permit lifetime.

In store 2, trial 15, a 576 MiB refill left 128.44 MiB available
at the SQL refusal. The timed mapping requested its own permit
32 microseconds later. Charge reached 960.3047 MiB while it held
the permit, 56 KiB into the allowance. It returned the permit 657 ms
before truncation. This establishes overlap, without attributing
the entire rise to that mapping.

All 144 refills passed the independent file-charge check. One
704 MiB file synced in time but lacked confirmation before cutoff.
Its final permit stayed live through truncation. Both stores
drained, remained ready and retained one million rows. Including
drain, the clients verified **2,782 SQL answers** and the worker
finished **1,368 mappings**. There were no errors or abandoned jobs.

## How much confidence to put in the differences

The table gives mean changes per matched four-refill block relative
to strict alternation. Brackets show the middle 95% of 10,000
bootstrap means, resampling whole blocks within each store.

| Outcome | Immediate minus strict | Timed minus strict |
|---|---:|---:|
| Quiet endings | −1.25 [−1.83, −0.75] | −0.83 [−1.25, −0.33] |
| Quiet ending at 576 MiB | −0.50 [−0.75, −0.25] | −0.17 [−0.50, +0.17] |
| Mappings completed during refills | +1.08 [0, +2.25] | +1.42 [+0.50, +2.25] |
| SQL answers during refills | +0.25 [−0.67, +1.17] | +0.67 [−1.00, +2.08] |
| Mean wait for a new SQL grant after truncation | +9 ms [−7, +28] | −7 ms [−23, +13] |
| Per-trial SQL response p95 | −62 ms [−318, +192] | −167 ms [−367, +37] |

The primary 576 MiB result favors the immediate attempt for reducing
quiet endings. The timed result at that size remains uncertain.
The SQL ranges include both improvements and regressions. Time to
the first new SQL grant also had a longer worst case under the timed
policy. We cannot claim that SQL pays no cost.

A negative control compared the first file in each trial, before
the exception could change that file's progress. Synced bytes
matched in all twelve blocks. Elapsed writer time still varied.
The timed-minus-strict mean was +58 ms with a resampled range
from −199 to +328 ms. Estimated competing CPU use spanned 3–100%.
Driver sampling gaps reached 41 ms and server gaps reached 431 ms.
Short peaks can be missed. These ranges describe two stores on one
Linux machine with deterministic order and possible carryover.

## How this relates to scheduling research

[Feitelson and Mu'alem Weil's work on backfilling](https://www.cs.umd.edu/~hollings/cs818z/s99/papers/feitelson.pdf)
describes protecting the first waiting job's projected start while
filling unused capacity. Here the host knows when it plans to
truncate the file. It cannot promise when SQL will fit. We therefore
measure SQL recovery directly and limit each file to one exception.

[Meta's MobileLab evaluation](https://engineering.fb.com/2018/10/19/android/mobilelab/)
uses repeated comparisons with no expected change to expose benchmark
noise. Our first-file check serves a narrower purpose because only
the period before the first exception is a control. Keeping whole
blocks together also reflects the multiple sources of variation
discussed by [Kalibera and Jones](https://arxiv.org/abs/2007.10899).

## Next decision

Keep the timed rule experimental. It improved progress most
consistently at 512 MiB. At 576 MiB, test whether smaller mappings
can finish earlier under different background file charges. Cross
64 and 128 MiB mappings with controlled amounts of resident file
memory on fresh stores. Compare **bytes of useful work** alongside
job counts, SQL recovery and peak charge. Smaller jobs alone can
inflate completion counts.

[Study protocol and replay](../experiments/ahti-backfill/README.md) ·
[Computed report](evidence/ahti-backfill/report.json) ·
[Store 1 trace](evidence/ahti-backfill/store1/trials.jsonl.gz) ·
[Store 2 trace](evidence/ahti-backfill/store2/trials.jsonl.gz)
