# The peaks separated at batch 224

In both the 447- and 448-batch queries, **batch 224 on the large
worker** was the first point where the cumulative Linux peaks stayed
at least 4 MiB apart. The final table growth at 448 widened an existing
gap. The small worker had already dropped its query work by the time
we read the peak at 224. Its encoded reply was still live.

![At both sizes the two-step peaks pull above the delayed peaks at 224. The gap widens again at 448.](evidence/query-execution-phases/boundary.svg)

## What the peaks measure

We used the [previous study's](query-release-repeat-result.md) two
patterns of process anonymous memory after releasing replies. A
**two-step** rise adds at least 8 MiB at each of pairs 96 and 97. A
**delayed** rise changes by less than 8 MiB in absolute value at 96
and adds at least 16 MiB at 97. These labels use later observations.

We then looked back at the cumulative cgroup peak during pair 96.
For each completed batch we subtracted the highest delayed peak
from the lowest two-step peak. The [plan](evidence/query-execution-phases/plan.md)
required a gap of at least 4 MiB at every remaining sample through
work release. MB below means 1,000,000 bytes.

| Batches per query | Traced two-step / delayed | Gap at 223 (MB) | At 224 | At 447 | Both replies held |
|---:|---:|---:|---:|---:|---:|
| 447 | 4 / 8 | 0.29 | 9.20 | 10.86 | 10.86 |
| 448 | 7 / 5 | −0.23 | 6.68 | 8.65 | 18.09 |

Aligning the same services by the small worker's progress never
met the threshold. On the large worker the engine reservation rose
by exactly 3,670,016 bytes at 224 in all 24 traces. At 448 it rose
from 15,794,176 to 23,134,208 bytes in all 12 applicable traces.
Every sampled input reservation matched the forecast on both workers.

## An earlier clue at work release

After inspecting the traces we compared current cgroup charge just
after the small worker encoded its reply and just after it dropped
its work. This exploratory comparison includes both counter reads
and the host reservation check around `drop(work)`.

| Batches | Later rise | Services | Fall in current charge (MB) | Sampling window (ms) |
|---:|---|---:|---:|---:|
| 447 | Two-step | 4 | 0 | 0.015–0.017 |
| 447 | Delayed | 8 | 10.53–10.65 | 1.178–1.307 |
| 448 | Two-step | 7 | 0 | 0.014–0.035 |
| 448 | Delayed | 5 | 17.62–18.64 | 2.137–2.358 |

**447 batches gives the clearest comparison.** The large worker had
completed 135–193 batches by the small worker's release sample.
From 223 to 224, current charge then rose by exactly 8,912,896 bytes
in all 12 runs. In the four two-step runs the peak rose by that same
amount. In the eight delayed runs the rise fit below the earlier peak.

At 448 batches the small worker's release sample fell between the
large worker's 223 and 224 samples in every trace. Over that interval
current charge fell by 7.64–10.81 MB in the delayed runs and rose by
8.91–9.44 MB in the two-step runs. The cgroup covers both workers,
and the reads are sequential. We cannot assign the changes to a
particular allocation or establish that release timing caused them.

## Quiet controls and limits

Three passes ran 48 fresh Linux services under default glibc 2.44.
Each service kept two workers for 128 pairs of grouped COUNT queries.
Only pair 96 paired a small query with a large one. The other pairs
used two small queries. We balanced worker assignment and reply drop
order and alternated whether the traced service or its quiet control
ran first. The separate pilot is excluded.

| Batches | Mode | Two-step / delayed | Held peak gap (MB) | Median extra anonymous memory in final eight (MB) | Median large query collection (ms) |
|---:|---|---:|---:|---:|---:|
| 447 | Quiet | 5 / 7 | 10.83 | 23.79 | 97.07 |
| 447 | Traced | 4 / 8 | 10.86 | 23.85 | 98.24 |
| 448 | Quiet | 8 / 4 | 19.76 | 42.05 | 120.86 |
| 448 | Traced | 7 / 5 | 18.09 | 42.09 | 122.55 |

The final window compares the median after pairs 121–128 with the
median after pairs 25–32. Both patterns survived in quiet controls.
At each size **7 of 12 matched services differed in class**. The
median paired increase in collection time was 1.30% and 1.15% on
the large worker and 3.09% and 2.53% on the small worker, respectively.
These comparisons cannot separate tracing effects from run variability.
The release observation needs an independent test.

All 12,288 queries completed. All 6,144 pairs overlapped and returned
the host reservation to zero. No cgroup peak crossed the logical budget
in these runs. This workload does not establish an OOM guarantee.

The [work release experiment](query-work-hold-result.md) tested that
observation by keeping the small worker's work live through the large
worker's batch 224. Both requests reserved their grants in advance.

## Evidence

See the [environment](evidence/query-execution-phases/environment.txt),
[observations](evidence/query-execution-phases/observations.jsonl),
[checked traces](evidence/query-execution-phases/report.json),
[planned comparisons](evidence/query-execution-phases/comparisons.json),
[exploratory measurements](evidence/query-execution-phases/work_release.json)
and [replay commands](../experiments/query-predictor-round2/README.md#execution-around-table-growth).
