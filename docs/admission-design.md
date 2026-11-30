# Admission design and experimental evidence

This note began at the Stage 4 human gate. The first retain-only variant is now
implemented in an isolated experiment; present admission remains unchanged.
Stage 6 implements and tests separate input accounting against frozen predictions.
**No OOM protection claim.** The historical proposal below is preserved.

## Separate input consumer: implementation and comparison

The user resolved the initial block by allowing the derived refusals in
prediction b. The construction and retain-only rule did not change.
The historical source-only finding below remains on record.

The isolated experiments/input-consumer package has a unified comparison mode
and a split mode. The original experiments/retained-query package is untouched.
The comparison checks its unified decisions against that original policy source.
Observation overhead is different and is not claimed identical.

The split ledger charges input as Pinput+196608 and query as
ceil(n*Pquery/d)+2097152. The first fixed part is a measured startup candidate,
not derived storage. Both parts are separate from the 67108864-byte margin.
Input grants remain the original and copied payload grants, including their
existing 1 MiB padding each. Input peak includes their overlap and never shrinks.
Query peak excludes input. Registration of each checks the total ledger.

One opaque session lease covers execution, owned input, failure, cancellation
and result handles. No public handle exposes Arrow owners. Input stays input
attributed; it is not moved to query. Both charges may conservatively remain
after input destruction. After watched owners and reservations are gone, the
watchers are cleared, input retires, then query retires. Each retirement reads
the allocator before removing that account's charge. Unregistration does not
retire either account. No host integration or early input retirement is added.

The [Stage 6 result](input-consumer-result.md) reports each attempt separately.
At 4 GiB, the unified varying-string runs complete at charge 4226360887 bytes.
Split refuses the derived 469762048-byte request. Its attained charge is
3299786953 bytes, not a completion charge. A full split path would need
4232786576 plus margin, exceeding 4 GiB by 4928144 bytes. The retained input
construction peak explains this outcome. The constructor was not changed.

At a 3 GiB ledger limit, both variants refuse 268435456 bytes. Their attained
charges are 2760218622 and 2766644312 respectively. The cgroup remains 4 GiB.
At the numeric capacity boundary, unified charges 578514125 in both cases.
Split charges 363577344 and 401046460. Its query charge alone rises by
37469116 bytes. These are tested ledger values, not physical-memory bounds.

The earlier first-variant cost figures remain unchanged. The per-run tables
compare each charge with its sampled whole-process allocator growth. Refused
and cancelled prefixes do not establish completed-query costs. Removing the
underived input factor is not presented as an optimization or a protection
guarantee. Retained overlap can make the full split ledger larger, not smaller.

The input fixed part remains a candidate. Its nominal startup readings fit.
The new baseline and reading counter bounds sum to 262144 bytes, larger than
the 196608-byte fixed part. Error-bounded startup coverage is therefore
undecided. No fixed part, margin or frozen checker was tuned after observation.

### Historical source-only block, resolved by the user's revised prediction b

The requested new rule uses two consumers in one ledger. Input has factor 1 and
an explicitly justified fixed part. The aggregate query keeps its datasheet
factor and measured 2097152-byte fixed part. Each registration checks the ledger.
Both keep their peaks until empty retirement. Input never moves into the query.

Reason for the change: the aggregate factor has no derivation for input bytes.
Removing that application is a correction to the accounting boundary, not a
claimed optimization. The first variant remains available and unchanged.

The [source audit](input-consumer-derivation.md) found a preimplementation block.
Original and copied input coexist at 896007748 named payload bytes for varying
Utf8 at 16M groups. A factor-1 input consumer must retain at least that charge.
At the aggregate's final reservation, its separate charge is 3334485068.
Adding the existing margin requires at least 4297601680 bytes, 2634384 above
4 GiB. Extra input metadata is excluded from this lower bound, not treated as zero.

This exceeds the first variant's total-with-margin by 4131929 bytes. A lowered
shared limit cannot give the requested first-refuses/second-completes outcome
without another choice about construction or retained-peak semantics.
No such choice is selected. The existing Lean model has no live-peak reduction.
No model, code, first-variant behavior or margin was changed to make it fit.

The first variant's recorded costs remain: 48.38% above sampled maximum H for
varying 16M, and 125.57%–126.27% across the individual capacity-boundary runs.
Earlier near-37% COUNT+SUM and other comparisons keep their original baselines.
At that historical stop, the second variant had no sampled cost and its
predictions were not frozen. The authorized continuation and actual comparisons
are now in [the result report](input-consumer-result.md).

## The proposed rule

The consumer is a query, including memory that survives its aggregate stream.
At registration it receives fixed terms n/d and s. Here n≥d>0. P is its largest
grant so far. Its charge is Q=ceil(nP/d)+s, rounded separately per consumer.
The ledger admits a change only if the sum of live charges plus margin M fits
limit L. Registration also checks this sum. Initially M≤L.

