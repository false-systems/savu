# Where Ahti spends CPU with Savu in release builds

**The clearest CPU cost came from enabling the sampler.** On the same
executable, turning on sampling and trace output raised server CPU by
26.7% during request windows and 63.4% over the full series. Summed
client time changed by +0.1%. The allocation counter alone used 1.4%
more window CPU than plain Ahti in aggregate, with differences in
both directions across blocks.

Each row totals 60 windows on four fresh servers. The full-series CPU
column includes the request windows. The final column is the median
client time for 12 paired counts at 77,824 records.

| Configuration | Window CPU (s) | Full-series CPU (s) | Client time (s) | Fixed pair (ms) |
|---|---:|---:|---:|---:|
| Plain | 10.815 | 14.441 | 12.970 | 106.2 |
| Allocator | 10.965 | 14.842 | 13.049 | 107.4 |
| Probes | 10.742 | 14.398 | 12.736 | 97.4 |
| Full observer | 13.612 | 23.528 | 12.749 | 105.1 |

All 240 windows passed the result checks. Each of the 16 servers
finished with 77,824 distinct record IDs and zero cgroup memory-limit
hits, OOM events or OOM kills.

![Server CPU and client time changes by configuration and block](evidence/ahti-release/comparison.svg)

## What repeated

* **Sampling.** Switching it on raised window CPU by 23.0–36.8% in
  the four blocks and in 55 of 60 matched windows. Counting only
  readings fully inside each window still gave a 25.1% increase.
  The median paired CPU increase was largest for the paused reader
  (+65.4%). Client time for that workload changed by +0.1% on the
  same paired measure.
* **Between requests.** Sampling added 9.130 CPU seconds over the
  full series. Only 2.870 of those seconds fell in the request windows.
  The remaining 6.260 seconds (69%) include warmups, row checks,
  settlement delays and gaps. The sampler stays active during much
  of that time. This difference covers the whole server and cannot
  be attributed to an individual thread.
* **Counters.** Relative to plain Ahti, window CPU ranged from −4.1%
  to +11.5% for the allocator alone. Adding collection probes to the
  allocator build changed the aggregate by −2.0%. The variation is
  too large to infer a speedup or a precise small overhead. There is
  a clearer difference in executable size. The allocator wrapper
  increased the ELF code section from 90.48 to 113.24 MB (+25.2%).
  This measures compiled code size, separate from runtime memory.

In the [earlier dev build](ahti-counter-result.md), the two counters
with sampling off used 18.3% more window CPU than plain Ahti. In this
release series that difference was −0.7%. The earlier fixed-pair
slowdown also did not repeat consistently. These are separate studies
on a shared host. Host CPU activity over each launch ranged from 4.9%
to 18.9%, including the experiment. The tests do not establish overhead
under sustained production traffic.

The next experiment should vary the sampler interval while holding the
release binary fixed. Compare CPU saved with the number of short peaks
and overlapping collections that slower sampling misses. The current
[sampler](../experiments/ahti-local/sampler.rs) waits 5 ms between reads
and includes snapshot collection and trace writes together.

## What ran

We used the [same Ahti revision, dependency locks and append client](evidence/ahti-release/build.json)
as the [dev comparison](ahti-counter-result.md). The server used Ahti's
release profile with thin LTO and one codegen unit. We delayed stripping
to verify the allocation, collection and sampler symbols, then stripped
and hashed each executable before running it.

| Configuration | Allocator | Active collection counter | Sampler and trace |
|---|---|---|---|
| Plain | jemalloc | Off | Off |
| Allocator | Counting wrapper on jemalloc | Off | Off |
| Probes | Counting wrapper on jemalloc | On | Off |
| Full observer | Counting wrapper on jemalloc | On | On |

The allocator-only build used the original query engine and server
startup source. The probes build adds the active collection counter and
the sampler startup hook, which returns immediately without `SAVU_TRACE`.
The last two configurations use the same binary. The launcher verified
the executable hash, environment flag, sampler thread count and trace
creation. Every sampled request window had internal readings.

Each configuration ran once per block on a fresh server, once in each
position across four blocks. Each configuration followed every other
one once within blocks. We ran one test server at a time on a shared
Linux host. One initial plain launch was interrupted during seeding.
It produced no measured windows. We cleaned up its private fixture and
started a fresh four-block series.

Each server had a 1 GiB cgroup, no swap, four Tokio workers, four query
slots, a 256 MiB query pool and no spill. After seeding 65,536 occurrences
we repeated the [original workloads](ahti-local-result.md) three times.
Each pass ran a distinct count, paired counts, a count with a paused
reader, and a count with 4,096 appends. Three final pairs ran at
77,824 records. Repetitions within each service share the process and
store. Dispatching paired clients does not guarantee simultaneous
collection inside the engine.

## How to read the times

The external driver waits 8 ms between cgroup readings. Window CPU is
the change in server `usage_usec` between the last sample before a client
operation and the first one after. The inner estimate uses only readings
fully inside each operation. Short release queries make the choice of
endpoints more important. Full-series CPU covers the period after seeding
through the final settlement check, including warmups, checks and pauses
between windows. Client time covers the operations themselves, including
the paused reader's deliberate 250 ms wait and response drain.

[Build or replay the study](../experiments/ahti-release/README.md) ·
[Per-window data and comparisons](evidence/ahti-release/report.json)
