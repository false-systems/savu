# Savu inside a local Ahti server

We observed the real gRPC append path, HTTP SQL, response encoding
and delivery on one authenticated Ahti instance. The server started
empty, accepted 65,536 synthetic occurrences, and accepted 4,096 more
in each of three passes. The final count and distinct record ID count
were both **77,824**. The query pool returned to zero after all 15
measurement windows. No OOM or OOM kill was recorded.

![The DataFusion reservation falls to zero between pairs, while jemalloc and the Linux cgroup retain substantial memory.](evidence/ahti-local/memory.svg)

## Did work overlap?

Each pass started with one distinct-payload count. We then dispatched
two counts together, paused an HTTP reader while running another count,
and overlapped gRPC appends with a count. The table shows the number of
samples meeting the specified condition in each window.

| Window | Required observation | Pass 1 | Pass 2 | Pass 3 |
|---|---|---:|---:|---:|
| Single count | Active result collection | 22 | 24 | 32 |
| Paired counts | Two active result collections | 0 | 38 | 43 |
| Paused reader | Two occupied slots and active collection during the pause | 22 | 26 | 29 |
| Append and count | Active append and result collection | 18 | 12 | 11 |
| Additional paired counts at fixed size | Two active result collections | 128 | 109 | 117 |

The first paired count occupied two slots in 30 samples. No sample
showed two simultaneous collections. The initial checker stopped at
that case. We preserved the attempt, changed the checker to report
unconfirmed overlap explicitly, and ran three additional pairs on
the same server without further appends. All three showed concurrent
collection. The chart covers this separate series. These counters
show overlapping lifetimes and do not measure simultaneous CPU use.

For the paused reader we requested 32,768 payloads, waited for the
headers, and paused for 250 ms before starting the count. During
the first 240 ms, samples showed one occupied slot and at least
**16.86 MB** still reserved. We resumed reading after the count and
verified all 32,768 returned rows each time. This is one concrete way
a previous query can compete with a new one after encoding.

## One sample from the fixed-size run

The highest sampled Linux charge came during the second additional
pair, with two active collections. MB means 1,000,000 bytes.

| View | MB |
|---|---:|
| DataFusion pool reservation | 50.44 |
| Savu counted live Rust allocations | 96.06 |
| jemalloc allocated | 99.90 |
| jemalloc resident | 417.28 |
| Linux memory.current | 498.35 |
| Savu charge after subtracting reclaimable file cache | 335.27 |
| Savu debt | 239.21 |

Savu takes these readings sequentially. The views overlap. Debt is
the adjusted charge less the larger of the counted allocations and
the pool reservation, floored at zero. It covers the whole host.
The counter settlement bound at this sample was 589,824 bytes.
Linux recorded a cumulative peak of **498,610,176 bytes** against
a 1 GiB cgroup limit. The final event counters include one socket
throttle. There were no cgroup memory-limit hits.

## Scope

This is an observation run using a debug build of Ahti with DataFusion
55.3.0, Arrow 59.3.3 and jemalloc. Savu sampled the shared pool,
allocator and cgroup on a dedicated thread. Median sample spacing
was about 8.6 ms including measurement time. We used one persistent
service and a fixed workload order. The fixed-size series followed
an idle interval. The results are descriptive and include the store,
WAL, cache, runtime and sampler. We did not isolate their individual
costs or measure production throughput.

Ahti kept its existing admission and delivery behavior. We did not
enforce the [earlier table forecast](query-wave-result.md), which
assumed sorted Int64 COUNT, controlled batches, glibc and a different
DataFusion version. A distinct count over variable-length Ahti
payloads needs its own plan and allocation analysis.

See the [launcher and replay instructions](../experiments/ahti-local/README.md),
[environment](evidence/ahti-local/environment.txt),
[first report](evidence/ahti-local/report.json),
[fixed-size report](evidence/ahti-local/fixed.json),
[first samples](evidence/ahti-local/first/samples.csv) and
[fixed-size samples](evidence/ahti-local/fixed/samples.csv).