The real-memory hypothesis is h≤floor(nP/d)+s. Inactive consumers hold zero.
Unowned background charge is at most M. These are hypotheses about the chosen
account and ownership, not facts supplied by the ledger. Rounding never
undercharges nP/d and adds less than one byte per live consumer.

P never shrinks. A reservation shrink does not return query charge. A query
retires only when its holdings are zero. Unregistration is not that evidence.

Commitment does not move. A handoff either stays attributed to its giver,
or is re-covered atomically at the receiver's own terms. For x moved bytes:

    receiver P' = max(P, ceil(d * max(h + x - s, 0) / n))

If the giver becomes empty it retires; otherwise its P stays unchanged.
Check the final ledger after both changes. On refusal, change nothing and
retain giver attribution. The abstract model assumes authoritative holdings
for this operation. An adapter cannot implement that assumption by reading
an approximate process counter.

[Model report](contract-model-v2-report.md), new `recover-contract-spec/`:
authorization, conditional safety, same-state detection, exact retirement
charge, minimal receiver rise, and re-cover envelope preservation are proved.
The old byte-preserving transfer and its refutations remain recorded.

## Comparison with the present guard

Read from source: `crates/savu/src/pressure.rs`, unchanged from `27d09b9`,
`reserve_with` 177–195 and `observe_status` 198–221 use observed remaining
room minus margin minus outstanding promises, with saturating subtraction.
`grow` 285–298 bypasses the fallible decision; `try_grow` 308–323 delegates
zero requests and rolls back a provisional promise if its inner pool refuses.
`GrowthPermit::drop` 75–89 checks subtraction. The source checks validity and
age, not an exact same-state physical snapshot.

The Lean guard fragment proves a positive-request budget. Scaled safety
requires an extra coverage bridge between that budget and the new ledger.
It is not guaranteed by the present guard. One checked trace refuses safe work
that the ledger grants. Another accepts a request whose later allowed holdings
exceed the limit. Neither is a claim that a recorded query took that trace.

The guard observes physical room that a pure ledger does not observe.
However, charging both already-present memory and its outstanding promise
can refuse work that physically fits. The three B16M refusals are evidence of
that practical limitation, not proof of a counterfactual successful new-policy
run. See [string post-mortem](string-key-post-mortem.md).

## Replay evidence and its limits

[Per-trace tables](replay-result.md) cover 208 canonical measured attempts.
There are 39 complete pool-effect streams: 33 completions and six deliberately
cancelled paths. Both ledger benchmarks accept every recorded request in
these 39 streams. They use the unchanged 4 GiB limit, 64 MiB margin, fixed
input reservation and 3 GiB inner pool. No callback is treated as retirement.

The plain comparison releases current reservation. The proposed comparison
keeps the largest grant and applies the datasheet's leading factor. Its s=0
is an explicit **cost/coverage benchmark**, not an accepted contract value.
The remaining room for a separately justified s is reported per trace.

All 39 streams exceed that factor-only charge beyond counter bounds somewhere.
The largest point excess is 1,434,412 bytes before the first query grow in
varying Utf8 8M, attempt 3. Its baseline and reading bounds sum to 196,608
bytes. The counter interval is [1,237,804, 1,631,020]. The query reservation
is zero at that sample. This is whole-process growth, not isolated aggregate
debt. It refutes an all-times bound on that growth with s=0.
It does **not** refute the historical [0,857782] residual tolerance at its
specified last-table-growth witness. Startup is a different moment.
It also does not show that the full ledger plus its 64 MiB margin is exceeded.
Whether these bytes belong in query slack s or unowned background M requires
an ownership argument that the whole-process counter cannot supply.

Old traces lack complete call streams. The old logger prints only its first
eight growth calls and no releases (`admission_boundary.rs`, ObservedPool,
73–91). None of the pool-effect traces contains the guard's call-time kernel
observation. Exact numerical guard replay and its peak charge therefore stay
unknown. A complete counterfactual B16M execution is unknown. Missing records
were not filled from nearby samples or from predicted source sequences.

Every comparison uses H, whole-process allocator growth above its own baseline.
It is not the aggregate alone, nor cgroup charge. Baseline input promises are
kept in admission but removed from the H cost comparison. All measurements
are finite recorded readings. Cancelled, killed and refused paths are partial.

## Recorded cost, without optimization

These are independent observed peak comparisons, not simultaneous readings.
The peak charge can overstate the peak H while failing coverage earlier.
The following rows are individual Stage 1 attempts, not averages. The full
tables contain all attempts. Each uses upward-rounded factor charge without s.

| Completed trace | Peak charge, bytes | Recorded H maximum, bytes | Excess |
|---|---:|---:|---:|
| COUNT, 8M, r1 | 824466910 | 562300429 | 46.6239% |
| COUNT+SUM, 8M, r1 | 861065432 | 629411033 | 36.8049% |
| Fixed Utf8, 8M, r1 | 1598311184 | 1065682501 | 49.9801% |
| Varying Utf8, 8M, r1 | 1666317161 | 1199900229 | 38.8713% |
| COUNT, 1048577 groups, r1 | 140655548 | 70518270 | 99.4597% |

