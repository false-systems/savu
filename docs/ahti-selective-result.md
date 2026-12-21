# Does waiting selectively improve throughput?

**Selective waiting cut time to extra requests by 74% compared with
fixed waiting. The throughput result depended on a single block.**
Over twelve trials, selective completed 832 MiB more mapped work and
14 more SQL requests than fixed. Leaving out the final block reversed
both differences. Immediate sizing had the highest total output in
this run.

The useful clue is what happened **after** the mapping finished.
Across all three policies, SQL stayed blocked until file truncation
in all 38 cases that started with 64 to just under 96 MiB available.
Starting the worker earlier often left a longer gap at the end of
the refill.

## The live comparison

The [earlier study](ahti-patience-result.md) suggested that waiting
for a larger grant might pay off when at least 96 MiB was available.
We fixed that cutoff before running two new million-row Ahti stores
on the same Linux host.

Ordinary jobs map 128 MiB. Once a file refill is confirmed and the
writer has returned its permits, a worker about to yield after a
224 MiB SQL refusal can make one extra request. All policies ask for
128 MiB immediately if it fits. When only 64 MiB fits, immediate
sizing asks for 64 MiB, fixed waits up to a nominal 600 ms, and
selective waits only if the first reading is at least 96 MiB.

A waiting worker can ask for 128 MiB as soon as it fits. It can take
64 MiB when its timer expires or 850 ms remain. Every attempt needs
a fresh refusal, at least 750 ms left and its own grant from Savu.
The worker holds no permit while waiting.

| Policy | Total wait | Extra MiB finished before truncation | All MiB during refills | All MiB during load | SQL answers | SQL response p95 |
|---|---:|---:|---:|---:|---:|---:|
| Immediate | 0 s | 2,624 | 15,296 | 52,928 | 585 | 5.64 s |
| Fixed 600 ms | 6.83 s | 2,688 | 14,464 | 50,560 | 538 | 5.72 s |
| Selective | 1.77 s | 2,880 | 15,936 | 51,392 | 552 | 5.70 s |

Each policy ran twelve 30-second trials with four refills apiece.
Wait sums elapsed time from the first eligible turn to the extra
request. All 87 opportunities produced a fresh grant. Each mapping
touches one byte per page and holds the memory for at least a third
of a second. Completed MiB measure synthetic job footprints. SQL
answers count completions during load. Response times include
queueing and drain.

![Wait, worker output and SQL differences in all twelve matched blocks](evidence/ahti-selective/selective.svg)

## Why the totals need care

Selective waited less in ten blocks, tied in one and waited longer
in one. It finished more mapped bytes than fixed in five blocks
and fewer in seven. SQL counts also rose in five and fell in seven.
The two stores gave different answers about throughput.

| Store | Median competing CPU | Policy | Wait | Mapped MiB | SQL answers |
|---|---:|---|---:|---:|---:|
| 1 | 13.8% | Immediate | 0 s | 28,672 | 332 |
| 1 | 13.8% | Fixed | 4.08 s | 28,736 | 330 |
| 1 | 13.8% | Selective | 1.02 s | 28,416 | 317 |
| 2 | 90.3% | Immediate | 0 s | 24,256 | 253 |
| 2 | 90.3% | Fixed | 2.75 s | 21,824 | 208 |
| 2 | 90.3% | Selective | 0.76 s | 22,976 | 235 |

Competing CPU is the store median of each trial's busiest monitored
CPU group after subtracting the measured workload. It varied within
blocks. In the last block, competing use reached 100% during fixed,
58% during immediate and 87% during selective. Selective beat fixed
by 1,216 MiB and 25 SQL answers in that block alone. Without it,
selective finished 384 MiB less and 11 fewer SQL answers. Omitting
any one block still left selective with 4.04 to 5.65 seconds less
waiting than fixed across the other eleven.

The table reports mean paired changes per trial. Brackets give the
middle 95% of 10,000 resampled means, keeping complete blocks
together within each store and target background.

