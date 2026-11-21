# Stage 1 pool-effect readings: progress and results

Status: **in progress; 33/39 scheduled attempts completed**.
The original stop is preserved in commit `7ad79f0`. Stage 1 is not closed.
Stages 2–4 have not started.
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
- Three controls and all 24 teardown attempts completed. Every control passed.
  All 24 direct output-capacity predictions matched. All six cancellations
  reached their exact triggers. Only boundary-capacity attempts remain pending.
  Frozen hashes remain unchanged.
  Freeze commit: `ee9ddecdabb9aab438225040a90ddad0be43e9e4`.
  Content hashes are in `evidence/program-stage1/frozen-files.sha256` and
  `program-log.md`. The original eight diagnostic tests became nine after the
  lifecycle test; all nine passed on Linux and the Mac.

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

The capacity-boundary doubling remains unmeasured here. The unfinished
configurations have no inferred results. Cancellation release readings show
large positive allocator growth while query reservation is zero; attribution
of named buffers and destruction order uses the pinned source.
The wrapper's fixed-pool parity test is not a proof that its own overhead
cannot change a real pressure guard's physical admission outcome.
Source does not predict absolute whole-process counters after drops.
The prepared derivation marks that uncertainty rather than inserting a fitted
residual. No conclusions about the proposed admission design follow yet.

## Accepted observation limits

The user accepted the governor's pool view as the measurement subject.
The instrument and output kind are now pool-effect readings. The limits are:

1. Nonzero free is reported as shrink, not separately identified as free.
2. Zero-byte free is **not observable**, never inferred.
3. Caller identity is **not observable**. Free, shrink, resize and drop can
   have identical visible effects.

DataFusion 55.2.0 `memory_pool/mod.rs` exposes register and unregister at
188–205. `MemoryConsumer::register` at 341–350 invokes the first callback.
`SharedRegistration::drop` at 363–367 invokes the second after the last shared
reservation handle disappears. Both callbacks record allocator count and
uncertainty. Unregistration is observable registered-consumer retirement, not
evidence that all its former buffers have been freed.

Each run names its intended release path in its configuration: completion or
cancellation. A failed run's outcome names error. Path attribution comes from
experiment design and outcome, not callback identity. A kill without an outcome
does not imply completed release. Datasheets using these readings must retain
these limits. No instrumentation was added inside DataFusion.

## Blocked (historical, resolved)

Stage 1a requests synchronous records of every grow, shrink, free and refused
request, including the call. The permitted pool-wrapper boundary cannot meet
that literally. DataFusion must not be patched. Treating all nonzero frees as
shrink and excluding zero frees is a narrower observation contract.

The program stopped for a human decision. The user accepted the explicitly
limited pool-effect trace. That decision resolves this block. The diagnostic,
checker and schedule were subsequently frozen and pushed as recorded above.
The decision was recognized late in preparation; that delay did not include
any sampled or predicted-size execution.

Predictions so far: three controls and 24 direct output capacities
**supported**; result-drop net lower bounds **undecided**; remaining cases
**not attempted**. No averaging or replacement is used.

Procedure change: verify that the permitted interface exposes the requested
events before freezing predictions or claiming complete call coverage.

Next stage clear: **Stage 1 may resume**. Freeze and push the accepted experiment
before its first control. Stage 2 still depends on Stage 1 closure.
