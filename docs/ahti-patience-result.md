# When should the worker wait for more memory?

**The 600 ms policy had the best combined result on this host.**
Compared with taking the first size that fit, it completed 2.5% more
mapped bytes and 4.9% more SQL requests. Extending the wait to
900 ms bought just 64 MiB more from extra jobs across twelve trials.
The worker finished 576 MiB less overall and SQL completed 44 fewer
requests than with 600 ms.

**The first memory reading helped predict when waiting would pay.**
When 96 to just under 128 MiB was available, the worker finished
a 128 MiB mapping in 14 of 15 opportunities under the two waiting
policies. With 64 to just under 96 MiB available, it did so in 3 of 35.
That makes selective waiting worth testing. We have yet to run that
policy live.

## What we changed

The [earlier sizing study](ahti-sizing-result.md) let a worker take
one extra job when a 224 MiB SQL request stalled after a file refill.
We replayed the traces that allowed only 128 MiB jobs. In 23 of 33
eligible stalls, 64 MiB fit first and 128 MiB did not. In 10 of those
23 stalls, room reached 128 MiB later, after a median 597 ms.
On the unchanged observations, waits of 0, 600, 900 and 1,250 ms
would have selected 128 MiB in 10, 16, 18 and 19 of the 33 stalls.

Changing a grant changes what happens next. We ran the first three
policies live on two new million-row Ahti stores on one Linux host.
Ordinary mappings stayed at 128 MiB. During the final two seconds
before file truncation, an eligible worker could request 128 MiB
immediately or wait for enough room. It could fall back to 64 MiB
when its timer expired or only 850 ms remained. It needed a fresh
SQL refusal, at least 750 ms left and a fresh Savu grant. It held
no permit while waiting. The next eligible turn could come after
the nominal wait.

## What finished

Each policy ran twelve 30-second trials with four refills apiece.
A mapping touches one byte per page and holds the memory for at
least a third of a second. Completed MiB measure synthetic job
footprints. SQL answers and total mapped bytes count completions
during load. Pooled SQL response time includes queueing and drain.

| Wait | Extra grants | Initially fit only 64 MiB | Of those, finished 128 MiB | Extra MiB before truncation | All mapped MiB | SQL answers | SQL p95 |
|---|---:|---:|---:|---:|---:|---:|---:|
| Immediate | 37 | 23 | 0 | 3,264 | 58,176 | 783 | 5.17 s |
| 600 ms | 39 | 28 | 8 | 3,712 | 59,648 | 821 | 5.12 s |
| 900 ms | 36 | 22 | 9 | 3,776 | 59,072 | 777 | 5.17 s |

![Initial room and elapsed wait for each policy, with completed bytes and SQL outcomes](evidence/ahti-patience/patience.svg)

The 600 ms policy finished 1,472 MiB more than immediate sizing.
Extra mappings accounted for 448 MiB of that difference. Ordinary
mappings contributed another 1,280 MiB during refills, while
completions outside refills fell by 256 MiB. The schedule changed
beyond the one extra grant. Attributing the entire gain to larger
mappings would overstate their contribution.

## Where the waiting time went

We split initial room at the midpoint between the two mapping sizes
after seeing early results on store 1. We kept that split for store 2.
The table includes both waiting policies and counts 128 MiB finishes
among opportunities where only 64 MiB fit at first.

| Initial room | Store 1 | Store 2 | Both stores with time for the full wait | Total time to request, all cases |
|---|---:|---:|---:|---:|
| 64 to below 96 MiB | 1/16 | 2/19 | 3/18 | 16.69 s |
| 96 to below 128 MiB | 8/9 | 6/6 | 14/15 | 3.95 s |

The lower group accounted for 81% of elapsed waiting time. It
also had more late opportunities. Restricting the comparison to
cases with time for the full nominal wait before the fallback
trigger leaves the same direction on each store. Four of the
50 opportunities triggered the fallback immediately. All 50
finished before truncation.

These are observations within the policies we ran. File size,
time remaining and prior queue history can all affect available
room. Skipping a wait can change subsequent opportunities. The
16.69 seconds cannot be counted as recoverable throughput.

## What Ahti was doing

