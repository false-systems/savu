# Plain Ahti and Ahti with the Savu observer

**Server CPU time rose in both blocks.** Across the 15 client windows
per service it rose 41% in block 1 and 24% in block 2. At fixed size,
all six paired counts took longer with the observer. The direction of
the overall elapsed-time and peak-memory differences changed between
blocks. All four services finished with 77,824 distinct record IDs and
zero memory-limit hits, OOM events or OOM kills.

| Block in run order | Client seconds | Server CPU seconds | Kernel peak MB |
|---|---:|---:|---:|
| 1 · Plain | 24.46 | 41.47 | 443.2 |
| 1 · With Savu | 26.59 | 58.56 | 369.7 |
| 2 · With Savu | 28.91 | 66.90 | 396.0 |
| 2 · Plain | 30.71 | 53.93 | 361.2 |

Across both blocks, summed client time increased just 0.6% with Savu.
That combines an 8.7% increase and a 5.8% decrease. Summed server CPU
time increased 31.5%. Including the gaps, checks and warmups from the
start of external sampling after seeding, server CPU rose 37.6%.

![Peak Linux memory.current for the same 15 workloads on four new Ahti services](evidence/ahti-compare/memory.svg)

## Where the difference showed up

The first two columns are median client times in milliseconds. Each
row uses six windows per build. The last two columns count increases
with Savu, matching by block, workload and repetition.

| Workload | Plain ms | Savu ms | Longer with Savu | More CPU with Savu |
|---|---:|---:|---:|---:|
| Single count | 936 | 893 | 3/6 | 5/6 |
| Paired counts during growth | 1,133 | 1,305 | 4/6 | 4/6 |
| Paused reader and count | 2,745 | 2,570 | 2/6 | 5/6 |
| Append and count | 2,692 | 2,716 | 3/6 | 5/6 |
| Paired counts at 77,824 rows | 1,176 | 1,553 | 6/6 | 6/6 |

For the fixed pairs, plain Ahti took 1.11–1.20 seconds across both
blocks. With Savu the range was 1.26–1.32 seconds in block 1 and
1.79–2.07 in block 2. The repeated windows share two servers per build,
so the effect size is uncertain. This is a local dev build. The data
cannot separate counting allocations from sampling and writing the
trace, or isolate scheduling and background activity. A useful next
comparison would keep the counter and collection probes compiled in
and disable the sampler by omitting `SAVU_TRACE`.

## How we compared them

We used the [same Ahti revision and dev profile](evidence/ahti-local/environment.txt)
for both builds. Plain Ahti came from an untouched Git archive. We forced
a rebuild of the query engine and server after finding that Cargo could
reuse a probe from the shared cache. We checked the [binary hashes and
symbols](evidence/ahti-compare/build.json) before taking measurements.
The instrumented build wraps jemalloc with Savu's allocation counter,
tracks active collections, and periodically samples memory and writes
a trace. Both builds use Ahti's existing admission logic.

We ran one test server at a time on loopback. Each got a fresh store, four
Tokio workers, four query slots, a 256 MiB query pool, no spill, a 1 GiB
cgroup and zero swap. We reversed the order in block 2. Each service
received 65,536 synthetic occurrences via the same gRPC client. We warmed
up the distinct count before the mixed series and again before the final
series. We repeated the [previous workload](ahti-local-result.md) three
times per service.

1. Count distinct payloads.
2. Dispatch two such counts together.
3. Pause an HTTP reader after the headers for 250 ms, run a count, then
   finish reading and verify all 32,768 rows.
4. Dispatch a count alongside 4,096 appends. A count can see a prefix of
   the newly written records.

We then dispatched three additional pairs at 77,824 records. These pairs
followed immediately after the mixed series on each server. We used fresh
measurements for both builds because the original run had a different
idle interval. Dispatching two clients together does not prove that the
server ran both collections simultaneously.

## Measurement boundaries

The same external sampler read cgroup v2 counters and waited 8 ms between
reads. MB means 1,000,000 bytes. The chart uses each client window's
highest sampled `memory.current`, including file cache. Short spikes can
fall between readings. The kernel's cumulative `memory.peak` also covers
startup and seeding. Anonymous memory is a separate field in
`memory.stat` and can update in batches.

Client times cover each full operation, including the deliberate pause
and response drain. They exclude seeding, warmups, settlement delays and
row-count checks. CPU times use the server cgroup's `usage_usec` from the
last sample before each window through the first sample after it. They
include background work and a small margin around each operation. CPU
seconds can exceed elapsed seconds on a multithreaded server.

[Run or replay the comparison](../experiments/ahti-compare/README.md)
or inspect the [per-window report](evidence/ahti-compare/report.json).
