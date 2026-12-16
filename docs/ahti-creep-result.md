# Does Ahti keep memory after rejected queries?

**We saw a large temporary rise and no steady climb across six bursts.**
With one million rows held fixed, the server started at 44.3 MiB of
anonymous memory. It ended at 44.7 MiB after the last control burst
and a minute without SQL. There was still substantial pressure in the
first few seconds after a refusal.

The [100M scale run](ahti-scale-result.md) showed higher anonymous
memory immediately after rejected distinct counts at every milestone.
Its snapshots did not show how long that increase lasted. We reused
the same plain Ahti release and query limits on a fresh, separate
instance and added idle measurements.

## What stayed resident

Each row shows the median of six bursts, in MiB. Each burst issued
three requests in succession. All 18 ordinary counts returned exactly
1,000,000. All 18 distinct-payload counts returned HTTP 507, and
Ahti recorded 18 query memory-limit errors.

| Query and measurement | Before | Just after | 2 s | 5 s | 15 s |
|---|---:|---:|---:|---:|---:|
| Ordinary count, Linux anonymous | 48.0 | 66.3 | 61.9 | 60.7 | 46.2 |
| Distinct, Linux anonymous | 48.9 | 308.6 | 282.6 | 195.4 | 53.2 |
| Distinct, jemalloc allocated | 27.7 | 35.0 | 28.3 | 28.3 | 28.3 |
| Distinct, jemalloc resident | 50.1 | 392.7 | 350.9 | 237.1 | 54.1 |

By two seconds, jemalloc reported allocated bytes close to the
pre-burst level. Its resident pages and the cgroup's anonymous memory
remained elevated. These counters have different scopes and overlap.
Adding them would double count memory.

In time order, anonymous memory 15 seconds after the distinct bursts
was **50.5, 60.5, 54.4, 51.9, 56.3 and 50.1 MiB**. The median change
from each burst's own starting level was +6.5 MiB. Total cgroup memory
also reflects file cache, which fell from 831.4 to 328.3 MiB over the
run. A single total or a cumulative peak would obscure the recovery.

## What this tells Savu

A query can leave hundreds of MiB resident after it fails. Returning
its logical budget does not establish that Linux has reclaimed those
pages. The next admission decision needs to account for current
physical pressure. The 15-second observation provides no universal
safe waiting time.

This was one short, serial workload on a shared host. The server had
a 6 GiB cgroup limit, zero swap and a 256 MiB query pool without spill.
No writes or checkpoints occurred during the measurement series.
The final minute followed an ordinary count. This test cannot rule
out smaller leaks, accumulation under sustained concurrency or growth
in larger stores. The 134-second write stall is a separate investigation.

[Method and replay](../experiments/ahti-creep/README.md) ·
[Computed summary](evidence/ahti-creep/report.json) ·
[Raw samples](evidence/ahti-creep/cycles.jsonl)
