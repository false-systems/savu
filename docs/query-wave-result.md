# The extra buffers were predictable. The Linux charge varied.

In 54 matched pairs, the forecast of extra live Rust memory when
peers kept their work was within **4,452 bytes** every time. For the
change in Linux charge, mean absolute error was **15.67 MB**. Simply
predicting zero change scored **15.56 MB**. The forecast failed its
primary test.

A separate experiment used a Linux reading immediately before the
large worker's final batch. **All 72 fresh services came within 1 MiB**
of the forecast for the next reading. Seven estimates came in low.
This finding supports testing a runtime check before a known growth
event. It leaves whole-query physical admission unresolved.

![The expected extra live bytes grow with query size, but Linux charge jumps at 448 and barely moves at 896 for both worker counts.](evidence/query-wave/hold.svg)

## What we changed

The [previous experiment](query-work-hold-result.md) showed that
keeping a small worker's output alive can change when peaks separate.
Here we fixed the overlap at the **last batch** of the large query.
Every fresh Linux service ran a warm wave of small queries and
released all reservations. On the same threads a large query then
ran with one or three small peers. When the large worker was ready
for its last input batch, it waited until all peers had encoded their
replies. In release mode they had also dropped their work. In hold
mode they kept it until the large worker finished the batch. All
replies stayed live through the comparison.

We used sorted Int64 COUNT, eight rows per key and 4,096 or 8,192
rows per batch. At 224, 448 and 896 batches the large table doubles
on the final batch. We also ran one batch below and above each size.
The [plan](evidence/query-wave/plan.md) fixed all forecasts and the
three-pass schedule before the measurements. Two separate 300-batch
pilots checked synchronization. The 108 measured services completed
648 queries. MB here means 1,000,000 bytes.

## Extra memory while peers kept their work

Each peer kept a key and a count buffer. We predicted 16 bytes times
the next power of two covering the number of groups, per peer. The
table compares the predicted increment with the median paired change
in current cgroup charge over three passes. Each difference is hold
minus release at the end of the last large batch.

| Batches | 2 workers predicted (MB) | 2 workers measured (MB) | 4 workers predicted (MB) | 4 workers measured (MB) |
|---:|---:|---:|---:|---:|
| 223 | 2.10 | −0.54 | 6.29 | 5.88 |
| 224 | 2.10 | 10.00 | 6.29 | 19.81 |
| 225 | 2.10 | 0.07 | 6.29 | 18.35 |
| 447 | 4.19 | 10.67 | 12.58 | 31.94 |
| 448 | 4.19 | 19.56 | 12.58 | 58.47 |
| 449 | 4.19 | 19.63 | 12.58 | 58.34 |
| 895 | 8.39 | 0.16 | 25.17 | 23.68 |
| 896 | 8.39 | 0.02 | 25.17 | 0.24 |
| 897 | 8.39 | −0.05 | 25.17 | 0.05 |

At 448, three peers added roughly three times the Linux charge of
one peer. At 896 the paired changes were close to zero in both
configurations, even though the retained buffers doubled. The charge
covers the entire service, including previously allocated pages.
These observations cannot identify which pages glibc retained or
returned to Linux.

The buffer forecast beat zero in 33 of 54 comparisons. With two
workers its mean absolute error was 8.54 MB versus 7.29 MB for zero.
With four workers it was 22.79 MB versus 23.84 MB. The largest
underestimate of the added charge was 46.13 MB. For **live Rust
bytes**, all 54 forecasts were slightly low, by 1,324–4,452 bytes.

## Whole-service peaks

The forecast used input and output sizes, coexisting tables at
replacement, an allowance for retained pages and an estimate of
how far the large worker would progress while peers were running.
It took the maximum over the warm wave, concurrent work, the finish
and delivery. The simpler comparison summed individual high points
with the same fixed overhead.

| Estimate | Mean absolute error (MB) | Peaks above estimate | Largest shortfall (MB) |
|---|---:|---:|---:|
| Maximum over phases | 11.37 | 97 / 108 | 28.47 |
| Sum of individual highs | 8.45 | 57 / 108 | 24.77 |
| Sum plus unreused warm inputs | 52.04 | 0 / 108 | — |
| Logical grant budget | 23.99 | 0 / 108 | — |

The simpler sum was more accurate. Neither of the first two estimates
is safe to enforce as a hard bound. The closest peak to its logical
budget left 2.12 MB free. The earlier [sustained runs](query-sustained-result.md)
cover longer histories than this two-wave workload.

## A separate test at the last batch

In the first study we noticed that the change **within** the final
batch tracked the size of the newly allocated table even when the
absolute charge was far off. We froze a [second plan](evidence/query-wave/checkpoint/plan.md)
and ran 72 new services, including new controls at 222, 446 and 894
batches. The same worker completed another 432 queries. The first
study's results remain unchanged.

We computed the expected increment before execution. If the table
doubles, allow 17 bytes per bucket of the entire new table. Otherwise
allow zero for these batches. For the runtime estimate we added this
amount to current charge just before the last batch, after peer
coordination. We also predicted the peak as the larger of that sum
and the peak already observed. The checker performs this calculation
on the recorded readings. The worker did not enforce it.

| Final batch | Predicted increment (bytes) | Largest absolute current error (bytes) |
|---:|---:|---:|
| 222 | 0 | 0 |
| 224 | 8,912,896 | 90,112 |
| 446 | 0 | 262,144 |
| 448 | 17,825,792 | 352,256 |
| 894 | 0 | 0 |
| 896 | 35,651,584 | 86,016 |

Mean absolute error was 29,525 bytes for current charge and 21,049
bytes for peak. The forecast underestimated current charge in 7 of 72
runs and peak in 5 of 72. The largest shortfall for either was 262,144
bytes. The 1 MiB tolerance was chosen after the first study and before
the fresh runs. It is an evaluation tolerance, with no safety guarantee.

All measured services used native x86-64 Linux, default glibc 2.44,
zero swap and 64 MiB above the rounded logical grant. Every wave
returned its host balance to zero. No measured service exceeded its
logical budget. All peers were coordinated during the last batch.
A practical next test would allow another worker to allocate during
that interval and measure how quickly the reading goes stale.

## Reproduce

See the [environment](evidence/query-wave/environment.txt),
[primary predictions](evidence/query-wave/predictions.json),
[raw observations](evidence/query-wave/observations.jsonl),
[checked results](evidence/query-wave/report.json),
[paired comparisons](evidence/query-wave/comparisons.json),
[second predictions](evidence/query-wave/checkpoint/predictions.json),
[second observations](evidence/query-wave/checkpoint/observations.jsonl),
[second results](evidence/query-wave/checkpoint/report.json)
and [replay commands](../experiments/query-predictor-round2/README.md#forecasting-overlap-across-workers).