The COUNT boundary result is important. Increasing groups from 1048576 to
1048577 doubles output vector capacity, not the hash table. Retained output
was directly measured as 16,777,216 then 33,554,432 bytes. The factor benchmark
is not tuned to reduce the resulting overcharge.

The earlier 16M COUNT+SUM result reports 36.823304% excess before sub-byte
rounding. The historical COUNT comparison was about 47%. Those historical
costs remain unchanged; they do not replace the per-trace replay above.
The refused B16M attempts have no completed-run cost.

## What the adapter would need

- Identify the **physical** plan and kernel before work starts. SQL spelling
  alone is insufficient. Check exact versions, schema/nullability, aggregate
  implementation, insertion-order conditions, batch bounds, one partition,
  no spilling, architecture and every other datasheet condition.
- Bound input bytes before handing them to a consumer that can allocate.
  A row count alone does not bound Utf8 bytes. Input construction, copying,
  planning and registration need owners or explicit background coverage.
- Track query-wide peaks atomically across all its operators and concurrent
  instances. A single-stream fixture is not proof for parallel execution.
- Keep output and cancellation state owned by an accountable query until
  destruction. A result handle may carry that lifetime. The exact API is
  undecided. Pool unregister is explicitly insufficient: Stage 1 recorded
  full aggregate state still alive there.
- Implement re-cover only with trustworthy ownership/byte information and
  atomic final-ledger checking. Otherwise retain giver attribution.
- Establish an all-times s and background margin for the actual observed
  account. Allocator requested bytes and charged physical pages differ.
  Logical deallocation does not prove immediate physical page return.

No current sheet supplies every one of these conditions as an enforced,
contractual guarantee. A shape with no validated sheet cannot receive the
protected claim. A future opt-in mode must reject unsupported protected
admission, not silently label the current experimental guard as equivalent.

## Switching on, only after a decision

A future explicit opt-in selects a separate rule and its accepted profile.
Absent that option, current behavior remains unchanged. No option or runtime
policy is implemented here. The inner engine pool remains an independent
constraint. The human decision is about authorizing a bounded experimental
implementation and its next preregistered tests, not enabling production
protection or certifying the current datasheets.

## Tests that could refute the implementation or its profile

These are proposals for later freezes, not frozen experiments or permission
to run them now. A later protocol must specify exact bounds and selection.

1. At every grant and registration, the post-ledger sum plus margin must fit
   the limit. Race two requests against one remaining grant. At most one
   may pass. Match the Lean state transitions and rounding vectors.
2. Forward re-cover must refuse without changes. Reverse re-cover must grant
   with receiver rise two. Retain must keep the giver's charge. A callback
   with nonzero holdings must not retire the query.
3. For each supported path, recorded attributed holdings must fit its frozen
   kP+s envelope at birth, handoff and teardown. A clear excess refutes the
   profile even if the process finishes. Whole-process residuals require a
   separate, justified attribution or background bound.
4. Result capacity at 1048576/1048577 and cancellation state must stay charged
   until destruction. Counter or kernel uncertainty must stay explicit.
5. Unsupported shapes, changed versions, excess batch bytes, spilling and
   extra partitions must not silently enter the protected profile.
6. Only after authorization and a governor-aware capacity check, test the
   previously refused varying-string B16M case under the new rule and the
   single-batch adversary under an enforced byte bound. Freeze exact outcomes
   and full scheduled attempts first. Neither result is claimed by replay.

## What is not covered

There is no source proof of all-process residuals, physical background,
sampling completeness, approximate readings, allocator page retention or
multi-query interference. The model is not a Rust execution refinement.
The tested leading factors are not automatically valid all-times profiles.
No error-path teardown experiment was run. No new measurements were taken
for this note. Nothing is merged, published, deployed or posted upstream.

## Decision at the gate

### Observed

The per-trace replay reports all 208 attempts and preserves partial coverage.
All recorded requests pass both benchmarks in the 39 fully instrumented paths.
Factor-only coverage is contradicted for whole-process H in all 39.

### Proved or derived

Stage 3 proves the revised abstract contract with exact envelopes and rounded
charges. Stage 4 applies those charge formulas, without proving real profiles.
No new proof about DataFusion or physical memory is claimed.

### Unknown

Contractual s, physical background, exact guard replay, older full call
sequences, counterfactual continuation and runtime refinement remain unknown.

### Blocked

The human gate deliberately blocks implementation and new experiments.
No failed control or new core proof obligation blocks the completed analysis.

Predictions: no new measurement predictions; factor-only all-times H coverage
is contradicted, complete numerical guard replay is unknown. Historical frozen
verdicts are unchanged.

Procedure change: distinguish peak cost from pointwise coverage and mark
missing decision-time information before attempting replay.

Next stage: not authorized; it requires the decision below.

Authorize or decline a separate opt-in experimental implementation and its
next frozen tests, with unresolved slack, ownership and physical-account
conditions explicit and without a production protection claim.
