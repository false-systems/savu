# Can releasing part of a file bring SQL forward?

**Yes. With 128 MiB scheduled for early release, 31 of 48 refills
admitted and finished a new SQL request in the final second. Keeping
the full file gave 8 of 48.** The 128 MiB policy improved that count
in eleven of twelve matched blocks. A 64 MiB release gave 20 of 48.

**Whole-trial throughput remains uncertain.** The 128 MiB group
finished 610 SQL requests across the full loads, compared with 666
for the control. That group also faced more competing CPU use and
was already completing fewer requests before the first release.

## What we ran

In the [earlier replay](ahti-headroom-result.md), SQL often started
while a scratch file was shrinking. We tested whether releasing a
disposable part earlier could move a query into the last second of
the refill.

We ran 144 refills on two fresh million-row Ahti stores on one
Linux host. One second before the usual cutoff, a worker kept its
full scratch file or truncated the last 64 or 128 MiB. All arms
verified the retained boundary and kept the rest until cutoff.
Only a private, memory-backed synthetic file was eligible. Ahti's
stored data was untouched. The release never gave the queue advance
credit. Each job needed its own fresh grant from Savu.

A file that had not been fully written, synced and confirmed at
the scheduled step skipped the command. The primary comparison
includes those refills. Each policy ran twelve 30-second trials
with four refills apiece. All used the same immediate mapping
policy, 224 MiB SQL permits and 960.25 MiB working limit.

## What happened in the final second?

We looked for the first new SQL reservation call starting at or
after the scheduled step. A grant had to return before the original
cutoff. To count a finish, the same request also had to return
its permit before that cutoff. A query already in flight could
not count. Median time to grant includes grants after cutoff.

| Scheduled release | Files ready | New grant | Also finished | Median time to grant |
|---|---:|---:|---:|---:|
| Keep full file | 42/48 | 11/48 | 8/48 | 1,029 ms |
| 64 MiB | 41/48 | 23/48 | 20/48 | 1,005 ms |
| 128 MiB | 41/48 | 34/48 | 31/48 | 355 ms |

![Cumulative time to a new SQL grant and total completed work by release size](evidence/ahti-progressive/progressive.svg)

The effect appeared on both stores. On store 1, the 128 MiB group
finished 12 new requests before cutoff versus 4 for the control.
On store 2 the counts were 19 versus 4. Omitting any single block
left 20 to 24 additional finishes across the remaining eleven blocks.

### Did file readiness explain the difference?

We added two comparisons after observing late publications in the
first block. Each keeps only matching refill positions within a block.

| Comparison | Keep full file | Release 64 MiB | Release 128 MiB |
|---|---:|---:|---:|
| New grants when all files were ready | 10/38 | 21/38 | 34/38 |
| Also finished | 7/38 | 19/38 | 31/38 |
| New grants when all were ready and SQL had just stalled | 5/14 | 10/14 | 13/14 |
| Also finished | 4/14 | 10/14 | 12/14 |

The last comparison requires a SQL refusal in the previous 100 ms
with zero pending promises and no intervening grant in each trial.
It is a small subset. In the 128 MiB group the median time to grant
in those positions was 31 ms, compared with 1,017 ms in the control.

## When does releasing part of the file help?

For issued commands with a recent uncontested SQL refusal, we
measured how much more room the 224 MiB request needed immediately
before the step. The table counts new grants before cutoff. These
are observed groups and can differ between trials.

| Additional room needed | Keep full file | Release 64 MiB | Release 128 MiB |
|---|---:|---:|---:|
| Up to 64 MiB | 8/12 | 12/12 | 9/9 |
| Above 64 through 128 MiB | 0/8 | 7/8 | 10/10 |
| Above 128 MiB | 0/10 | 0/11 | 3/10 |

The 128 MiB step covered the measured deficit in 19 cases. All
19 admitted and finished a new SQL request before cutoff. Room
can also change while the file shrinks. For example, on store 1
trial 12 the deficit was 88.88 MiB. The worker released 64 MiB
and anonymous memory fell by 25.93 MiB. SQL got a grant 50 ms
after the scheduled step.

The [earlier low-room pattern](ahti-headroom-result.md) used a
different point in time. When the first eligible worker turn
before the step showed 64 to below 96 MiB available, the control
admitted zero new SQL requests in the final second across 14 such
cases. The 64 MiB policy admitted 6 of 12 and finished 4. The
128 MiB policy admitted and finished all 9. These counts are too
small to establish a universal cutoff.

