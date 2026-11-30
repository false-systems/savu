# Frozen COUNT plus SUM predictions

**Freeze and push this file and [the source derivation](count-sum-derivation.md)
before any sampled COUNT+SUM run or any COUNT+SUM run at these sizes.** Preserve
both files unchanged afterwards. Record their commit and SHA-256 hashes with
the results. Only one tiny unsampled query preceded freezing: 32 rows, seven
groups; its checked output and plan are recorded in the derivation.

## Source-derived predictions

The source derivation identifies the **last hash-table doubling from b to 2b**
as the predicted primary witness event at every size below. It compares that
event's debt against each vector-growth event, startup and output. Observing
that event with the sampler is a judgment, not a source guarantee. The rule
below selects by the trace, never by predicted R or event labels.

For this non-null Int64 COUNT+SUM shape, source gives:

```text
primary R               = 38*b + 65,536
primary named containers= 75*b + 65,552
maximum query R         = 52*b + 65,536
P0                      = 129,048,576  (fixture reservation arithmetic)
maximum query raw pool  = P0 + maximum query R
maximum full-run pool   = max(2*P0, maximum query raw pool)
logical output minimum  = 24*groups
output buffer capacity  = 24*b  (conditional no-copy path)
```

The container inventory, capacity conditions and all source citations are in
the frozen derivation. No prior residual or ratio is used to compute them.

| Groups | Last old buckets b | Primary R, exact | Containers, exact under stated assumptions | Maximum query R, exact | Maximum query raw pool, exact | Maximum full-run pool, exact | End H minimum | Retained output value capacity |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1,000,000 | 1,048,576 | 39,911,424 | 78,708,752 | 54,591,488 | 183,640,064 | 258,097,152 | 24,000,000 | 25,165,824 |
| 2,000,000 | 2,097,152 | 79,757,312 | 157,351,952 | 109,117,440 | 238,166,016 | 258,097,152 | 48,000,000 | 50,331,648 |
| 8,000,000 | 8,388,608 | 318,832,640 | 629,211,152 | 436,273,152 | 565,321,728 | 565,321,728 | 192,000,000 | 201,326,592 |
| 16,000,000 | 16,777,216 | 637,599,744 | 1,258,356,752 | 872,480,768 | 1,001,529,344 | 1,001,529,344 | 384,000,000 | 402,653,184 |

All entries are bytes except group/bucket counts. End H is whole-process net
growth, not an isolated result counter. The source-derived logical output
floor is used as a secondary prediction for H, not asserted to prove that
other process allocations cannot shrink. The stronger capacity figure is
reported as source-derived context, not an additional primary acceptance test.

## Fixed experiment and schedule

- Same `owned-no-spill` binary mode, 16,000,000 total rows, owned 8,192-row
  input batches, execution batch target 16,000,000, one partition, fixed input
  values and original buffer dropped before sampling. Only SQL shape changes.
- Cgroup 4,294,967,296 bytes; pool 3,221,225,472; guard margin 67,108,864;
  maximum observation age 250 ms; zero swap; timeout **300 seconds**.
- DataFusion 55.2.0 is not patched. Sampler, admission, adapter and Lean are
  unchanged. Diagnostic-only SQL selection, SUM validation and a
  successful-growth peak recorder are added. The latter covers fixture
  construction, which the ordinary query-window samples do not cover.
- Native Linux rebuild before measurement. Record source/binary hashes,
  environment, actual settings, ownership checks, plan and process outcome.
- Controls first: COUNT-only at 1,000,000 groups, **three scheduled attempts**.
  Expected R is 31,522,816. The unchanged COUNT state, rederived from sources
  S3, S4, S6–S10, gives containers `51b+16b+65,552=70,320,144` at b=1,048,576.
  Each control must complete correctly, have exact R and pass the same X
  tolerance test below. Stop the entire series at any failed/undecided control.
