# How much scratch does a waiting SQL request need?

**When all three policies saw a fresh shortage they could cover,
all three finished SQL before cutoff in 14 of 14 matched positions.**
Rounding up to a 4 KiB page released 909.3 MiB in total, 49% less
than the fixed policy's 1,792 MiB. The median time to the next grant
in those positions rose from 27 to 41 ms.

**The fixed policy finished more requests early across all refills.**
It also released scratch when there was no clear signal to act on.
No three-policy block met the CPU matching criteria. The experiment
leaves the effect on overall throughput unresolved.

## What we measured

We ran 144 refills on two fresh million-row Ahti stores on one
Linux host. At one second before cutoff, the writer could discard
up to 128 MiB from a fully published private scratch file. We kept
the [earlier workload](ahti-progressive-result.md) and moved the
driver to CPUs 0 and 3. Each policy ran twelve 30-second trials
with four refills each. Every block used the same target background
charge and sequence of file sizes for all three policies.

The fixed policy discarded 128 MiB whenever the file was ready.
The others used the latest SQL refusal within 100 ms with no pending
promises and no intervening grant. They rounded the missing bytes
up to a 64 MiB chunk or 4 KiB page. Both skipped the release if the
signal was missing or the shortage exceeded the cap. Every request
still needed a fresh Savu grant for 224 MiB. Only synthetic scratch
could be discarded. Ahti's stored data was untouched.

| Policy | Files ready | Files trimmed | Total trimmed | New grants | Also finished | Median grant delay |
|---|---:|---:|---:|---:|---:|---:|
| Fixed 128 MiB | 38 | 38 | 4,864 MiB | 32/48 | 28/48 | 493 ms |
| Whole chunks | 39 | 17 | 1,536 MiB | 19/48 | 18/48 | 1,034 ms |
| Whole pages | 36 | 22 | 1,678.6 MiB | 24/48 | 22/48 | 994 ms |

We counted the first new SQL reservation that started in the final
second and received its grant before cutoff. A finish required the
same request to return its permit before cutoff. Median delay starts
at the scheduled step and includes grants after cutoff. The order
of early finish counts was the same on both stores.

![Release volumes, SQL answers and competing CPU use by trial](evidence/ahti-deficit/deficit.svg)

## What did the adaptive rules miss?

The table shows early finishes divided by refills in each state.
The states describe the dispatcher at decision time, before the
worker received its command. They can differ across policies.

| State | Fixed | Chunks | Pages |
|---|---:|---:|---:|
| Fresh shortage within cap | 18/18 | 17/17 | 22/22 |
| Other permits outstanding | 7/10 | 1/9 | 0/6 |
| Shortage above cap | 2/8 | 0/12 | 0/7 |
| No recent qualifying refusal, no pending permits | 1/2 | 0/1 | 0/1 |
| File late | 0/10 | 0/9 | 0/12 |

All 57 cases with a fresh shortage within the cap finished early.
**Ten of the fixed policy's 28 early finishes came outside that
condition.** Seven came while another permit was outstanding at
decision time. A permit can return during the remaining second.
A one-time decision to skip a busy queue misses that possibility.
These counts cannot tell us how many of those requests would have
finished without the trim.

Keeping only positions within a block where all three trials had a
fresh shortage within the cap gives a narrower comparison. The
shortages themselves can still differ. The 14 positions represent
repeated observations of this workload.

| Policy | Early finishes | Total trimmed | Median grant delay | Longest delay |
|---|---:|---:|---:|---:|
| Fixed | 14/14 | 1,792 MiB | 27 ms | 64 ms |
| Chunks | 14/14 | 1,216 MiB | 25 ms | 53 ms |
| Pages | 14/14 | 909.3 MiB | 41 ms | 268 ms |

## Why an exact release can need another retry

Among the 57 cases, we could observe a fresh SQL attempt starting
after the trim and finishing before cutoff without an intervening
grant in 42. The first attempt succeeded in 10/10 fixed, 11/11
chunk and 17/21 page cases. Grants during trim can escape this check.
The four remaining page cases were short by **4, 36, 124 and 128 KiB**
with no pending permits. All eventually succeeded. In store 2,
trial 5, refill 3, releasing 71.0117 MiB left SQL 124 KiB short.
The grant arrived 275 ms after the scheduled step.

We also applied every sizing rule to the same two consecutive
pre-release refusal readings. We sized on the first and checked fit
on the second, holding other work fixed and assuming immediate
byte-for-byte return. The 57 qualifying pairs were a median 27.4 ms
apart. This exploratory subset uses a different eligibility test
from the live counts above.

| Replay sizing | Second shortage covered | Total modeled release |
|---|---:|---:|
| Fixed | 57/57 | 7,296 MiB |
| Chunks | 57/57 | 5,632 MiB |
| Pages | 53/57 | 4,048.6 MiB |
| Pages plus 64 KiB | 53/57 | 4,052.2 MiB |
| Pages plus 256 KiB | 57/57 | 4,062.9 MiB |

The largest modeled miss was 248 KiB. An extra 256 KiB is a
candidate for a live test. The replay cannot establish a safe
margin or predict whether SQL will receive a grant.

## CPU controls and limits

Service and driver affinity stayed separate. We measured competing
work on both CPU sets and their hardware siblings. Before each trial
we waited up to 30 one-second intervals for all groups to reach at
most 15% competing use. Only 15 of 36 trials passed that screen.
We retained every trial.

| Policy | Mean competition in busiest group | SQL before first step | SQL during all loads | Mapped MiB |
|---|---:|---:|---:|---:|
| Fixed | 34.4% | 113 | 609 | 57,216 |
| Chunks | 45.4% | 106 | 553 | 53,504 |
| Pages | 47.4% | 92 | 541 | 53,632 |

None of the twelve blocks had three quiet starts, at most 15%
competition per load and a spread of five percentage points or less.
Only one fixed and page pair met those limits in an exploratory
pairwise comparison. It had three versus two early finishes and 89
versus 93 full-load answers. No fixed and chunk pair qualified.
The groups already differed in the first six seconds of each trial.
The paired resampling results in the report cannot remove this bias.

## Checks and next test

Both stores remained healthy. Including drain, clients verified 1,847
correct SQL answers and 1,353 completed mappings with no errors or
queued jobs left. Files reached their full target by cutoff in
137/144 refills. All 144 background medians stayed within 8 MiB
of target. Peak sampled charge was 960.59 MiB against a 961.25 MiB
ceiling. Driver and server sampling gaps reached 46 and 97 ms, so
brief peaks may be unobserved.

A follow-up should use dedicated CPU capacity. Separate the decision
to release from the amount released. For a busy queue, recheck once
when the outstanding permit returns, provided time remains. For a
fresh shortage, compare page rounding with and without the 256 KiB
margin. Preserve the cap and fresh grant check in both cases.

[Protocol and tests](../experiments/ahti-deficit/README.md) ·
[Computed report](evidence/ahti-deficit/report.json) ·
[Store 1](evidence/ahti-deficit/store1/trials.jsonl.gz) ·
[Store 2](evidence/ahti-deficit/store2/trials.jsonl.gz)
