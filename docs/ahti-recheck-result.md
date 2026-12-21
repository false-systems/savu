# Should Savu reconsider scratch release when a permit returns?

**Yes, in this single-waiter test.** When a worker held a permit at
the first SQL attempt, SQL finished within one second in **31 of 32**
windows with a second release decision and **1 of 32** with only
the initial decision. The median paired improvement in completion
time was 611 ms. Adding 256 KiB to the release showed no first-retry
benefit here.

This test used a real SQL query and a private synthetic scratch
file. We could pin the service and driver separately on this host.
We could not reserve dedicated cores. No complete block met the
CPU matching criteria. The experiment leaves sustained throughput
and the effect under dedicated CPU capacity open.

## What changed when the worker finished?

The [earlier experiment](ahti-deficit-result.md) found seven early
answers in cases where a sizing policy would have skipped a release
because another permit was outstanding. We reproduced that condition
on two fresh million-row Ahti stores in 64 one-second windows.
Another 32 windows started without a competing permit.

In each busy window, a worker touched a 64 MiB mapping and held its
permit while SQL first tried to reserve 224 MiB. The initial refusal
could never trigger a trim while those bytes were pending. We scheduled
the worker to unmap after 200 or 450 ms and return the permit.

**Every policy immediately retried SQL after the return.** The
recheck policies could also act on a fresh refusal with zero pending
bytes. They discarded just enough of a disposable 512 MiB file to
cover the measured shortage, rounded up to a 4 KiB page, optionally
adding 256 KiB. No policy released more than 128 MiB early. A fresh
Savu grant was required before dispatch. The scheduled cutoff stayed
at one second, when the worker released the rest of the file.

| Decision when initially busy | Early grants | Also finished | Median time to grant | Median time to finish |
|---|---:|---:|---:|---:|
| Once, exact | 1/16 | 1/16 | 1,030 ms | 1,277 ms |
| Once, padded | 0/16 | 0/16 | 1,035 ms | 1,286 ms |
| Recheck, exact | 16/16 | 16/16 | 384 ms | 659 ms |
| Recheck, padded | 15/16 | 15/16 | 491 ms | 705 ms |

A finish includes the SQL permit return. Medians include late
answers. We paired each recheck with the one-time decision in the
same block at the same padding. SQL finished sooner in 31 pairs
and later in one. The two comparisons in each block share a store
and workload. The recheck policies released 2,857.9 MiB of synthetic
scratch early in total across these windows. The one-time policies
kept all scratch until cutoff.

![SQL completion times by permit return schedule and release policy](evidence/ahti-recheck/recheck.svg)

## What explains the exceptions?

**The recheck that missed the deadline exceeded the cap.** In
store 1, block 5, the padded policy saw a shortage of 136.38 MiB.
It kept the file. The grant arrived at 1,026 ms. The unpadded
trial in that block faced a smaller shortage. Padding did not
cause the skipped release.

**The control that finished early recovered without a trim.** In
store 2, block 5, the first refusal after return showed a 35.375 MiB
shortage. From the first sample after the zero-byte command to the
last sample before the grant, anonymous memory fell from 244.03 to
203.76 MiB. Shared memory stayed at 515 MiB. Savu granted SQL at
627 ms and the permit returned at 826 ms.

For 19 of the 31 early grants after a positive trim in busy windows,
we had an independent sample after the command and within 25 ms
before the successful request, with the expected shared memory charge.
In all 19, adding the discarded bytes back to the observed charge
would put the request over the 960.25 MiB working limit. This checks
the sampled arithmetic. It cannot establish when those requests
would have succeeded had the file stayed intact.

## Did the extra 256 KiB help?

Across all 96 windows, every positive trim was followed by a grant
on the first retry. Exact sizing achieved **30/30** and padding
**27/27**. In the 21 blocks where both recheck policies saw a
shortage within the cap, they tied on first-retry success every time.
There was no observed miss for padding to prevent.

The previous workload had continuous arrivals and competing mappings.
Here, a single SQL waiter retried after the mapping was gone.
This result leaves the value of padding under ongoing contention
unresolved. A 256 KiB margin should remain experimental.

## Limits and checks

* We targeted shortages of 32, 80 and 112 MiB. Prior query memory
  sometimes pushed the actual shortage above 128 MiB. Eight windows
  exceeded the cap. One idle window received a grant immediately.
  We retained all windows.
* In an exploratory comparison, 13 of the 16 busy blocks had a
  shortage within the cap in all four trials. The recheck policies
  finished early in 26/26 windows there, versus 1/26 for the
  one-time policies. All four policies finished early in each of
  the five similarly eligible blocks without a competing permit.
* Three of 24 blocks passed the initial CPU screen. None passed
  the full check requiring at most 15% competing use and a spread
  of at most five points. In busy windows, mean competition in the
  busiest group was 53.8% with a recheck and 52.6% without one.
  Individual windows varied widely.
* Both stores finished healthy with a million rows. All 96 SQL
  answers matched the expected distinct count and server counters.
  All guard balances returned to zero. Peak sampled service charge
  was 945.55 MiB against a 961.25 MiB ceiling. Sampling gaps reached
  33.8 ms, so brief peaks may have gone unobserved.

The next test should keep the fresh refusal and the cap while
restoring the continuously replenished queues. Measure completion
time, scratch discarded and mapping progress on dedicated cores.
For now, the evidence supports reconsidering the decision after a
permit returns when the host can safely discard scratch.

[Protocol and tests](../experiments/ahti-recheck/README.md) ·
[Computed report](evidence/ahti-recheck/report.json) ·
[Store 1](evidence/ahti-recheck/store1/trials.jsonl.gz) ·
[Store 2](evidence/ahti-recheck/store2/trials.jsonl.gz)