| Outcome | Selective minus fixed | Selective minus immediate |
|---|---:|---:|
| Wait to extra requests | −421 ms [−595, −242] | +148 ms [+52, +256] |
| Mapped MiB during load | +69 [−21, +171] | −128 [−309, +53] |
| SQL answers | +1.2 [−1.9, +3.6] | −2.8 [−4.9, −0.7] |
| Per-trial SQL response p95 | −76 ms [−320, +176] | +104 ms [−91, +308] |

Background file charge stayed within 8 MiB of the 128 or 192 MiB
target in 141 of 144 refills. Keeping the ten complete blocks that
passed for all policies gives exactly 43,584 MiB each for selective
and fixed, with 483 and 480 SQL answers respectively. Immediate
completed 45,760 MiB and 525 answers. The earlier advantage of
fixed waiting over immediate sizing did not repeat. These comparisons
cannot isolate policy effects from varying CPU contention or establish
equivalent performance.

## Where the saved time went

Under fixed waiting, the twelve opportunities starting below 96 MiB
consumed 5.20 of the 6.83 seconds of waiting. All twelve still
finished with 64 MiB. Selective took 64 MiB immediately in its twelve
such cases. In the higher band, 96 to just under 128 MiB, both
policies finished 128 MiB before truncation four times in five
opportunities. Fixed had one late finish and selective fell back
to 64 MiB once.

After inspecting store 1 we checked what happened between returning
the extra permit and the next SQL grant or truncation, whichever
came first. The following table covers only initial readings from
64 to just under 96 MiB.

| Policy | Opportunities | SQL grants before truncation | Median gap after return | Fresh signals for another 64 MiB |
|---|---:|---:|---:|---:|
| Immediate | 14 | 0 | 1,356 ms | 11 |
| Fixed | 12 | 0 | 564 ms | 2 |
| Selective | 12 | 0 | 1,260 ms | 9 |

In nine selective cases a worker yielded again immediately after
a fresh SQL refusal showed at least 64 MiB free, with 883 to
1,547 ms left and no intervening grant. The dispatcher had already
used its one exception. **No second job was attempted.** The trace
cannot tell us whether another request would have succeeded, finished
on time or delayed SQL. When 128 MiB fit from the start, SQL resumed
before truncation in 27 of 34 cases. Treating every stall the same
could displace real SQL progress.

## Deadlines and data quality

* In store 2 trial 15, fixed waited 382 ms for room to grow from
  123.40 to 129.68 MiB. The worker requested 128 MiB with 891 ms
  left. Its grant lasted 911 ms and returned **23 ms after truncation
  began**. The other 86 extra jobs finished in time. The 750 ms
  start rule cannot guarantee a timely finish.
* The writer synced the full target by cutoff in 138 of 144 refills.
  Four were partial and two completed late. Three appends lacked
  confirmation before cutoff. Their permits stayed held through
  truncation. No exception ran on those refills.
* Both stores remained ready with one million rows. Including drain,
  clients verified 1,819 correct SQL answers and the worker finished
  1,268 mappings. No errors or queued jobs remained.
* Three refill windows used part of the 1 MiB allowance above
  960.25 MiB. Peak sampled charge was 960.82 MiB, below the
  961.25 MiB ceiling. Driver gaps reached 34 ms and server probe
  gaps reached 110 ms. Unsampled peaks remain possible.
* We excluded the entire first attempt at store 2 and repeated its
  order on a fresh store. In [trial 6](evidence/ahti-selective/excluded/trial6.jsonl.gz)
  the wall and monotonic clock offsets differed by 27.993 seconds,
  exceeding the existing 1 ms limit. The replay test verifies
  rejection. All counts above use the two accepted stores.

## Decision

Keep immediate sizing as the simplest experimental baseline. The
96 MiB rule reduced elapsed waiting, but the case for changing the
default on throughput grounds is weak. The next test should hold
CPU contention steady and compare one versus at most two 64 MiB
jobs only in the low-room cases. Require a fresh grant for each job
and count late finishes and SQL recovery alongside total mapped bytes.

[Protocol and tests](../experiments/ahti-selective/README.md) ·
[Computed report](evidence/ahti-selective/report.json) ·
[Store 1](evidence/ahti-selective/store1/trials.jsonl.gz) ·
[Store 2](evidence/ahti-selective/store2/trials.jsonl.gz)
