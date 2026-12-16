# When can Ahti start the next query?

**Accounting for memory that Ahti might reuse removed the long idle
waits in the guarded queue.** Combining that credit with a query-pool
budget returned all 192 correct answers. For heavy queries the combined
policy delivered 5.61 correct answers per second, up from 2.41 with
the original guard. It won that comparison in all six matched blocks.

One slot remains a good default for this heavy query. It also returned
every answer and ran faster than the combined policy in five of six
blocks. The combined policy allowed more overlap when small requests
joined the queue. Its mixed-workload advantage depended on host load.

![Correct answers, throughput, idle wait and queue delay across the two workloads](evidence/ahti-reuse/performance.svg)

## What we measured

Four clients each sent four requests per burst. Each query counted
distinct payloads in the first 131,072 of one million records. In
mixed bursts, two clients used 32,768 records instead. Each policy
ran six times per workload, once in each position. The driver checked
each answer and counted failures without retrying. All six policies
used the same instrumented Ahti release, including the fixed-slot
controls. The [previous queue study](ahti-queue-result.md) used plain
Ahti, so the comparisons below use controls from this run.

| Policy | Heavy correct | Heavy correct/s | Mixed correct | Mixed correct/s | Small queue p95 |
|---|---:|---:|---:|---:|---:|
| One slot | 96/96 | 4.66 | 96/96 | 8.35 | 504 ms |
| Two slots | 88/96 | 6.58 | 94/96 | 14.61 | 256 ms |
| Physical guard | 95/96 | 2.41 | 96/96 | 7.50 | 804 ms |
| Guard + reuse credit | 94/96 | 4.23 | 96/96 | 10.65 | 338 ms |
| Guard + pool budget | 96/96 | 3.34 | 96/96 | 8.91 | 435 ms |
| Guard + both | 96/96 | 5.61 | 96/96 | 8.38 | 504 ms |

Rates include queue time and failed work. The last column covers the
48 small requests per policy. All 13 failures were HTTP 507 query
memory-limit responses. All occurred on heavy requests. Two slots
had the highest throughput in both workloads and lost ten requests.

## What each check contributed

**Reuse credit reduced idle waiting.** Each burst had 512 MiB of
physical growth room above its initial cgroup charge. The original
guard requested 224 MiB per heavy query and 64 MiB per small query.
Once charge rose by more than 288 MiB, a heavy request could be
deferred even with nothing running. The original guard spent 22.39
seconds in that state during heavy bursts, 56.7% of its measured time.

At idle the experimental dispatcher discounted up to half the estimate,
using the smaller increase in jemalloc held bytes and Linux anonymous
memory. It waited for a fresh sample after release and required an
empty pool and no occupied SQL slots. Both policies with credit
recorded zero time waiting after a deferral with no query in flight.
This measure excludes the cost of obtaining a fresh sample.

The combined policy discounted 90 heavy-only grants. In 24 cases the
client's charge reading plus the full estimate would have exceeded the
experimental threshold. None of the 90 calls showed sampled charge
growth above its reduced estimate. That observation cannot establish
that specific pages were reused or that the estimates bound future
growth. Held bytes include allocator metadata.

**The pool budget prevented two heavy calls from starting together.**
We estimated 144 MiB per heavy query and 48 MiB per small query in a
256 MiB logical pool. The dispatcher counted the larger of measured
pool use and outstanding estimates before adding a new request.
The combined policy ran at most one heavy call at a time and reached
three concurrent requests in mixed bursts. Credit alone still let
two heavy calls fail.

Across both policies with a pool budget, outstanding estimates alone
explain every logical deferral. No sampled pool reading independently
vetoed an admission. The results support testing a simpler size-based
queue. The measurements do not establish that continuous pool sampling
improved the logical decision.

## Why the last block matters

Host load changed sharply in block six. During the mixed burst with
both checks, the host was 99.9% busy, up from 16–18% in earlier
blocks. That burst took 4.11 seconds, up from 1.43–1.51 seconds.
Later, the heavy one-slot burst took 7.21 seconds at 99.8% host
utilization. The combined heavy burst had run at 55.3%. These are
host-wide CPU measurements. The experiment did not control other
work on the machine.

The table includes all six blocks. Recomputing the rates after
omitting each matched block in turn gives the following differences
in correct answers per second for the combined policy.

| Comparison | Heavy range | Mixed range |
|---|---:|---:|
| Against physical guard | +3.00 to +3.38 | −0.42 to +3.63 |
| Against one slot | −0.23 to +1.15 | −0.32 to +2.24 |
| Against two slots | −4.01 to −0.49 | −6.76 to −3.63 |

These ranges describe sensitivity to individual blocks. Omitting
block six alone gives 5.74 versus 5.98 for heavy queries and 10.89
versus 8.65 for mixed queries, comparing both checks with one slot.
The combined policy beat one slot in five mixed blocks and used
more peak memory in all six. Its worst mixed increase was 361.4 MiB,
compared with 299.2 MiB for one slot.

No sampled burst crossed 512 MiB of growth. The largest Linux sampling
gap was 19.43 ms, so brief peaks may have escaped detection. The 6 GiB
cgroup recorded no limit hits or OOM events. There were no queue
expirations or HTTP 429 responses. Final readiness and the one-million-row
count passed.

The next test should hold CPU availability steady and compare the
combined policy with a queue that allows one heavy plus small requests
using only size estimates. That would measure how much the live
allocator signal adds once concurrency is matched.

[Run and replay](../experiments/ahti-reuse/README.md) ·
[Computed results](evidence/ahti-reuse/report.json) ·
[Compressed trace](evidence/ahti-reuse/trials.jsonl.gz)
