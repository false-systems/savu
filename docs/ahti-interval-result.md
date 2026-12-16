# Sampling cost and memory peaks in Ahti

**10 ms was the longest tested wait that captured all 90 window peaks
within 5%.** Compared with 5 ms, it used 33.7% less sampler-thread CPU
and 6.7% less total server CPU. For continuous monitoring where some
misses are acceptable, 25 ms cut sampler CPU by 71.4% and total server
CPU by 26.9%, with 11 misses. No runtime default changed.

All 540 windows across 36 release servers passed the workload checks.
Every store finished with 77,824 distinct record IDs and zero cgroup
memory-limit hits, OOM events or OOM kills.

![CPU used by the sampler thread and number of request windows by peak coverage](evidence/ahti-interval/comparison.svg)

## Where the CPU went

CPU seconds below are sums over six fresh services per setting. Server
CPU includes the sampler. The period is the median of the six service
medians for time between consecutive sample starts.

| Wait | Period | Sampler CPU (s) | Server CPU (s) | Server CPU vs off | Request CPU vs off |
|---|---:|---:|---:|---:|---:|
| Off | — | 0 | 22.766 | — | — |
| 5 ms | 6.37 ms | 13.048 | 35.304 | +55.1% | +22.5% |
| 10 ms | 11.56 ms | 8.647 | 32.927 | +44.6% | +23.4% |
| 25 ms | 26.65 ms | 3.736 | 25.792 | +13.3% | +2.9% |
| 50 ms | 51.70 ms | 2.112 | 25.332 | +11.3% | +5.9% |
| 100 ms | 101.82 ms | 1.121 | 24.801 | +8.9% | +5.9% |

At 25 ms the server used less CPU than at 5 ms in all six blocks.
Moving from 25 to 100 ms saved another 0.99 server CPU seconds across
the six services, with 12 additional misses. At 10 ms the sampler
itself used less CPU than at 5 ms, but total request-window CPU was
slightly higher. Whole-host activity ranged from 9.0% to 44.0% busy,
with the three busiest 10 ms trials above 30%. The direct sampler
measurements give stronger evidence about sampling cost than small
differences in whole-server time.

## What slower sampling missed

| Wait | Within 5% | Within 1% | Exact peak | Empty windows | Large rises captured | Largest gap with a sample |
|---|---:|---:|---:|---:|---:|---:|
| 5 ms | 90/90 | 79/90 | 42/90 | 0 | 52/55 | 6.55 MB |
| 10 ms | 90/90 | 71/90 | 39/90 | 0 | 50/55 | 11.01 MB |
| 25 ms | 79/90 | 56/90 | 17/90 | 0 | 40/59 | 38.54 MB |
| 50 ms | 75/90 | 52/90 | 7/90 | 0 | 32/58 | 40.63 MB |
| 100 ms | 67/90 | 39/90 | 5/90 | 6 | 25/59 | 52.93 MB |

All 49 misses occurred in count-only workloads. Each cell below shows
the misses out of 18 windows per workload and wait. The 5 and 10 ms
settings recorded zero misses in every workload.

| Wait | Single | Growing pairs | Fixed pairs | Paused reader | Append and count |
|---|---:|---:|---:|---:|---:|
| 25 ms | 3 | 5 | 3 | 0 | 0 |
| 50 ms | 5 | 6 | 4 | 0 | 0 |
| 100 ms | 8 | 8 | 7 | 0 | 0 |

There were fewer observations of concurrent result collection at
longer waits. Of 36 paired windows per setting, 21, 19, 14, 13 and 5
respectively had a sample with two active collections. There is no
independent overlap reference. A zero can mean either serialization or
an overlap between reads.

For short-query diagnostics I would use 10 ms, or 5 ms when the stricter
rise check matters. A useful next test would use a slower background
rate and switch to 10 ms on query admission. The cost and coverage of
that policy remain unmeasured.

## What counts as a missed peak?

Each window gets an independent Linux cgroup `memory.peak` reading.
Immediately before dispatch, the driver resets the peak on its own file
descriptor and records the starting value. It reads the peak on that
same descriptor as soon as the client operation finishes, before the
settlement delay and row check. A separate descriptor still reports
the service lifetime peak. A [calibration](evidence/ahti-interval/calibration.json)
using a short 32 MiB allocation confirmed that the reference survives
a free and that resetting one handle leaves the lifetime value intact.

We compare the highest Savu `memory.current` sample fully inside the
client window with that window's kernel peak. A **capture** reaches at
least 95% of the peak. A **miss** falls short or has no complete sample.
A read straddling a boundary is excluded because its precise measurement
time is uncertain. This is total charged memory, including file cache.
A window may have multiple spikes. We score its maximum once.

A high starting baseline can make a small sample look accurate. For
windows where the peak rose at least 8 MiB above the starting value, we
also ask whether a sample captured at least 80% of that rise. These
thresholds are descriptive choices for this experiment. The windows
qualifying for the rise check vary between services.

## How we ran it

The [release build](evidence/ahti-interval/build.json) uses the same
Ahti revision, lock and append client as the
[previous study](ahti-release-result.md). The new binary gives the
sampler a configurable wait. The allocation counter and active collection
probes stay enabled for all runs. The control omits the sampler thread.
Active runs use the same binary and perform a snapshot and trace write
after each requested wait. Actual periods include work and scheduling.

Six blocks each ran six fresh services in a balanced order. Each setting
occupied every position once and followed every other setting once
within blocks. A fresh server got a 1 GiB limit, no swap, four Tokio
workers, a 256 MiB query pool, four query slots and no spill. After
65,536 synthetic records the client repeated a single count, paired
counts, a count with a paused reader and a count with 4,096 appends
three times. It finished with three more pairs at 77,824 records.
Repetitions share the process and store within a service.

The driver reads server CPU from the cgroup and sampler CPU directly
from the sampler thread's scheduler runtime. Both span the series
after seeding, including warmups, settlement delays and checks. The
sampler sleeps while disabled between the growing and fixed-size series.
For window CPU we bracket each operation with direct cgroup readings.
The prior release study used polling to approximate those endpoints.
Compare settings within this series. Other work on the shared Linux host
can affect CPU time and sample timing.

[Reproduce the study](../experiments/ahti-interval/README.md) ·
[Per-window measurements and comparisons](evidence/ahti-interval/report.json)
