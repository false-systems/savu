# Procedure actually followed: COUNT plus SUM

This is the record for the second query shape, not a general recipe or an
enforced contract. See the [frozen derivation](count-sum-derivation.md),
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