### Did Linux actually release the memory?

Every issued command had independent samples showing the original
file charge and the expected retained charge. In 32 early-release
cases we also captured a sample after the step started and before
SQL asked again where total charge had fallen to 736.25 MiB or
below. No competing grant intervened. Adding back just the observed
fall in shmem would have put every one of those samples over that
threshold. Six control cases also crossed the threshold, with no
scratch release needed.

On store 1, trial 14, the 512 MiB refill was 106.69 MiB short of
room for SQL. The worker released 128 MiB. The first fitting sample
showed a 128 MiB drop in total charge and no change in anonymous
memory. Savu granted SQL 30.37 ms after the scheduled step. Ahti
showed an occupied SQL slot and a positive pool reservation while
384 MiB of scratch remained charged. The query finished before
the remaining file was released.

Across all policies, all 68 early grants had an occupied SQL slot
and a subsequent sample with scratch still charged before cutoff.
A positive execution pool reservation appeared in 62 of them.
Short intervals can fall between probes.

## Why this does not establish a throughput gain

Each mapping touches every page and holds the memory for at least
one third of a second. Mapped MiB measure the footprint of completed
synthetic jobs. Load totals stop at 30 seconds. Pooled SQL response
time includes queueing and drain.

| Scheduled release | SQL answers during refills | All SQL answers | Mapped MiB during refills | All mapped MiB | SQL p95 |
|---|---:|---:|---:|---:|---:|
| Keep full file | 72 | 666 | 14,784 | 55,104 | 5.33 s |
| 64 MiB | 97 | 549 | 16,512 | 51,712 | 5.81 s |
| 128 MiB | 113 | 610 | 19,200 | 57,472 | 5.24 s |

With 128 MiB assigned, SQL completed 41 more requests during refills
and 97 fewer outside them. The 56-request overall shortfall came
from store 1, where SQL finished 253 versus 312. On store 2 the
counts were 357 versus 354.

Competing CPU use averaged 32%, 57% and 47% in control, 64 MiB and
128 MiB trials respectively, using each trial's busiest monitored
CPU group. In an exploratory check of the first six seconds of each
trial, **before the first scheduled release**, those groups had
already completed 114, 88 and 98 SQL answers respectively. We cannot
attribute the full-load differences to the release policy alone.

The table shows mean changes per 30-second trial versus control.
Brackets give the middle 95% of 10,000 resampled paired means,
preserving store and background target. These ranges measure
sensitivity to the observed blocks. They cannot correct CPU imbalance.

| Outcome | Release 64 MiB | Release 128 MiB |
|---|---:|---:|
| New SQL jobs finished before cutoff | +1.00 [+0.58, +1.42] | +1.92 [+1.42, +2.33] |
| Mean delay to next SQL grant | −283 ms [−330, −237] | −460 ms [−547, −380] |
| All SQL answers | −9.8 [−12.5, −7.2] | −4.7 [−11.0, +1.0] |
| All mapped MiB | −283 [−475, −117] | +197 [−112, +480] |
| Per-trial SQL response p95 | +448 ms [+257, +672] | +17 ms [−227, +270] |

## Checks and next decision

* The writer synced the full target by cutoff in 140 of 144 refills.
  Four 576 MiB refills were partial. No append lacked confirmation.
  All 144 background medians stayed within 8 MiB of target.
* Both stores remained ready with one million rows. Including drain,
  clients verified 1,969 correct SQL answers and the worker finished
  1,357 mappings. No errors or queued jobs remained.
* Three refill windows used part of the 1 MiB allowance. Peak sampled
  charge was 960.50 MiB, below the 961.25 MiB ceiling. Driver gaps
  reached 49 ms and server probe gaps reached 129 ms. Unsampled
  peaks remain possible.

The 128 MiB step is worth testing when a host already knows it can
discard that much scratch and an earlier answer matters. A production
default needs a repeat under controlled CPU load. Compare fixed
release with releasing just enough whole chunks to cover the latest
deficit. Keep the fresh guard call and measure the cost of making
the data disposable in a real workload.

[Protocol and tests](../experiments/ahti-progressive/README.md) ·
[Computed report](evidence/ahti-progressive/report.json) ·
[Store 1](evidence/ahti-progressive/store1/trials.jsonl.gz) ·
[Store 2](evidence/ahti-progressive/store2/trials.jsonl.gz)