We aligned Ahti's allocator probes with the Linux memory samples
for all 46 positive waits. In the probes wholly inside each wait,
Ahti had zero occupied SQL slots and zero pool bytes reserved.
File memory changed by at most 0.02 MiB. Both jemalloc held bytes
(resident minus active) and cgroup anonymous memory fell during
44 waits, including 27 that still ended with a 64 MiB mapping.

| Outcome | Waits | Median delay | Median change in held bytes | Median change in anonymous bytes | Median increase in available room |
|---|---:|---:|---:|---:|---:|
| Finished 128 MiB | 17 | 209 ms | −21.62 MiB | −17.75 MiB | 17.75 MiB |
| Finished 64 MiB | 29 | 605 ms | −22.95 MiB | −21.43 MiB | 22.68 MiB |

Two 512 MiB refills on store 1 show why the starting point matters.

* In trial 3, room rose from 109.98 to 130.06 MiB in 589 ms.
  Anonymous memory fell by 20 MiB and jemalloc held bytes fell by
  21.62 MiB. The worker finished 128 MiB with 860 ms to spare.
* In trial 14, room rose from 67.62 to 125.53 MiB in 903 ms.
  Anonymous memory fell by 57.86 MiB and jemalloc held bytes fell
  by 65.89 MiB. Even that larger drop left the worker 2.47 MiB
  short, so it took 64 MiB.

The measurements are consistent with Ahti returning idle allocator
memory. They cannot identify the owner of every page in a shared
cgroup or guarantee when more pages will become available.

## Variation and checks

Each block ran all three policies against the same target background
and file order. The table shows mean differences per trial against
immediate sizing. Brackets give the middle 95% of 10,000 resampled
means, keeping each block together within store and target.

| Outcome | 600 ms | 900 ms |
|---|---:|---:|
| Extra MiB completed | +37 [+16, +59] | +43 [+27, +64] |
| All MiB during refills | +144 [+11, +267] | +128 [+27, +219] |
| All MiB during load | +123 [+11, +219] | +75 [−27, +165] |
| SQL answers | +3.2 [+0.7, +5.9] | −0.5 [−2.3, +1.5] |
| Per-trial SQL response p95 | −59 ms [−183, +69] | +31 ms [−98, +156] |
| Mean time to next SQL grant after truncation | +5 ms [−7, +19] | +9 ms [−1, +18] |

The 600 ms policy completed more mapped bytes in eight of twelve
blocks and more SQL requests in nine. SQL tail latency remains
uncertain. The pooled p95 time to the next SQL grant after
truncation rose from 111 ms to 136 ms at 600 ms and 158 ms at
900 ms. That recovery measure covers one grant per refill. The
response p95 covers the entire request stream. Resampling describes
variation in these twelve blocks on one host.

* Background file charge was within 8 MiB of its 128 or 192 MiB
  target in 140 of 144 refills. Store 1 trial 4 measured about
  167 MiB against 192 MiB. Removing its whole block leaves 11
  matched trials per policy. The 600 ms policy still completed
  55,040 versus 53,760 MiB and 765 versus 740 SQL answers.
* All 144 refills finished syncing by cutoff. All 112 extra
  attempts received grants and finished before truncation, with
  at least 370 ms to spare. The earlier study recorded a late
  finish under the same 750 ms start rule.
* Both stores remained ready with one million rows. Including
  drain, clients verified 2,525 correct SQL answers and the worker
  finished 1,446 mappings. No errors or queued jobs remained.
* Four refills exceeded the 960.25 MiB working limit in samples.
  The highest reading was 960.74 MiB, below the 961.25 MiB ceiling.
  Driver gaps reached 21 ms and server probe gaps reached 78 ms.
  Unsampled peaks remain possible.

## Next experiment

Compare immediate sizing, the 600 ms policy and a policy that waits
up to 600 ms only when 96 to just under 128 MiB is initially
available. Keep the fresh guard call and deadline checks. Measure
whole-load bytes, SQL responses and recovery after truncation on
new stores. A selective rule has to earn its place against the
600 ms policy, especially under different CPU contention.

[Protocol and replay](../experiments/ahti-patience/README.md) ·
[Computed report](evidence/ahti-patience/report.json) ·
[Store 1](evidence/ahti-patience/store1/trials.jsonl.gz) ·
[Store 2](evidence/ahti-patience/store2/trials.jsonl.gz)