- Then COUNT+SUM at **1M, 2M, 8M, 16M groups**, in that order, three scheduled
  attempts each. Run sequentially. No retries, replacements or tuning.
  Keep refusal, timeout, kill or invalid evidence as a result; continue only
  the remaining predeclared non-control attempts. No fallback size is scheduled.
- Preserve stdout/stderr separately. Report each attempt, not an average.
  A kill/refusal/timeout prefix is partial; its extrema are not full peaks.

COUNT+SUM uses `SAVU_PROBE_QUERY=count-sum`; controls leave that variable unset.
Both use `SAVU_PROBE_LIMITS=scale`, `SAVU_PROBE_ROWS=16000000`, and
`SAVU_SAMPLE_MEMORY=1`. Only the completed tiny check used sampling disabled.
The physical plan and `SingleHashAggregateStream[0]` consumer must be recorded
for each large run; record any departure from the predicted source path.

## Primary selection and acceptance

Reuse [the scale procedure](scale-prediction.md#primary-witness-and-acceptance):
H = allocator minus that run's baseline allocator, R = pool minus baseline
pool. H includes **all process growth**. Select the **first maximum H−R among
ordinary samples before the first recorded pool decrease**. Baseline and
forced end are not eligible witnesses. Do not select on the expected numbers.

Let U be baseline allocator error bound plus witness allocator error bound,
using the new trace's recorded values, never an assumed numerical bound.
Let X = H minus the table's predicted container value. Compare `[X−U,X+U]`
with **[0, 857,782] bytes**. This is the explicitly reused **measured tolerance**
from the earlier twelve-trace counter envelope, not a source-derived bound
or a predicted residual. Citation: [relative-step check, completed/refused
trace envelope](relative-step-check.md).

- **Supported:** exact predicted R and the full X interval inside the tolerance.
- **Contradicted:** R differs, or the full X interval is outside the tolerance.
- **Undecided:** interval crosses an edge, or required valid data is missing.

Apply the recorded-witness test to a partial trace only with a **partial-prefix**
qualification. It cannot establish full-run support. No qualifying witness is
unknown, not zero. Preserve the strict reporter's warnings and exit 4 for
incomplete or invalid evidence. Do not weaken parsing or repair the raw stream.
Unexpected plans invalidate attribution to this source path even if numeric
comparisons happen to pass; report that limitation explicitly.

## Secondary comparisons, not primary acceptance

1. Compare sampled query-window pool maximum and callback-recorded full-run
   pool maximum with their separate exact predictions. The latter includes
   original-plus-copy fixture ownership. Refused/killed coverage is partial.
2. At forced end, with the collected result held, compare `[H−U,H+U]` to
   `24*groups`: supported if its lower edge meets the floor, contradicted if
   its upper edge is below, otherwise undecided. No end sample means unknown.
3. Only **after** a run, report X−200,000 and its counter interval as a
   comparison to the earlier approximate residual. That reference is not a
   predicted value, a selected constant or an acceptance criterion here.
4. Report any larger later H−R, using the reused pairwise counter treatment
   in [the scale prediction](scale-prediction.md#secondary-predictions-never-used-to-accept-or-reject-the-primary).
5. Record the proposal's charge as **(75/38) × peak R**, compared with peak H
   for each COUNT+SUM attempt. This is the new source-derived leading-term
   factor, not an earlier measured ratio. Both peaks are baseline-subtracted;
   the user confirmed this interpretation before freezing. Do not add X's
   tolerance to the factor. Preserve exact numerator/denominator, report the
   byte excess and percentage, and the counter uncertainty at peak H.
   A sampled allocator maximum is not exact physical/cgroup charge. This
   cost comparison is descriptive, not a bound proved for all samples.

If any prediction is contradicted, leave both frozen documents intact and
write a separate `docs/count-sum-postmortem.md`, explicitly **post hoc**, naming
the failed term or witness assumption. Do not refit within this session.
No enforcement design, merge, publication or deployment is authorized.
