# Holding the small query's work moved the peak gap

Waiting until the large query completed batch 224 changed when the
two memory patterns separated. **At 447 batches, the persistent gap
disappeared. At 448, it moved to the final batch.** The wait kept more
memory live during growth in many runs. It offered no consistent
reduction in peak memory.

![At 447 batches the hold raises the lower peaks at batch 224. At 448 the two groups overlap at 224 with the hold but separate by about 20 MB before reply release.](evidence/query-work-hold/peaks.svg)

## When the peaks separated

The gap compares the lowest cumulative cgroup peak among services
with a subsequent two-step rise in anonymous memory to the highest
peak among those with a delayed rise. A negative gap means the ranges
overlap. The first persistent gap must reach 4 MiB and stay at least
that large through the large worker's work release. Measurements below
use decimal MB. Each row covers 12 services across three passes.

| Batches | Release | Two-step / delayed | Gap at 224 (MB) | First persistent gap | Gap with replies held (MB) |
|---:|---|---:|---:|---:|---:|
| 447 | Normal | 7 / 5 | 9.40 | 224 | 11.21 |
| 447 | Hold | 6 / 6 | −0.02 | None | 1.93 |
| 448 | Normal | 5 / 7 | 0.65 | 295 | 19.69 |
| 448 | Hold | 3 / 9 | −1.02 | 448 | 19.60 |

**447 batches.** At 224 the delayed group's peaks ranged from
71.35 to 71.78 MB under normal release and from 80.47 to 81.37 MB
with the hold. The two-step peaks stayed around 81–83 MB in both
modes. Keeping the small work alive raised the lower end of the range.
The engine reservation rose by exactly 3,670,016 bytes during batch
224 in every trace at both sizes.

**448 batches.** Normal release did not reproduce the earlier study's
persistent gap at 224. The first qualifying sample was 295. This is
a threshold crossing, with no evidence of a table growth event at
295. With the hold, the gap was still only 2.65 MB after batch 447.
The last batch took it to 19.60 MB. All three held two-step runs
came in pass three, so the exact boundary depends on a small group.

## What the hold cost

We also compared each hold with its matched control regardless of
the later rise. The table gives the median of 12 paired differences
per size, computed as hold minus normal. The final window compares
median anonymous memory after pairs 121–128 against pairs 25–32.

| Batches | Current at 224 (MB) | Peak at 224 (MB) | Peak growth from 223 to 224 (MB) | Peak with replies held (MB) | Final window (MB) | Pair 96 time (ms) |
|---:|---:|---:|---:|---:|---:|---:|
| 447 | −0.15 | −0.15 | +0.26 | +0.49 | +0.01 | −1.25 |
| 448 | +18.41 | +3.04 | +1.57 | −0.58 | −0.14 | −2.20 |

At 448 the median increase in current charge was much larger than the
change in cumulative peak. Some services had already reached a high
peak before the small worker dropped its work. Across both sizes, all
1,536 samples after the mixed pair stayed at least 16 MiB above baseline.

The small worker waited a median 20.40 ms at 447 and 8.92 ms at 448.
The large query continued during that wait. Pair duration varied in
both directions, so the negative medians give little evidence of a
speedup. The later rise differed in 9 of 24 matched pairs. Grouping by
that outcome alone cannot estimate how much memory waiting costs.

## Did release actually move?

All 24 held runs finished encoding before the large worker recorded
224. Every held pre-drop sample started after that reading finished,
with both grants still paid. In 23 of 24 normal runs the small worker
finished releasing work before the reading began. One 448-batch
control finished encoding late. We kept it in the main analysis.
[Excluding it and its match](evidence/query-work-hold/sensitivity.txt)
left the 295 and 448 boundaries unchanged.

Across all 27 delayed runs, current charge fell by 10.52–10.65 MB
at 447 or 17.61–19.54 MB at 448 across the small work drop. Among
the 21 two-step runs the charge stayed flat or rose by up to 0.26 MB.
The timing of release helps explain the early peak difference.
The later difference at 448 survives the hold. For admission planning,
the next question is how much overlap to budget for when a peer's
work can remain live across a growth boundary.

All 12,288 queries completed. All 6,144 pairs overlapped and returned
the host reservation to zero. No measured cgroup peak exceeded its
logical host budget. These results apply to the measured workload and
provide no general OOM guarantee.

## What changed in the experiment

We repeated the [execution study](query-execution-phases-result.md)
under default glibc 2.44 on Linux. We used the same two query sizes,
host budgets and release orders. Both modes in this study traced both
workers. Each service ran 95 small pairs, one mixed pair and 32 more
small pairs on the same host and workers. Every query reserved its
grant before execution. We ran three passes, each with both worker
assignments and both reply release orders per size and mode. Adjacent
services matched on those settings and alternated which mode ran first.

Only the mixed pair used the signal. Once the large worker sampled
batch 224 it sent a signal without blocking. The small worker built
its reply and either went straight to work release or waited up to
two seconds for that signal. A new counter reading immediately before
the drop kept the wait separate from the drop. The controller released
the replies in the scheduled order once both workers finished.
A separate pilot verified the signal and is excluded.

We classified runs by process anonymous memory after reply release.
A two-step rise adds at least 8 MiB at each of pairs 96 and 97.
A delayed rise changes by less than 8 MiB in absolute value at 96
and adds at least 16 MiB at 97. The cgroup counters cover the whole
service. Each read takes time, and workers can run between reads.
The comparison cannot identify individual allocations.

## Evidence

See the [plan](evidence/query-work-hold/plan.md),
[environment](evidence/query-work-hold/environment.txt),
[predictions](evidence/query-work-hold/predictions.json),
[raw observations](evidence/query-work-hold/observations.jsonl),
[checked traces](evidence/query-work-hold/report.json),
[paired comparisons](evidence/query-work-hold/comparisons.json)
and [replay commands](../experiments/query-predictor-round2/README.md#holding-small-work-through-batch-224).
