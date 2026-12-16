# Adaptive sampling in Ahti under changing load

**Adaptive sampling matched the fixed 10 ms policy's peak coverage
while using 37.9% less sampler-thread CPU.** Each captured 142 of
144 peaks within 5%. Adaptive used less sampler CPU in all six
blocks, with savings ranging from 14.4% to 57.8%. Fixed 5 ms was
the only setting to capture all 144 peaks at this tolerance.

The 36 mixed-workload services completed all 864 windows. Each store
ended with the expected number of distinct IDs. There were no cgroup
memory-limit hits, OOM events or OOM kills.

![Missed peaks for each workload with fixed and adaptive sampling](evidence/ahti-adaptive/comparison.svg)

### Six services per policy

CPU seconds are sums across six fresh services per row. Server CPU
includes the sampler. Large rises qualify separately on each server.

| Policy | Sampler CPU (s) | Server CPU (s) | Within 5% | Within 1% | Large rises captured |
|---|---:|---:|---:|---:|---:|
| Off | 0 | 36.80 | — | — | — |
| 5 ms | 25.95 | 64.38 | 144/144 | 139/144 | 70/72 |
| 10 ms | 14.70 | 50.79 | 142/144 | 130/144 | 63/69 |
| Adaptive | 9.12 | 47.38 | 142/144 | 128/144 | 65/70 |
| 25 ms | 6.46 | 41.51 | 133/144 | 107/144 | 47/71 |
| 50 ms | 3.84 | 42.68 | 128/144 | 106/144 | 46/76 |

Relative to fixed 10 ms, adaptive reduced total server CPU by 6.7%
across the series, but only three of six blocks showed a reduction.
Outside the request windows, server CPU fell from 6.31 to 1.82 seconds.
Inside them, it rose from 44.48 to 45.55 seconds. Whole-host activity
varied from 19.2% to 98.2% busy across launches. The most consistent
finding is the reduction in CPU used by the sampler thread itself.

### Which peaks were missed?

| Policy | Dense arrivals | Mixed arrivals | Sparse arrivals |
|---|---:|---:|---:|
| 5 ms | 0/48 | 0/48 | 0/48 |
| 10 ms | 1/48 | 0/48 | 1/48 |
| Adaptive | 0/48 | 2/48 | 0/48 |
| 25 ms | 4/48 | 5/48 | 2/48 |
| 50 ms | 5/48 | 5/48 | 6/48 |

Both adaptive misses were distinct counts in blocks 2 and 3. The first
complete sample began about 1.3 ms after dispatch in both cases. Five
readings in a 60 ms window and nine in a 107 ms window still fell short
by 11.27 and 22.28 MB respectively. The fixed 10 ms policy missed two
different distinct counts in block 6. Equal totals do not establish
equivalent behavior on individual requests.

The adaptive trace contained 127 interrupted waits where a new admission
was visible and a scheduled 50 ms wait ended early. This is a timing
observation. Multiple admissions can coincide and a thread can wake
spuriously. None of the adaptive write-only windows missed the 95%
threshold here, although isolated appends cannot wake the sampler.

## Did pressure trigger faster sampling?

Three paused readers reached at most 57.4 MiB of sampled pool usage
on the adaptive servers in the main series. The 64 MiB pool trigger
never fired there. We kept the original results and added a separate
test on nine fresh servers, three each for adaptive, fixed 5 ms and
fixed 10 ms. Every server started with 65,536 records. It held two or
four responses of 55,296 payloads each for 50, 250 and 750 ms after
receiving all headers, then drained them and left a 500 ms gap.

| Adaptive behavior | Two readers | Four readers |
|---|---:|---:|
| Range of sampled window peaks in the pool | 37.8–40.8 MiB | 70.9–73.9 MiB |
| Reached the pool threshold during the hold | 0/9 | 9/9 |
| Observed a 5 ms wait during the hold | 0/9 | 9/9 |
| Selected 50 ms again with slots released | 9/9 | 9/9 |

