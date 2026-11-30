# Source-to-evidence procedure, version 2

Purpose: produce a conditional, reviewable operator datasheet.
A matching prediction does not itself establish a protection envelope.
The historical record is retained in the appendix. Stage 2 added no runs.

## Checklist and required outputs

1. [ ] **Pin the subject.** Record repository commit, lockfile, engine/toolchain,
   architecture, allocator, query, schema, null/filter/distinct behavior, row
   order, batch bound, partitions, output batching and spill setting.
   Read pinned source, not main. Produce a condition list and hashed source
   inventory. Separate assumptions from enforced constraints.
2. [ ] **Verify event visibility before freezing.** List what the permitted
   interface actually exposes, including zero effects and lifetime callbacks.
   Test delegation and make the check fail under a deliberate fault before
   restoring it. Produce the boundary contract and its limits.
   Stop for a decision if the requested observation is impossible there.
   Do not patch the engine or infer invisible events.
3. [ ] **Check the actual path without peeking.** Run only the authorized tiny
   query, with measurement disabled, to validate every result and inspect the
   plan. Infer private implementation types from the pinned factory and schema,
   not from plan text that does not print them. Produce plan and correctness
   evidence. Do not use tiny allocator values to fit formulas.
4. [ ] **Inventory ownership and reporting.** Name every table, value vector,
   byte/offset buffer, bitmap, per-row temporary and metadata class. For each,
   cite file, function and line; record owner, allocation/growth/free order,
   reported quantity and omitted bytes. Produce an inventory, not a fitted
   process-byte total. Keep unknown components named.
5. [ ] **Derive event intervals.** Trace startup, table growth, each vector
   growth, reservation updates, output, cancellation and destruction.
   Record capacities and the pinned growth implementation. Distinguish explicit
   old/new coexistence from a possible realloc transient. Produce formulas or
   justified ranges for each interval, including birth, handoff and teardown.
   Rank upper endpoints; do not add overlaps that cannot coexist in code.
6. [ ] **Write the predictability table.** Each requested quantity is exact,
   a justified range, or not predictable. Give conditions and source references.
   Label ranges wider than 2% of midpoint weak. Leave absolute process growth
   or physical-page timing unknown when source cannot derive them.
   If exact witness R is required and cannot be predicted, stop that case
   before execution. “Not predictable” is a result.
