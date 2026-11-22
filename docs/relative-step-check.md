# Relative step: every recorded sample

Evidence committed at **4c6cde7**, analyzed on 2026-11-21. This analysis uses
no new query runs or measurements. No harness, admission, adapter or Lean
changes. Separately authorized repository validation is recorded below.

**Observed:** the proposed offset of about 279,000 bytes does **not** cover
every sample, even when the reservation term uses the largest value seen
so far. Startup provides a counterexample larger than the counter uncertainty.
For the nine completed and three valid refused traces, the smallest common
offset fitting the recorded point values is **661,174 bytes**. Including the
six partial single-batch kill traces raises it to **690,063,620 bytes**.
These are fitted sample envelopes, not contractual or future-run bounds.

**Read from source → inferred:** old and new hash tables coexist during
growth, before the reservation is updated. Together with the spill-sorting
allowance, this offers a conditional explanation for the near-two growth
samples. It does not bound the whole process by twice its reservation.

## Definitions, scope and uncertainty

For sample i, with that run's initial `baseline` sample denoted by 0:

```text
H[i]     = allocator[i] - allocator[0]
R[i]     = pool[i] - pool[0]
Rpeak[i] = max(R[0], ..., R[i])
D[i]     = H[i] - 2*R[i]
Dpeak[i] = H[i] - 2*Rpeak[i]
c_point  = max_i Dpeak[i]
```

**H is net growth of the whole process, not the aggregate alone.** It includes
planning, runtime, sampler and output changes as well as aggregate state.
Baseline subtraction removes the initial level, not the ownership ambiguity.
R is also a total-pool difference, not a per-operator counter. Rpeak uses only
the recorded past, not the run's eventual maximum. All bytes below use these
definitions, including the source comparison.

Every baseline pool value is **129,048,576** bytes: the input remains reserved.
Baseline allocator values are 128,657,058 / 128,657,064 / 128,657,067 for the
1,000 / 100,000 / 1,000,000-group runs. For the two original valid 16-million
group runs they are 128,657,070; for the rerun, 128,657,052. The batch-experiment
kills use 128,120,204; the original-probe kills use 128,119,584.

The recorded allocator error bounds are 65,536 bytes at baseline and 131,072
at each subsequent sample. Conservatively, **U = 196,608 bytes** bounds the
uncertainty of their difference. The baseline compared with itself has H=0
and U=0. No independence, cancellation or averaging is assumed. For a fitted
offset, `max(Dpeak-U)` is its uncertainty lower edge and `max(Dpeak+U)` its
upper edge. The latter covers the counter uncertainty at recorded samples;
it does not cover unsampled peaks or the delay between reading pool and
allocator. These are sequential readings, not an atomic snapshot.

The fixed hypothesis tested before inspection was **c0 = 279,179**, the larger
of the two supplied anchors. A positive `Dpeak-c0` at most U is **undecided**;
only an excess greater than U is a clear refutation. Fitting another c does
not rescue the original c0 hypothesis. Because the baseline is included,
the fitted c cannot be negative.

