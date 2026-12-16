# How soon can Ahti take another heavy query?

**The second query reached a higher memory peak in all 18 pairs with
a delay of zero, one or two seconds.** In every one of those pairs it
also needed less additional anonymous memory and incurred fewer minor
page faults. Starting from a higher baseline outweighed the smaller
increase. The median difference between peaks was +55.9 MiB across
those 18 pairs.

This follows the [memory recovery test](ahti-creep-result.md). The same
plain Ahti release served one million rows from a separate local store.
Each pair issued two serial `COUNT(DISTINCT payload)` requests. Ahti
classified all 72 responses as query memory-limit errors (HTTP 507)
with the 256 MiB pool and spill disabled. These measurements describe
repeated refusals. Successful queries may behave differently.

![Anonymous memory at the start and peak of the second query, with all 36 paired peak differences](evidence/ahti-delay/pairs.svg)

## Six pairs at each delay

All memory columns use the server cgroup's anonymous memory in MiB.
Growth is the increase from that request's own start to its highest
sample. Peak change is the second peak minus the first in the same
pair. Each column gives the median of six observations. Differences
are calculated within pairs before taking medians.

| Requested wait | At second start | Second growth | Second peak | Peak change | Higher second peak |
|---:|---:|---:|---:|---:|---:|
| 0 s | 375.3 | 68.9 | 445.0 | +66.9 | 6/6 |
| 1 s | 379.2 | 65.4 | 439.3 | +48.1 | 6/6 |
| 2 s | 351.4 | 85.9 | 444.0 | +55.9 | 6/6 |
| 5 s | 315.1 | 94.7 | 405.5 | +26.8 | 5/6 |
| 10 s | 131.0 | 257.1 | 386.9 | −10.3 | 1/6 |
| 15 s | 77.4 | 317.7 | 389.6 | −1.8 | 2/6 |

With no added wait, median growth was 326.6 MiB for the first query
and 68.9 MiB for the second. Median process minor faults fell from
84,418 to 19,858. This is consistent with reuse of resident pages.
The counters cannot identify which pages the allocator reused.
No major faults occurred during the measured requests.

The higher short-delay peaks also appeared in process anonymous RSS
and total cgroup charge for all 18 pairs. Anonymous peak differences
ranged from +17.3 to +88.9 MiB. At five seconds four of six pairs
showed a higher total charge, compared with five of six for anonymous
memory. File cache also contributes to the total.

## What to use for admission

Across all 36 pairs, jemalloc reported 39.9–41.8 MiB allocated just
before the second request. At the same point Linux charged 60.8–398.0
MiB of anonymous memory. Even at ten seconds that charge ranged from
68.6 to 256.9 MiB. Fifteen seconds after the second request, the median
charge was 62.7 MiB, a median within-pair increase of 5.4 MiB over the
starting baseline.

Savu should check current physical headroom again before admitting
work. The observations support allowing for additional growth even
when a previous request left reusable pages behind. They do not give
a safe fixed cooldown or a guaranteed bound on that growth.

## Limits and checks

* Each delay occupied each position once over six blocks on a single
  server. We allowed 18 seconds after the second response before the
  next pair. Zero delay included the metrics scrape and Linux reading,
  giving an actual gap of 7.9–18.1 ms.
* The 7,746 in-request Linux samples plus start and end readings give
  sampled peaks. The longest interval between sample starts was 48.3 ms.
  A short peak could have been missed. The shared host's load varied.
* The row count, hot and cold storage gauges, WAL size and checkpoint
  count stayed fixed. The 6 GiB cgroup reported no limit hits, OOM
  events or OOM kills. A final count returned exactly 1,000,000.

[Method and replay](../experiments/ahti-delay/README.md) ·
[Per-pair results](evidence/ahti-delay/report.json) ·
[Compressed trace](evidence/ahti-delay/pairs.jsonl.gz)