7. [ ] **Write the judgments and alternatives.** Record every inventory,
   capacity, observation, baseline and output-comparison choice. Give a
   reasonable numerical alternative when source supports one; otherwise
   explicitly say no numeric bound is available. Use the table below.
   Do not reuse an observed ratio, residual point or capacity pattern as source.
   For each whole-process comparison, prewrite what would rule out unrelated
   frees and a missed peak, or mark it as unable to contradict the prediction
   as described [below](#whole-process-counter-comparisons).
8. [ ] **Check capacity against every admission condition.** Record physical
   free memory, child/ancestor limits, pool limit and timeout. Read the current
   governor. For the present guard, account for observed charge, margin,
   outstanding promises **and the next request**. Include original-plus-copy
   setup and result coexistence. Identify unbounded omissions. Produce the
   arithmetic and actual environment, not only “fits in 4 GiB.”
   A capacity forecast does not authorize tuning after a failure.
9. [ ] **Freeze before measuring.** Before freezing, check the gate input
   declarations for every new source file in every task that uses it.
   Fix source derivation, predictability table,
   numbers/ranges, witness selector, checker, controls, ordered attempt
   schedule, limits, stop rules and acceptance. Commit and push. Record commit
   and content hashes separately. Do not edit frozen files afterwards.
   Build the same source natively on the measurement host and record its hash.
10. [ ] **Run exactly the frozen schedule.** Controls first; a failed control
    stops the stage. Record every attempt including refusal, kill, timeout or
    missing telemetry. No retries, replacement, tuning or selection changes.
    Mark partial traces as partial, never complete peaks. Record intended and
    observed release path separately from callback identity.
11. [ ] **Check each attempt independently.** Apply the frozen checker; preserve
    exit codes, warnings and raw channels. Reproduce analysis from saved data.
    Report counter intervals, sample coverage and exact versus assumed event
    correspondence. No averaging. Missing is unknown, never zero.
12. [ ] **Classify and preserve contradictions.** An exact R mismatch or direct
    capacity mismatch contradicts that prediction. Apply the frozen rule for
    [whole-process counter comparisons](#whole-process-counter-comparisons)
    separately from direct checks.
    A contradiction gets a separate post-hoc file naming the failed term or
    judgment and checking its prewritten alternative. Never repair the freeze.
    A false stated theorem, failed control or missing material decision stops
    the program. A non-control failed attempt remains evidence under its
    frozen continuation rules.
13. [ ] **Close the evidence boundary.** Produce the per-run report and
    datasheet. Label derived-and-tested, derived-only, measured-only and
    unknown quantities. Carry observation limits and untested paths. Record
    hypothetical overcharge using the frozen comparison, without reducing it.
    Update the plain-language report and program log. Do not redo a closed stage.

## Judgments exposed by the four shapes and Stage 1

| Judgment | Choice actually made | Alternative considered; consequence |
|---|---|---|
| Container inventory | Dynamic buffers represented by state reporting, with true table layout substituted; other objects named in X | Utf8 fixed box headers add 184 bytes at every primary. Both inventories fit the old tolerance. Neither bounds all X |
| Capacity policy | Pinned Rust growth rule and target layout | A future Vec implementation is outside the claim. For current realloc, retain in-place lower and moving upper endpoints; do not assume one |
| Event ranking | Rank named debt including conservative vector upper endpoints | Source event tables retain alternatives; unrelated process growth can change the sampled maximum |
| Sampling | First maximum H−R among ordinary samples before first recorded pool decrease; never select by predicted R | A missed last table overlap could select the preceding one; exact alternatives are in the frozen Utf8 derivation. No guarantee of 5 ms capture |
| Held-result comparison | Earlier secondary H minimum used logical result bytes; direct buffer capacity added in Stage 1 | Retained capacity can be much larger. Whole-process H is not an isolated output counter; stronger earlier capacity-floor tests were undecided |
| Residual | Reuse [0,857782] solely as a measured tolerance in historical growth acceptance | Source-only X has no numeric bound. The earlier roughly 200000 point is descriptive, not a prediction |
| Baseline/error | Subtract each run's baseline; add both recorded counter bounds | Assuming error cancellation narrows the interval without evidence; rejected |
| Pool peak window | Distinguish query-only Rpeak from setup-inclusive total peak | Original plus owned copies coexist; Utf8 extra terminal offsets make 2P0 wrong for setup |
| Governor capacity | Stage 1 includes outstanding promises and next grant | Earlier string preflight omitted this and three B16M attempts were refused. None of the four earlier written alternatives supplied the missing condition |
| Pool-event visibility | Accepted pool-effect boundary after explicit user decision | Literal every-free-call coverage is impossible without a different boundary. Zero-byte free is not observable; no engine patch allowed |
| Cancellation trigger | Suspend next input poll after exact successful growth target, then drop future | Wall-clock cancellation was rejected. StreamingTable changes the input node; plan must still show one Single aggregate |
| End of scope | Drop workload context/runtime/schema, leave observer alive | An external observer could see process exit, but not an in-process allocator reading after death |
| Physical settlement | 400 post-drop readings, 5 ms sleeps; first remaining ≥200 ms suffix in a 64 KiB band | Longer windows were not run. No matching suffix is right-censored, not “never settles” |

## Mandatory interpretation rules

H means **whole-process** allocator growth from baseline, not operator-only
memory. R means pool minus its baseline. An allocator counter tracks requested
live bytes; cgroup memory.current tracks physical charge. Neither is substituted
for the other. Sequential reads are not an atomic snapshot.
No empirical residual tolerance becomes contractual merely by repetition.

For pool-effect data, always state:
1. Nonzero free appears as shrink.
2. Zero-byte free is not observable, never inferred.
3. Caller identity is not observable.

Registration/unregistration are visible in the pinned interface and are recorded.
Unregistration does not prove that all buffers have gone. Label release paths
from experiment design/outcome, not from callbacks. A killed trace without an
outcome has no inferred completed release.

A source component can be exact while its net process-drop lower bound remains
undecided. Keep direct capacity equality, net allocator change and physical
charge as separate checks. No result after the observed window is invented.

## Whole-process counter comparisons

Decision of 2026-11-30, effective from the next freeze onward. Do not apply
this rule to any closed round.

A whole-process counter can show that a named-buffer prediction is consistent
with a measurement. It cannot show that those buffers existed. A prediction
below the counter uncertainty is always undecided. For other predictions:

- **Consistent:** Measured growth is at or above the prediction, allowing for
  counter uncertainty. Report measured growth minus the prediction and its
  uncertainty. Do not judge the excess or apply a residual allowance.
- **Contradicted:** Measured growth falls short by more than the counter
  uncertainty, and the witness and baseline rule out unrelated frees and
  a missed peak. Each prediction states in advance what would rule these out.
  If nothing can, freeze it as “cannot be contradicted by this counter”.
- **Undecided:** Everything else, including a shortfall beyond uncertainty
  when unrelated frees or a missed peak have not been ruled out.

Do not use “supported” for these counter comparisons. Direct checks such as
buffer identity, capacity and pool effects keep their own verdicts for exactly
what they observe.

## Stage 2 outcome

The four [datasheets](datasheets/) use this classification. COUNT has 21 historical
supported completed predictions, COUNT+SUM 12, fixed Utf8 12 and varying Utf8 nine:
54 total, with integer controls counted once. The three varying Utf8 16M
refusals remain partial and full-run undecided, not included in 54.
Stage 1 separately added 39 diagnostic attempts with different checks.
They are not 39 new growth-factor predictions.

The procedure can derive conditional named-container arithmetic and test selected
events. It has not established a whole-process residual contract, all-times
bound, reliable retirement event or physical-page return rule.
Those gaps are assumptions or unknowns for a later model, not hidden guarantees.

## Appendix A: original COUNT+SUM and Utf8 execution record

The record below is preserved from the prior procedure. Statements about what
was known then are historical; Stage 1's direct capacity evidence above is newer.

### Original procedure actually followed: source to tested prediction

The first section records COUNT plus SUM. The Utf8 extension follows below.
This is not a general recipe or an enforced contract. See the [frozen derivation](count-sum-derivation.md),
[frozen predictions](count-sum-prediction.md), and [results](count-sum-result.md).
Source references S1–S13 below are file/function/line citations in the derivation.

- [x] Read the existing harness, measurement boundary and pinned dependencies.
  Rechecked the reusable hash table, key vector and row-to-group index against
  DataFusion 55.2.0, Arrow 59.3.2 and hashbrown 0.17.1. Fifteen audited source
  files matched cached crate archives and the Linux build's source hashes.
- [x] Read SUM's state, reported size, update order and output conversion
  [S1, S2, S5]. Its Int64 value vector grows; its null tracker stays in the
  allocation-free `All` state for this unfiltered, non-null input. SQL's
  nullable result type alone does not imply an allocated validity bitmap.
- [x] Rechecked that key interning and the index vector are shared, not
  duplicated by the second accumulator [S3, S4]. COUNT updates before SUM.
- [x] Enumerated table, key, COUNT, SUM and index growth, including temporary
  old/new storage and the unreachable bitmap branch [S2–S9, S13].
  **Judgment:** used the pinned Rust growth implementation as a conditional
  capacity assumption, not a permanent promise of the Vec API. Vec realloc
  overlap received a range, not an invented exact value.
- [x] Derived the reported-size and named-container formulas independently.
  **Judgment:** inventoried the persistent state represented by the aggregate's
  size method, substituting the table's actual allocation layout. Expression
  temporaries, runtime, collector and plan metadata remain in whole-process X.
  Source does not bound all of X. The earlier residual was not a prediction.
- [x] Compared candidate growth events. The final table doubling has larger
  derived debt than each earlier vector event and the held output.
  **Judgment:** predicted that sampling would catch this overlap and that
  unrelated growth would not reverse its ordering. Neither follows from the
  source alone. Kept the old witness rule rather than choosing a sample by R.
- [x] Derived peak query reservation and three Int64 output value buffers
  [S1–S11]. **Judgment:** used the logical `24 * groups` output floor as the
  secondary whole-process H prediction, while recording the stronger retained
  capacity separately. Other process allocations can shrink, so H is not an
  isolated output-byte counter.
- [x] Added diagnostic-only query selection, SUM correctness validation and
  a successful-reservation-growth peak recorder. Admission, adapter, sampler,
  Lean and DataFusion stayed unchanged. Invalid query settings and wrong/null
  SUM outputs are rejected by tests; a refused request cannot inflate the peak.
  **Judgment:** distinguished the sampler's query-window peak from the whole
  pool peak, because fixture construction temporarily reserves original input
  and its copies before the sampling baseline.
- [x] Ran exactly one permitted tiny COUNT+SUM correctness check: 32 rows,
  seven groups, eight-row owned batches, sampling disabled. Checked every key,
  count and sum. Its plan had one Single hash aggregate and an outer column
  projection. This was not used as numerical memory evidence.
- [x] Froze the formulas, per-size numbers, acceptance intervals and schedule.
  **Judgment:** reused `[0, 857782]` only as a measured tolerance for X, with
  an explicit citation. Reused measurement properties, not an old ratio,
  residual point estimate or output bytes-per-group figure.
- [x] Committed and pushed both frozen documents and the checker in
  `cf06a1d96e637a37468e0d209469aaf50a8abbd5`, before any sampled COUNT+SUM
  execution or predicted-size COUNT+SUM query. Recorded their SHA-256 hashes.
  The eight-task gate passed and its receipt verified all 169 declared inputs
  against that exact commit. Rebuilt the diagnostic natively in Linux.
- [x] Ran three COUNT-only controls before the new shape. Each completed
  correctly with R=31,522,816 and its X interval wholly inside the frozen
  tolerance. Only then started the predeclared COUNT+SUM schedule.

- [x] Ran three COUNT+SUM attempts each at 1M, 2M, 8M and 16M groups, in that
  order. Every attempt completed correctly and supported the frozen primary
  prediction. No refusal, kill, timeout, tuning change or retry occurred.
- [x] Applied the fixed analysis separately to every closed raw trace.
  Reservation peak and held-result secondary predictions passed too; no
  later recorded gap exceeded the primary. Recorded the requested charge
  comparison without changing the factor to reduce its excess.
- [x] Preserved both frozen documents unchanged. No contradiction required
  a post-mortem. Reproduced the analyses from the raw logs and retained strict
  reporter warnings about sequential sampling and missed transients.
- [x] Checked that deliberate wrong-size labeling is contradicted and
  missing raw data is rejected with exit 4. These read-only checks executed
  no query and changed no evidence.

The results report records every attempt and its validation. A future
contradiction requires a separate post-hoc explanation, not a repaired
preregistration.

### Interpretation choices made before reporting

- **Judgment:** continued to use the first maximum H−R among ordinary samples
  before the first recorded pool decrease. Baseline and forced end are not
  eligible. The unchanged selector does not use the predicted reservation.
- **Judgment:** used the recorded baseline and witness counter error bounds
  additively. A crossing interval is undecided, not a pass. Sequential readings
  and missed short events remain limitations even when the counter test passes.
- **User-confirmed comparison:** the hypothetical charge is the newly derived
  leading factor `75/38` times peak baseline-subtracted reservation R. It is
  compared with peak whole-process allocator growth H. No tolerance or earlier
  residual is added to that factor. This records a cost, not a design choice.
- **Judgment:** compare X with the earlier approximate 200,000 bytes only
  after the runs, as requested. This difference is descriptive and is not an
  acceptance criterion or evidence of a physical difference within counter
  uncertainty.

These are places another reviewer could reasonably choose a different
inventory, observability prediction, output comparison or conservative range.
Changing any of them after seeing results would be a new experiment.

### Utf8 extension: what held and what changed

The [frozen Utf8 derivation](string-key-derivation.md) and
[predictability table](string-key-prediction.md) were committed and pushed
at `73f0ef039a95b02ad1711c28d2570e9b616f4162` before measured execution.
References S1–S12 in this section refer to that derivation's pinned citations.

What held:

- [x] Read pinned sources first. Kept memory sampling, baseline subtraction,
  recorded counter error bounds and the witness rule unchanged.
- [x] Used the old residual range only as an empirical tolerance. Did not reuse
  an observed ratio, residual point, key size per group or capacity pattern.
- [x] Enumerated growth events in code order, then compared their debt before
  selecting the predicted event. Kept the selected sample independent of R.
- [x] Wrote and pushed the arithmetic and judgment alternatives before runs.
  The nine-task gate passed and verified 177 declared inputs at the frozen
  commit. The diagnostic was rebuilt natively in Linux.

What had to change:

- [x] Started the storage inventory again. Plain Utf8 selects a byte map, not
  the primitive key store. It owns offsets, bytes and a per-batch hash vector
  in addition to the table, group indexes and COUNT state [S1–S4, S8, S9].
  The 16–32-byte keys do not use its eight-byte inline path [S3].
- [x] Re-derived the table entry and control layout. Found that the initial
  table allocation is omitted by its incremental size counter. Recorded the
  resulting 7,168-byte difference rather than fitting it from observations
  [S3–S6]. Checked the inferred 160-byte key-store layout with a tiny unit test.
- [x] Traced the byte and terminal-offset growth separately. Bytes and offsets
  are appended before table growth, unlike the relevant Int64 insertion order
  [S3]. The two key cases reach different byte capacities at the same group
  count. Replaced a fixed-width-key calculation with an exact length-sum formula.
- [x] Retained source ranges for in-place versus moving vector reallocations.
  Marked all listed nonzero ranges weak because they exceed 2% of midpoint.
  Ranked with their upper endpoints; did not shrink them to fit acceptance.
- [x] Wrote a numerical alternative for each main judgment: include another
  184 fixed header bytes; use either endpoint of each realloc range; select
  the preceding table overlap if sampling misses larger events; compare held
  memory with retained capacity rather than just logical output bytes.
- [x] Distinguished exact result-buffer capacity from whole-process H. Utf8
  output retains both bytes and offsets without shrinking [S11]. Logical
  content size and retained capacity differ substantially, especially in B.
- [x] Built and verified both data and offset buffers as owned copies. Their
  extra terminal offsets make the copied reservation differ from the original;
  `2 * baseline pool` is no longer the exact setup peak.
- [x] Ran only two permitted pre-push SQL checks: 48 rows/19 groups each,
  sampling disabled. They validated keys, all filler lengths and counts. Plans
  retained plain Utf8 and a Single aggregate; the private key-store type is a
  source inference from that schema, not a runtime type printed by the plan.

Steps source inspection could not complete:

- No exact source prediction for all process growth X, cgroup charge, or
  whole-process H with the result held. Those remain explicitly unknown;
  the container calculation is not an inventory of every process allocation.
- No source guarantee that a five-millisecond sampler catches a particular
  overlap. The exact-R prediction is conditional on the written event choice.
  A mismatching selected R is still a contradiction, not permission to reselect.
- No exact physical-overlap prediction for vector realloc. Keeping the range
  is the result of that step. It did not prevent ranking because the last map
  event exceeds even those upper endpoints.

What happened in the frozen schedule:

- [x] Three Int64 controls passed. A completed and supported its prediction
  in all twelve attempts. B did so in all nine attempts through 8M groups.
  Both reservation peaks and the logical held-result minimum matched in
  those 21 completed string attempts. Each attempt is reported separately.
- [x] All three B16M attempts were cooperatively refused after a matching
  witness. Preserved the supported prefix arithmetic and the **undecided
  full-run verdict** separately. No successful handoff or completed-query
  charge comparison exists for those attempts. No tuning or retry followed.
- [x] Replayed selection and analysis for all 27 attempts from saved files;
  results reproduced byte for byte. Strict reports covered each attempt's
  observed window, including the three refusals, without calling those windows
  successful completed queries.
- [x] Kept the stronger output-capacity alternative undecided for all 21
  completed string attempts: its threshold falls within the counter interval.
  The extra-184-byte inventory alternative also fits the tolerance, so the
  observations do not uniquely validate the chosen container boundary.
- [ ] The capacity preflight did **not** establish guard admission. It compared
  footprint plus margin with the cgroup limit and reservation peak with the
  pool limit, but omitted the guard's separate outstanding-promises deduction.
  This completeness judgment failed at B16M. The source-derived arithmetic
  itself was not repaired. The [post-hoc note](string-key-post-mortem.md) records
  the omitted condition and exact source locations. None of the four written
  main alternatives supplied that missing guard analysis.
- [ ] Successful B16M peak, output and full-run cost predictions could not be
  checked. The fixed limits and guard were left alone. The prefix-only cost
  must not be presented as reduced completed-query overhead.

The [Utf8 result report](string-key-result.md) records the scheduled attempts,
the per-run verdicts, any post-mortem and the cost comparison. This procedure
does not convert a matching sampled prediction into an enforced contract.