All samples, including baseline and forced `end`, are included. The harness
collects and holds the entire result through `end`, then stops sampling before
validation and result drop. The sampling target is 5 ms, not a guaranteed
cadence. See [the harness/lifetime analysis](handoff-gap-check.md#1-can-the-traces-show-handoff)
and [Sampler::start/finish](../crates/savu/examples/support/gap.rs#L69).

## 1. Every sample of the nine completed runs

**Observed.** A witness is `raw-log line @ elapsed microseconds`. Each maximum
uses its **first** occurrence; ties need not be consecutive. Filenames are
`groups-GROUPS-RUN.log` in [group-state-raw.tar.gz](evidence/group-state-raw.tar.gz).
The `max Dpeak` column is also the **smallest c_point making the inequality
hold at every recorded sample of that run**. Thus the answer with each fitted
c is yes, by construction; this is not an independent predictive test.

| Groups / run | Samples | max H−2R; witness | max H−2Rpeak = c_point; witness | c uncertainty interval | Fixed c0: clear / undecided excess samples |
|---|---:|---|---|---|---:|
| 1,000 / 1 | 320 | 214,067; 35 @ 131,833 | 214,067; 35 @ 131,833 | 17,459–410,675 | 0 / 0 |
| 1,000 / 2 | 328 | 214,067; 36 @ 136,679 | 214,067; 36 @ 136,679 | 17,459–410,675 | 0 / 0 |
| 1,000 / 3 | 333 | 376,867; 14 @ 5,368 | 376,867; 14 @ 5,368 | 180,259–573,475 | 0 / 1 |
| 100,000 / 1 | 609 | 2,110,695; 625 @ 3,656,796 | 524,939; 15 @ 10,891 | 328,331–721,547 | 2 / 1 |
| 100,000 / 2 | 575 | 2,110,695; 591 @ 3,388,983 | 530,581; 13 @ 5,305 | 333,973–727,189 | 1 / 1 |
| 100,000 / 3 | 566 | 2,110,695; 581 @ 3,332,424 | 530,581; 13 @ 5,236 | 333,973–727,189 | 1 / 0 |
| 1,000,000 / 1 | 2,528 | 16,790,760; 2544 @ 15,051,585 | 661,174; 13 @ 5,282 | 464,566–857,782 | 1 / 19 |
| 1,000,000 / 2 | 2,530 | 16,790,760; 2546 @ 15,077,980 | 524,953; 15 @ 11,259 | 328,345–721,561 | 1 / 19 |
| 1,000,000 / 3 | 2,467 | 16,790,760; 2483 @ 14,898,300 | 596,118; 11 @ 5,290 | 399,510–792,726 | 1 / 18 |

The max D witnesses at 100,000 and 1,000,000 groups are at held-result handoff,
with R=0. All are `end` except 100,000/run 3, whose immediately preceding
ordinary sample ties its `end`. Rpeak at those witnesses is 4,397,696 and
50,202,880 respectively. Remembering the old reservation makes Dpeak small
at handoff; it does not mean the output is still reserved.

**Clear refutation of c0:** `groups-1000000-1.log:13` reports
H=661,174, R=Rpeak=0 at 5,282 µs. Its excess over c0 is **381,995 bytes**,
greater than U=196,608. Even its counter lower edge, 464,566, exceeds c0.
This is startup, not handoff. All six 100,000/1,000,000-group runs clearly
refute c0. The 1,000/run 3 excess is only 97,688: **undecided**, not a clear
refutation. Runs 1 and 2 have no point-value violation, but their uncertainty
intervals do not prove the physical inequality with c0.

Across the nine completed traces, c_point=**661,174**. The common counter
uncertainty interval is **464,566–857,782**. Using 857,782 instead covers the
recorded counter upper edges, still not the intervals between samples.

## 2. Refused and killed runs

**Observed.** The valid 16-million-group set is the two original valid logs
plus the committed [rerun](evidence/group-count-rerun/rerun-report-input.log).
The damaged original third log is excluded, not repaired or counted as a
fourth replicate. In each valid refusal trace the maxima below occur before
the final refusal. Including the cleanup `end` sample does not change them.

There are two committed cohorts of single-batch kills: **B** is the batch-size
experiment, [batch-raw.tar.gz](evidence/batch-raw.tar.gz), filenames
`run-16000000-RUN.log`; **O** is the original probe,
[gap-raw.tar.gz](evidence/gap-raw.tar.gz), filenames
`final-probe-16000000-large-RUN.log`. Both cohorts are included, not pooled
as repetitions of an identical binary. All kill numbers describe only the
**recorded prefix**, never a complete-run peak.

| Trace / outcome | Samples | Recorded R range | max H−2R = max H−2Rpeak = c_point; first witness | c uncertainty interval | Fixed c0: clear excess samples |
|---|---:|---|---|---|---:|
| 16M / 1, refusal | 463 | 0–134,316,032 | 524,967; 15 @ 10,660 | 328,359–721,575 | 1 |
| 16M / 2, refusal | 450 | 0–134,381,568 | 489,135; 13 @ 5,211 | 292,527–685,743 | 1 |
| 16M / rerun, refusal | 392 | 0–134,414,336 | 524,883; 28 @ 10,737 | 328,275–721,491 | 1 |
| B / 1, OOM kill, partial | 2,350 | **0 throughout** | 690,063,620; 2355 @ 15,006,226 | 689,867,012–690,260,228 | 2,347 |
| B / 2, OOM kill, partial | 2,158 | **0 throughout** | 409,045,252; 1415 @ 9,164,278 | 408,848,644–409,241,860 | 2,148 |
| B / 3, OOM kill, partial | 830 | **0 throughout** | 409,045,252; 447 @ 2,775,812 | 408,848,644–409,241,860 | 826 |
| O / 1, OOM kill, partial | 545 | **0 throughout** | 409,045,892; 248 @ 1,486,196 | 408,849,284–409,242,500 | 543 |
| O / 2, OOM kill, partial | 522 | **0 throughout** | 409,045,892; 243 @ 1,468,788 | 408,849,284–409,242,500 | 520 |
| O / 3, OOM kill, partial | 550 | **0 throughout** | 409,045,892; 247 @ 1,481,870 | 408,849,284–409,242,500 | 548 |

For the refusal maxima, H/R in bytes are 1,442,471 / 458,752,
489,135 / 0, and 1,442,387 / 458,752 (pairs, not quotients).
Rpeak equals R at those witnesses. All three clearly
refute c0. Adding them to the completed set does **not** raise its fitted
661,174-byte point offset or 857,782-byte counter upper envelope.

**Observed:** no kill sample records any reservation beyond the input:
P=129,048,576 everywhere, hence Rpeak=0 everywhere. The B logs each contain
only `try-grow call=0 consumer=audit-input bytes=129048576` and no query
growth call. The O archived logs contain sampled stdout rather than a
complete reservation-event history. **Inferred:** consistent with allocation
inside the first batch before the first aggregate reservation update (source
below). **Unknown:** the samples cannot rule out an unsampled event or an
unrecorded tail immediately before death. They do not prove a complete
event-by-event zero-reservation history for the O cohort.

The largest recorded H is 690,063,620 in B/1, with allocator=818,183,824
and baseline=128,120,204. This is whole-process growth, not 690 MB attributed
to the aggregate. Across **all 18 recorded traces/prefixes**, the smallest
common point offset is therefore **690,063,620**; the counter upper envelope
is **690,260,228**. The corresponding lower edge is 689,867,012. Since Rpeak
is zero in the kills, this fit merely puts their entire recorded growth
into c. It does not extend the small-offset relation to single-batch inputs.

## 3. How the ratio moves

**Observed point ratios**, only where R>0. H remains whole-process growth.
Rules fixed before inspecting the results: “near two” is **1.9 ≤ H/R ≤ 2.1**;
“near maximum” is **at least 95% of that run's maximum H/R**. A window is a
consecutive sequence of qualifying samples, interrupted by any nonqualifying
sample, including R=0. The reported duration is the longest window's
first-to-last sampled span, **not proof of continuous dwell**. A one-sample
window has span zero and unknown actual duration. Ratio uncertainty is U/R;
these thresholds classify point values, not exact physical ratios.

| Groups / run | H/R first → maximum → last, R>0 | Near two: samples; longest span µs | Near maximum: samples / windows; longest span µs | R=0 and H>U: startup + terminal |
|---|---|---|---|---:|
| 1,000 / 1 | 3.871 → 3.871 → 3.870 | 0; — | 311 / 5; 564,910 | 0 + 0 |
| 1,000 / 2 | 3.871 → 3.871 → 3.870 | 0; — | 319 / 6; 530,823 | 0 + 0 |
| 1,000 / 3 | 3.871 → 3.871 → 3.870 | 0; — | 325 / 4; 1,491,880 | 1 + 0 |
| 100,000 / 1 | 3.144 → 3.144 → 1.058 | 0; — | 1 / 1; 0 | 1 + 1 |
| 100,000 / 2 | 1.597 → 2.272 → 1.073 | 0; — | 1 / 1; 0 | 1 + 1 |
| 100,000 / 3 | 1.597 → 2.123 → 1.073 | 0; — | 2 / 1; 5,177 | 1 + 2 |
| 1,000,000 / 1 | 2.496 → 2.496 → 1.051 | 36; 108,850 | 1 / 1; 0 | 1 + 1 |
| 1,000,000 / 2 | 3.144 → 3.144 → 1.045 | 35; 110,009 | 1 / 1; 0 | 1 + 1 |
| 1,000,000 / 3 | 1.597 → 2.123 → 1.051 | 35; 107,580 | 8 / 3; 18,105 | 1 + 1 |

- **1,000 groups:** a roughly 3.87 plateau, not an observed rise to two and
  return. R is only 114,400 at the plateau. U/R is about 1.72, and process
  overhead matters. This is not evidence that the aggregate itself uses 3.87
  times its reservation. The longest near-maximum windows are 544,075–1,108,985,
  183,839–714,662 and 10,473–1,502,353 µs respectively.
- **100,000 groups:** early ratios vary; all three later show H/R≈2.123 at
  the previously selected largest-gap samples, then fall toward 1.06–1.07.
  The intercept c/R≈0.123 alone puts those samples outside the predeclared
  near-two band. That band has not been widened after seeing the data.
  The near-maximum witnesses are 10,891 µs, 17,149 µs, and 23,178–28,355 µs.
- **1,000,000 groups:** each has four near-two windows and later readings
  below 1.5. Their longest near-two windows are 633,527–742,377,
  642,479–752,488, and 641,423–749,003 µs. These are the approximately 2.008
  growth plateaus behind the earlier 35.08 MB raw-gap candidates. They are
  **not** the largest H/R: startup/smaller-reservation values are larger.
  The near-maximum witnesses for runs 1 and 2 are single samples at 10,815
  and 11,259 µs; run 3's longest such window is 100,443–118,548 µs.

There are **14 completed-run samples with R=0 and H>U**: seven at startup and
seven in the terminal low-pool suffix. Six terminal samples are forced `end`;
the seventh is the immediately preceding ordinary sample in 100,000/run 3.
Startup low-pool samples are not handoff. R=0 means **input-only pool**, not
zero total reservation. The 1,000-group final result is too small for H>U.

## 4. What the pinned source explains

**S = read from source; I = inferred under stated conditions.** DataFusion
**55.2.0**, hashbrown **0.17.1**, not main. The physical-plan and hashbrown
source trees read here match the pristine copies verified in the
[source audit](aggregate-bound-audit.md). Links below name the pinned files,
functions and lines. The saved rerun plan/stderr identifies
`SingleHashAggregateStream[0]`, not the legacy grouped stream.

| Site and pinned source | What it says / implication | Status |
|---|---|---|
| Harness `run`, [admission_boundary.rs:249–286](../crates/savu/examples/admission_boundary.rs#L249); `RuntimeEnvBuilder::build`, [runtime_env.rs:497–500][runtime]; `DiskManagerBuilder::default`, [disk_manager.rs:57–64][disk] | One input partition, target partitions=1, `SELECT key, COUNT(*) ... GROUP BY key`; runtime uses default disk manager. Temporary files are enabled, so the Single stream includes spill headroom even if this run never spills. | S, with path selection corroborated by saved plan |
| `SingleHashAggregateStream::reservation_size_for_table`, [single_stream.rs:393–407][single-size]; `AggregateHashTable::memory_size`, [common.rs:271–287][table-size] | Building-state report is accumulator sizes + group-key size + group-index vector capacity bytes. Add **4G** for spill sorting when spill context exists; G is group count. These are selected state estimates, not exact whole-process bytes. | S |
| `handle_reading_input`, [single_stream.rs:438–479][single-read]; `aggregate_batch_inner`, [common.rs:188–213][batch] | Evaluate batch, intern its keys, update accumulators, **then** compute size and `try_resize`. It is not a size computed before growth and immediately reported afterwards: the **previous** successful batch reservation stays in force during the current batch's allocations. | S |
| `GroupValuesPrimitive::intern/size`, [primitive.rs:138–181][primitive]; `CountGroupsAccumulator::update_batch/size`, [count.rs:648–660][count-update] / [777–778][count-size]; `DFHeapSize for Vec`, [heap_size.rs:238–245][heap]; `VecAllocExt`, [proxy.rs:109–110][vec] | Int64 key map entries are `(usize,u64)`; report is usable map capacity ×16 plus key vector capacity ×8. COUNT has an Int64 vector; group indices are usize. On the recorded 64-bit target these vectors cost 8 bytes per capacity slot. Map report omits empty buckets/control bytes. | S |
| hashbrown `bucket_mask_to_capacity`, [raw.rs:182–190][capacity]; `TableLayout::calculate_layout_for`, [201–235][layout]; NEON `Group`, [neon.rs:16–21][neon] | For b power-of-two buckets at these sizes, usable capacity is 7b/8. Map report is **14b**, but requested allocation is **17b+8** with 16-byte entries and 8-byte control group on this target. | S arithmetic; layout conditions explicit |
| `reserve_rehash_inner`, [raw.rs:2739–2789][rehash]; `resize_inner`, [2885–2956][resize] | A full map grows to the next capacity. Allocate the new table, copy/reinsert while the old table remains alive, swap, then free the old allocation on scope exit. At a doubling, old+new map storage is **51b+16**, not merely the new 34b+8. | S ordering; I size under doubling conditions |
| Same sites plus spill estimate above | At a full-map boundary, if G=7b/8, key and count capacities are b, and batch-index capacity is n, previous R is **33.5b+8n**. During doubling, those four containers use **67b+8n+16**. Adding other net process growth X gives **H = 2R + X − 8n + 16**. | I conditional explanation, not measured capacity or a bound on X |
| `handle_producing_output`, [single_stream.rs:665–687][output] | Final output batch stays alive while table is dropped and reservation becomes zero. Earlier output may already belong to the collector. Rpeak remembers prior commitments but does not re-reserve this output. | S ordering; I consequence for the ratio |
| `GroupsAccumulator::update_batch/size`, [groups_accumulator.rs:126–132][acc-update] / [238–245][acc-size]; `ArrayAggGroupsAccumulator::update_batch`, [array_agg.rs:624–647][array] | API imposes no allocation limit before the post-batch size report. Variable-width keys, large batches and accumulating aggregates need additional terms/constraints. ARRAY_AGG, for example, retains input batches. No general factor-two bound follows. | S API/retention; I absence of a bound from these facts |

### Conditional arithmetic behind the selected samples

**Inferred, not a capacity observation.** Let b be the old bucket count, with
G=7b/8 groups just before a new distinct key requires growth. Assume non-null
Int64 keys, one COUNT, no intervening reservation change, key and count vector
capacities both b, index capacity n, and a full-map doubling to 2b. During the
rehash, the key and count vectors have not yet grown: map entry lookup occurs
before pushing the new key, and COUNT updates after interning the batch.
Then the source formulas give:

```text
previous R = 14b + 8b + 8b + 8n + 4*(7b/8) = 33.5b + 8n
containers during rehash = (17b+8) + (34b+8) + 8b + 8b + 8n
                        = 67b + 8n + 16
H = containers + X = 2R + (X - 8n + 16)
```

X is the remainder of **whole-process net growth** above the pre-query
baseline, not a known constant or an independently measured allocation.
The equations describe one overlap interval, not every point of a batch.

With n=8,192, b=65,536 predicts R=2,260,992, and b=1,048,576 predicts
R=35,192,832: exactly the two supplied reservation values. Their H values
would require X=344,699 and X=344,619 respectively, giving the supplied
c=279,179 and 279,099. Thus the same algebra is compatible with both selected
samples without a b-dependent offset. This is a **source-compatible
explanation**, not proof that those private capacities or instructions were
observed. Deriving X by subtraction does not independently confirm it.

**Could it exceed two? Yes, conditionally, and the small-offset relation is
already refuted by the traces.** With temporary files disabled, the same
container/capacity assumptions remove 4G from the reservation: R=30b+8n,
while the overlap remains 67b+8n+16. For large b relative to n its container
ratio approaches **67/30 ≈ 2.233**, with an excess above 2R growing as
7b−8n+16. This is a deduction about a different setting, **not a new run**.
The source does not bound X. Nor does it prevent a large first batch from
allocating while the aggregate's reservation is still zero, as the kill
prefixes illustrate. Variable-width key payloads and accumulator state that
grows with retained values cannot be substituted into the Int64/COUNT formula
without further bounds. No universal factor-two claim is justified.

## What is still unknown

- Exact table/vector capacities and instruction boundaries at sampled spikes.
  There are no resize-event markers in these traces. The conditional source
  explanation is not a measured correlation of capacity events and samples.
- The aggregate-only component of H, and a contractual bound on X. The fitted
  offsets include process overhead and counter behavior; they cannot become
  operator allowances just by changing their name.
- What happened between samples, during the gap between sequential counter
  reads, or in the unrecorded tail before each kill. The 857,782-byte counter
  upper envelope is not an all-times physical safety bound.
- Result teardown: sampling stops with the collected result still alive.
  Rpeak masks released reservations algebraically; it is not current credit.
- Whether any fitted offset holds for other inputs, settings, concurrency,
  allocator implementations or future runs. This session makes no such claim
  and selects no enforcement design.

## Reproduction and checks

Only committed logs and summaries were read. The read-only Rust helper below
recomputed every sample. For all **18** traces it reproduced the committed
sample count, largest raw allocator-minus-pool gap and exact first maximum
record. It rejected a deliberately missing summary with **exit 4**, emitting
no numeric output. It does not read live memory counters or execute queries.

The separately authorized repository gate passed all six tasks in a clean,
detached checkout of **fada520**, with exact-commit verification of 161 declared
inputs. This rebuilt and ran ordinary native query/allocator tests, example
unit tests, strict Clippy, and both Lean packages/vector suites. Those test
outputs are **not new trace evidence** for this report. The dedicated large
memory diagnostic explicitly reported `NOT RUN`; its named OOM test remained
explicitly ignored with its cgroup requirement, not passed. Native linking
reported a compact-unwind-size warning; the gate still passed. No new Linux
memory experiment ran. The original worktree's unrelated untracked `.DS_Store`
prevented exact-commit verification there and was left untouched; the clean
checkout was used without changing exclusions or weakening checks.

Archive SHA-256 values:

```text
group-state-raw.tar.gz  3b24be067f28b285d8b444b8b1cfb8b26b3c53b616d8f9b3dadf211b19c96463
batch-raw.tar.gz        b1db047ab10407a0b49bf7554068577e238f9e15fa1001fcdb44387b09cbef29
gap-raw.tar.gz          97b1d126a624ea28016d48cb459b9aba366febaeb1ae2e0b6b6ad4497ec51596
```

The helper ran offline with Rust and the already cached `serde_json=1.0.154`.
Its scratch manifest was package `relative-analysis`, edition 2024, with an
empty `[workspace]` and only that dependency. This adds no repository package
or release dependency. Save the code below as its `src/main.rs`. Extract the
eleven named original group logs into `RAW_DIR/groups`, the three B logs into
`RAW_DIR/batch`, and the three O logs into `RAW_DIR/original`; leave the rerun
at its committed path. Run `cargo run --offline --manifest-path PATH/Cargo.toml
-- REPO RAW_DIR`. Output is one JSON object per trace, including exact witnesses,
tie counts, all qualifying ratio windows and low-pool samples.

[runtime]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/execution/src/runtime_env.rs#L497
[disk]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/execution/src/disk_manager.rs#L57
[single-size]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/single_stream.rs#L393
[single-read]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/single_stream.rs#L438
[table-size]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/aggregate_hash_table/common.rs#L271
[batch]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/aggregate_hash_table/common.rs#L188
[primitive]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/group_values/single_group_by/primitive.rs#L138
[count-update]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/functions-aggregate/src/count.rs#L648
[count-size]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/functions-aggregate/src/count.rs#L777
[heap]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/common/src/heap_size.rs#L238
[vec]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/common/src/utils/proxy.rs#L109
[capacity]: https://docs.rs/crate/hashbrown/0.17.1/source/src/raw.rs#182
[layout]: https://docs.rs/crate/hashbrown/0.17.1/source/src/raw.rs#201
[neon]: https://docs.rs/crate/hashbrown/0.17.1/source/src/control/group/neon.rs#16
[rehash]: https://docs.rs/crate/hashbrown/0.17.1/source/src/raw.rs#2739
[resize]: https://docs.rs/crate/hashbrown/0.17.1/source/src/raw.rs#2885
[output]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/single_stream.rs#L665
[acc-update]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/expr-common/src/groups_accumulator.rs#L126
[acc-size]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/expr-common/src/groups_accumulator.rs#L238
[array]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/functions-aggregate/src/array_agg.rs#L624

### Read-only analysis helper

```rust
use serde_json::{Value, json};
use std::{error::Error, fs, path::Path, process::ExitCode};
type Result<T> = std::result::Result<T, Box<dyn Error>>;
const C: i64 = 279_179;
fn n(v: &Value, key: &str) -> Result<i64> {
    v[key].as_i64().ok_or_else(|| format!("missing integer {key}").into())
}
#[derive(Clone)]
struct S { line: usize, v: Value, t: i64, h: i64, r: i64, rp: i64, u: i64 }
fn pack(s: &S) -> Value {
    json!({"line":s.line,"t_us":s.t,"phase":s.v["phase"],"A":s.v["allocator_bytes"],
        "P":s.v["pool_reserved"],"H":s.h,"R":s.r,"Rpeak":s.rp,"U":s.u,
        "D":s.h-2*s.r,"Dpeak":s.h-2*s.rp})
}
fn band(samples: &[S], flags: &[bool]) -> Value {
    let mut windows = Vec::new();
    let mut start = None;
    for i in 0..=flags.len() {
        if i < flags.len() && flags[i] { start.get_or_insert(i); }
        else if let Some(a) = start.take() {
            let b = i-1;
            windows.push(json!({"samples":b-a+1,"first_us":samples[a].t,"last_us":samples[b].t,
                "span_us":samples[b].t-samples[a].t,"first_line":samples[a].line,"last_line":samples[b].line}));
        }
    }
    let longest = windows.iter().max_by_key(|w| w["span_us"].as_i64()).cloned();
    json!({"samples":flags.iter().filter(|&&x|x).count(),"episodes":windows.len(),"longest":longest,"windows":windows})
}
fn analyze(path: &Path, summary_path: &Path, expected: &str) -> Result<Value> {
    let name = path.file_name().ok_or("missing filename")?.to_str().ok_or("invalid filename")?;
    let input = fs::read_to_string(path)?;
    let mut raw = Vec::new();
    let mut outcome = None;
    let mut ended = false;
    for (line, text) in input.lines().enumerate() {
        if !text.starts_with('{') && !text.contains("\"kind\":") { continue; }
        let at = text.find('{').ok_or("JSON marker without object")?;
        let v: Value = serde_json::from_str(&text[at..])?;
        match v["kind"].as_str() {
            Some("query_result") => outcome = v["outcome"].as_str().map(str::to_owned),
            Some("memory_sample") => {
                if v["complete"] != true || ended { return Err("incomplete or after-end sample".into()); }
                match v["phase"].as_str() {
                    Some("baseline") if raw.is_empty() => (),
                    Some("sample") if !raw.is_empty() => (),
                    Some("end") if !raw.is_empty() => ended = true,
                    _ => return Err("invalid phase order".into()),
                }
                for key in ["elapsed_us","pool_reserved","allocator_bytes","allocator_error_bound","memory_current"] { n(&v,key)?; }
                raw.push((line+1,v));
            }
            _ => (),
        }
    }
    let killed = input.lines().any(|l| l == "Finished with result: oom-kill");
    if (expected == "kill" && (!killed || ended)) || (expected != "kill" && (!ended || outcome.as_deref()!=Some(expected))) {
        return Err("outcome/coverage mismatch".into());
    }
    let summaries: Vec<Value> = fs::read_to_string(summary_path)?.lines().map(serde_json::from_str).collect::<std::result::Result<_,_>>()?;
    let summary = summaries.iter().find(|v| v["file"].as_str().is_some_and(|p| p.ends_with(name))).ok_or("missing summary")?;
    let base = &raw.first().ok_or("no baseline")?.1;
    let (a0,p0,e0) = (n(base,"allocator_bytes")?,n(base,"pool_reserved")?,n(base,"allocator_error_bound")?);
    let baseline = base.clone();
    let mut samples = Vec::new();
    let mut rp = 0;
    let mut prev_t = 0;
    for (i,(line,v)) in raw.into_iter().enumerate() {
        let t=n(&v,"elapsed_us")?; let r=n(&v,"pool_reserved")?-p0;
        if t<prev_t || r<0 { return Err("time reversal or negative relative reservation".into()); }
        prev_t=t; rp=rp.max(r);
        let h=n(&v,"allocator_bytes")?-a0;
        let u=if i==0 {0} else {e0+n(&v,"allocator_error_bound")?};
        samples.push(S {line,v,t,h,r,rp,u});
    }
    let original_gap = samples.iter().map(|s| n(&s.v,"allocator_bytes").unwrap()-n(&s.v,"pool_reserved").unwrap()).max().ok_or("empty")?;
    let old_first=samples.iter().find(|s| n(&s.v,"allocator_bytes").unwrap()-n(&s.v,"pool_reserved").unwrap()==original_gap).unwrap();
    if summary["samples"]!=samples.len() || n(summary,"max_observed_allocator_minus_pool")?!=original_gap || summary["at_max_observed_gap"]!=old_first.v {
        return Err("does not reproduce committed summary".into());
    }
    let maximum = |peak: bool| {
        let residual=|s:&S|s.h-2*if peak{s.rp}else{s.r};
        let m=samples.iter().map(residual).max().unwrap();
        let ties:Vec<&S>=samples.iter().filter(|s|residual(s)==m).collect();
        json!({"value":m,"first":pack(ties[0]),"last":pack(ties[ties.len()-1]),"ties":ties.len()})
    };
    let positive:Vec<&S>=samples.iter().filter(|s|s.r>0).collect();
    let ratio = if let Some(maximum)=positive.iter().max_by(|a,b| ((a.h as i128)*(b.r as i128)).cmp(&((b.h as i128)*(a.r as i128)))) {
        let max=*maximum;
        let near2:Vec<bool>=samples.iter().map(|s|s.r>0 && 10*s.h>=19*s.r && 10*s.h<=21*s.r).collect();
        let nearmax:Vec<bool>=samples.iter().map(|s|s.r>0 && 20*(s.h as i128)*(max.r as i128)>=19*(max.h as i128)*(s.r as i128)).collect();
        let drops_after_near2=near2.iter().position(|&b|b).is_some_and(|i|samples[i+1..].iter().any(|s|s.r>0 && 2*s.h<3*s.r));
        json!({"max":max.h as f64/max.r as f64,"max_sample":pack(max),
            "first":positive[0].h as f64/positive[0].r as f64,"last":positive.last().unwrap().h as f64/positive.last().unwrap().r as f64,
            "near_two":band(&samples,&near2),"near_max":band(&samples,&nearmax),"later_below_1_5":drops_after_near2})
    } else { Value::Null };
    let clear:Vec<&S>=samples.iter().filter(|s|s.h-2*s.rp-C>s.u).collect();
    let zero:Vec<&S>=samples.iter().filter(|s|s.r==0 && s.h>s.u).collect();
    Ok(json!({"file":name,"expected":expected,"samples":samples.len(),"baseline":baseline,
        "max_D":maximum(false),"max_Dpeak":maximum(true),
        "c_low":samples.iter().map(|s|s.h-2*s.rp-s.u).max().unwrap(),
        "c_high":samples.iter().map(|s|s.h-2*s.rp+s.u).max().unwrap(),
        "fixed_c_clear_violations":clear.len(),"first_clear_violation":clear.first().map(|s|pack(s)),
        "fixed_c_undecided_excesses":samples.iter().filter(|s|s.h-2*s.rp>C && s.h-2*s.rp-C<=s.u).count(),
        "R_min":samples.iter().map(|s|s.r).min(),"R_max":rp,"last_sample":pack(samples.last().unwrap()),
        "Rzero_clear_count":zero.len(),"Rzero_clear":if killed{Value::Null}else{json!(zero.iter().map(|s|pack(s)).collect::<Vec<_>>())},
        "ratio":ratio,"partial":killed}))
}
fn main() -> ExitCode {
    let result=(|| -> Result<Vec<Value>> {
        let args:Vec<String>=std::env::args().collect();
        if args.len()!=3 {return Err("usage: relative-analysis REPO RAW_DIR".into());}
        let root=Path::new(&args[1]); let raw=Path::new(&args[2]); let mut out=Vec::new();
        for g in [1000,100000,1000000,16000000] {
            for r in 1..=if g==16000000{2}else{3} {
                out.push(analyze(&raw.join(format!("groups/groups-{g}-{r}.log")),&root.join("docs/evidence/group-count-runs.jsonl"),if g==16000000{"physical_refusal"}else{"correct"})?);
            }
        }
        out.push(analyze(&root.join("docs/evidence/group-count-rerun/rerun-report-input.log"),&root.join("docs/evidence/group-count-rerun/summary.jsonl"),"physical_refusal")?);
        for r in 1..=3 {
            out.push(analyze(&raw.join(format!("batch/run-16000000-{r}.log")),&root.join("docs/evidence/batch-runs.jsonl"),"kill")?);
            out.push(analyze(&raw.join(format!("original/final-probe-16000000-large-{r}.log")),&root.join("docs/evidence/gap-runs.jsonl"),"kill")?);
        }
        Ok(out)
    })();
    match result {
        Ok(rows)=>{for r in rows {println!("{r}");} ExitCode::SUCCESS},
        Err(e)=>{eprintln!("incomplete analysis: {e}");ExitCode::from(4)},
    }
}
```