Each policy captured 18 of 18 follow-up peaks within 1%.
Over the six windows per server the sampler threads used
4.49 CPU seconds across the three adaptive servers, 6.13 seconds at
fixed 10 ms and 9.76 seconds at fixed 5 ms. The trigger worked, but
there was no demonstrated peak coverage gain from the 5 ms setting
in these sustained holds. The largest kernel peak across both series
was 438.5 MiB. The separate 768 MiB cgroup trigger was unit-tested
and never reached in live measurements. No service hit its cgroup
memory limit or reported an OOM event.

For general observation, adaptive is worth testing on another host.
For short spikes where missing a peak matters most, fixed 5 ms gave
the best coverage here. The next comparison should isolate a brief
5 ms burst immediately after admission. Neither adaptive miss coincided
with a sampled pressure threshold crossing.

## What changes the sampling rate?

The [experimental policy](../experiments/ahti-adaptive/policy.rs) waits
50 ms when idle. After successful query admission, Ahti wakes the
adaptive sampler immediately. A sample with an occupied slot, active
collection, in-flight append or new admission selects a 10 ms wait.
The next wait drops to 5 ms if DataFusion has reserved at least 64 MiB
of its 128 MiB pool or Linux charges at least 768 MiB to the 1 GiB
cgroup. Pressure takes priority. A wait starts after a sample, so it
excludes the time spent collecting and writing that sample. Admissions
can interrupt the adaptive wait. Several admissions may share a wakeup.

Those watermarks are experimental choices. The query pool is half the
size used in the [earlier timing study](ahti-interval-result.md). The
policy changes observation frequency only. It never refuses or delays
a request to enforce a memory budget. The hook and sampler live in a
disposable release build. The original Ahti checkout and runtime defaults
are unchanged.

## Workload design

The main series used six blocks of six fresh stores. Within each block,
the off control, four fixed waits and the adaptive policy ran the same
schedule. Each policy ran in every position and followed each other
policy once within blocks. Starting sizes were 57,344, 73,728 and
98,304 occurrences, each used in two blocks. Every service appended
21,504 records in all. Each of three passes ran these eight windows.

| Workload | What the client did |
|---|---|
| Row count | Count every occurrence |
| Distinct count | Count distinct payloads |
| Staggered pair | Dispatch two distinct counts with a 0, 20 or 85 ms offset |
| Three counts | Release three distinct counts together at a barrier |
| Paused reader and count | Hold 4,096, 16,384 or 32,768 payloads unread after headers, then run a distinct count |
| Append and count | Overlap a gRPC append of 512, 2,048 or 8,192 records with a distinct count |
| Append alone | Send the same size append without a query wakeup |
| Three paused readers | Hold three responses of 55,296 payloads each, then issue a row count in the fourth slot |

Each pass used a different arrival pattern. Dense gaps were 0, 7 and
15 ms. Mixed gaps were 50, 125 and 250 ms. Sparse gaps were 400, 700
and 1,100 ms. These are requested sleeps after the prior window,
independent of how long the client operation took. Reader pauses were
25, 175 and 600 ms. The order of timing patterns and sizes rotated so
each timing pattern met all three sizes. The workload sequence within
each pass stayed fixed. A barrier establishes simultaneous dispatch
without guaranteeing that the server executes the requests in parallel.

## Measurement boundaries

The same stripped release executable served every policy. Allocation
and collection counters stayed enabled. The off control omitted the
sampler thread. Each server used a fresh store, four query slots, four
Tokio workers, no spill and zero swap. We used the same append client
and pinned Ahti revision as the interval study. Thread CPU comes from
Linux task scheduler runtime. Total server CPU includes that thread
and spans the workload and inter-request gaps after warmup. Each host
activity reading includes fixture startup and seeding.

A separate Linux cgroup memory.peak handle resets immediately before
each operation. The driver reads it at completion, including any
response drain. The reference is the whole cgroup's peak charge, with
file cache. A capture requires at least one complete in-window sample
of memory.current reaching 95% of that peak. With no complete sample
the window counts as a miss. For rises of at least 8 MiB from the
starting charge we also measure how often a sample sees at least 80%
of the rise. The qualifying windows can differ between servers.
Repeated windows on the same server share its store and allocator.

[Reproduce both series](../experiments/ahti-adaptive/README.md) ·
[Mixed workloads](evidence/ahti-adaptive/report.json) ·
[Retained-reader follow-up](evidence/ahti-adaptive/pressure.json)
