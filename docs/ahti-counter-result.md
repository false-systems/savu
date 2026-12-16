# What does Savu cost with the sampler off?

**Turning off the sampler left a measurable CPU cost in all three
blocks.** With the allocation counter and collection probes active,
server CPU time rose 18.3% overall compared with plain Ahti. With the
sampler also active, it rose 32.9%, close to the 31.5% increase from
the [first comparison](ahti-compare-result.md).

Each row totals 45 workload windows on three fresh servers. The final
column is the median client time for nine pairs at 77,824 records.

| Configuration | Server CPU seconds | CPU vs plain | Client seconds | Fixed pair ms |
|---|---:|---:|---:|---:|
| Plain | 110.05 | — | 67.30 | 1,047 |
| Counters | 130.17 | +18.3% | 80.26 | 1,190 |
| Counters + sampler | 146.26 | +32.9% | 69.69 | 1,182 |

All 135 windows passed the workload checks. Every service finished
with 77,824 distinct record IDs and zero cgroup memory-limit hits, OOM
events or OOM kills.

![CPU time, client time and peak memory for all nine Ahti servers in launch order](evidence/ahti-counter/comparison.svg)

## How much did sampling add?

| Server CPU change | Block 1 | Block 2 | Block 3 | All blocks |
|---|---:|---:|---:|---:|
| Counters vs plain | +36.1% | +11.4% | +7.2% | +18.3% |
| Sampler on vs off, same binary | −3.1% | +18.3% | +26.1% | +12.4% |
| Counters + sampler vs plain | +31.8% | +31.8% | +35.1% | +32.9% |

The full observer's CPU difference repeated closely. The split between
counting and sampling varied. The first counters run took 32.5 seconds
of client time, compared with 24.1 and 23.7 seconds in later blocks.
We kept all runs. As a sensitivity check, using only blocks 2 and 3
changes the counters increase from 18.3% to 9.3%, while the full
observer increase moves from 32.9% to 33.4%. This makes a precise
allocation of the overhead to individual components unreliable.

Relative to plain Ahti, counters alone used more CPU in 40 of 45
matched windows. Adding sampling to the same executable increased CPU
in 40 of 45 comparisons. Client time fell with sampling in the aggregate,
especially in the first block. The timing variation and small number of
independent servers leave the cause open. For fixed pairs both instrumented
configurations took longer than plain Ahti in all nine matches.

Counting only the CPU readings fully inside each window gives increases
of 18.3% for counters and 32.4% with sampling, relative to plain Ahti.
Including the full series of warmups, checks and gaps gives 16.3% and
36.3% respectively.

These are unoptimized builds. The next comparison should use release
builds and a separate allocator-only configuration to isolate the
collection probes. The sampler comparison includes snapshot collection,
the thread and trace writes together.

## What changed

The [earlier comparison](ahti-compare-result.md) saw higher server CPU
time with Savu in both blocks. To separate sampling from the other
instrumentation, we ran three configurations from the same
[Ahti revision and dev build](evidence/ahti-counter/build.json).

| Configuration | Executable | Allocation counter and collection probes | Sampler and trace |
|---|---|---|---|
| Plain | Original Ahti | Off | Off |
| Counters | Instrumented Ahti | On | Off |
| Counters + sampler | Instrumented Ahti | On | On |

The last two rows use the same executable hash. Without `SAVU_TRACE`,
the [sampler](../experiments/ahti-local/sampler.rs) returns before it
creates a file or starts a thread. The [counting allocator](../crates/savu/src/allocator.rs)
still records allocations and frees. The query engine still updates its
active collection count. Neither change alters the admission policy.

The driver checked each live executable, the presence of the trace
variable, the sampler thread count and trace creation. Every sampled
window had internal observations. The other configurations had no
sampler thread or trace. We used the same external Linux measurements
for all three.

## What we measured

We ran three blocks of three fresh servers on one Linux host, one at a
time. Each configuration ran first, second and third once. The three
passes within a service share its process, allocator and store. There
are three fresh services per configuration. Run order rotates, but the
host's other work and scheduling can still vary.

Each service received 65,536 synthetic occurrences. Each pass ran a
distinct count, two counts dispatched together, a count with a paused
reader, and a count with 4,096 appends. Three more paired counts followed
at 77,824 rows. All servers used the same authenticated client, four
Tokio workers, four query slots, a 256 MiB query pool, no spill, a 1 GiB
cgroup limit and zero swap.

Client time includes response delivery and the deliberate reader pause.
CPU time uses the server cgroup's usage from the sample before each window
to the first sample after it. The external reader waits 8 ms between
samples. The sum over windows excludes most gaps, warmups and checks.
The full series includes these from just after seeding. Peak memory is
the cumulative Linux cgroup peak through the end of sampling, including
startup, seeding and file cache. MB means 1,000,000 bytes.

[Reproduce the study](../experiments/ahti-compare/README.md#separate-counting-from-sampling)
or [inspect the per-window results](evidence/ahti-counter/report.json).
