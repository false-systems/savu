# Stage 1 stop report

Status: **blocked before preregistration and sampled execution**.
Stage 1 is not closed. Stages 2–4 have not started.
The later implementation stages remain unauthorized.

## Observed

- Eight diagnostic unit tests passed. A deliberate one-byte delegation fault
  made the parity test fail; correct delegation was restored and retested.
- Three read-only checker tests passed. Missing values, duplicate baselines,
  changed pool effects and broken event order are rejected.
- Four tiny Linux correctness checks passed: one per known shape, 48 rows,
  19 groups, sampling disabled. Each plan contains one Single aggregate.
- The required local gate passed ten tasks. Native Linux compilation passed.
  The gate did not run this memory series. Its pre-existing named OOM test
  remains ignored in the ordinary gate, with its explicit isolated-run reason.
- No experimental controls, large measurements, cancellations or capacity
  attempts ran. No frozen derivation/prediction/checker hashes exist yet.

Evidence is under [preparation](evidence/program-stage1/preparation).
The source and proposed schedule are in [the derivation](teardown-derivation.md)
and [unfrozen predictions](teardown-prediction.md).

## Proved or derived

Read from pinned DataFusion 55.2.0
[`memory_pool/mod.rs`](https://docs.rs/crate/datafusion-execution/55.2.0/source/src/memory_pool/mod.rs):

| Source | What is visible to a pool wrapper |
|---|---|
| MemoryPool, 188–228 | grow, try_grow and shrink callbacks; no free callback |
| MemoryReservation::free, 393–398 | Swaps its own size to zero; calls pool.shrink only for nonzero size |
| MemoryReservation::shrink, 403–416 | Decreases local size, then calls the same pool.shrink |
| MemoryReservation::resize/try_resize, 445–460 | A smaller value delegates to shrink/try_shrink |
| MemoryReservation::drop, 518–521 | Calls free, with the same zero/nonzero distinction |

Therefore, a wrapper can record the nonzero free **effect**, but cannot identify
every free **call**. The smallest invisible example is freeing an already-empty
reservation: state stays unchanged and the wrapper is never called. A nonzero
free and an explicit shrink of all reserved bytes can have identical visible
arguments and totals. Neither is a missing sample; the interface has no event.

This is a source-derived instrumentation limitation, not a failed safety theorem.
No new Lean theorem was attempted. The prepared buffer-capacity arithmetic has
not been tested by the Stage 1 large-run schedule.

## Unknown

Teardown counter drops, cancellation release-time debt, cgroup fall and
settlement, and the capacity-boundary doubling remain unmeasured here.
The wrapper's fixed-pool parity test is not a proof that its own overhead
cannot change a real pressure guard's physical admission outcome.
Source does not predict absolute whole-process counters after drops.
The prepared derivation marks that uncertainty rather than inserting a fitted
residual. No conclusions about the proposed admission design follow yet.

## Blocked

Stage 1a requests synchronous records of every grow, shrink, free and refused
request, including the call. The permitted pool-wrapper boundary cannot meet
that literally. DataFusion must not be patched. Treating all nonzero frees as
shrink and excluding zero frees is a narrower observation contract.

The program stops for the required human decision. Accept that explicitly
limited pool-effect trace, or retain every-call recording and authorize a
boundary that can expose it. No such authorization is inferred. The diagnostic,
checker and schedule are retained as tested preparation, not frozen artifacts.
The decision was recognized late in preparation; that delay did not include
any sampled or predicted-size execution.

Predictions: all large-run predictions **not attempted**; tiny correctness checks passed.

Procedure change: verify that the permitted interface exposes the requested
events before freezing predictions or claiming complete call coverage.

Next stage clear: **no**. Resolve Stage 1a's observation boundary, then freeze
and push the accepted experiment before its first control. Do not skip Stage 1.
