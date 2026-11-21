# Procedure actually followed: source to tested prediction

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

## Interpretation choices made before reporting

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

## Utf8 extension: what held and what changed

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
