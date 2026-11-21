# Savu admission-design program log

Start: draft PR #10, `6c29b301d23997558d14fb433578a561045e8ccb`.
The remote branch head was checked before work. No prior program log existed.
Existing reports are the authority for historical numbers. Closed stages must
not be repeated. This program ends at the human gate after Stage 4.

## Stage status

| Stage | Status | Commits / frozen hashes | Verdict | Open problems |
|---|---|---|---|---|
| 1: decision points, teardown, cancellation, capacity | Resumed: accepted pool-effect coverage; preparing freeze | Preparation `604fe44`, log `7ad79f0`; no frozen hashes yet | Large predictions not attempted | Freeze accepted coverage, then controls first |
| 2: datasheets and procedure | Not started | None | Not attempted | Depends on Stage 1 closure; include three visibility limits in datasheets and visibility check in procedure v2 |
| 3: new abstract model and present guard | Not started | None | Not attempted | Depends on Stage 2 closure; existing Lean files stay unchanged |
| 4: replay and design note | Not started | None | Not attempted | Depends on Stage 3 closure; ends at human decision |

## Stage 1 preparation

- Four permitted tiny correctness/plan checks passed: 48 rows, 19 groups,
  measurement disabled. No sampled or predicted-size query has run.
  No predictions are frozen yet.
- A separate diagnostic is planned. Historical frozen harnesses, derivations
  and checkers stay unchanged. Library admission, the pressure adapter and
  existing Lean files are outside the mutation scope.
- Source boundary: DataFusion 55.2.0 `MemoryPool` exposes `grow`, `try_grow`
  and `shrink`. A nonzero `MemoryReservation::free` calls `shrink`; a zero-byte
  free makes no pool call. The callback cannot identify whether its caller
  was `free`, resize, explicit shrink or drop. Records must label the actual
  pool effect, not invent that caller.
- A synchronous read of the existing counting allocator still has an
  unsettled-byte bound. Decision-point readings do not make that uncertainty
  vanish and are not atomic snapshots of pool, allocator and kernel charge.
- The proposed trace buffer is preallocated. Logging must not allocate or
  change the delegated result inside a pool callback. A parity test must state
  exactly what admission equivalence it exercises; no universal absence of
  physical observer effects is assumed.
- The existing pressure-guard rule must be included in the capacity check.
  Physical footprint fitting the cgroup and reservation fitting the inner
  pool were insufficient for the previous B16M attempts.

### Preparation validation

- Diagnostic lives in a new example binary, `program_probe`. Historical
  harnesses remain unchanged. `decision_trace` is diagnostic-only support.
- Eight diagnostic unit tests passed. The parity test failed under a deliberate
  one-byte delegation fault and passed after restoration. The initial sandbox
  build-lock failure was not a test execution; it was resolved through normal
  tool approval for the shared Cargo target.
- Three read-only checker tests passed, including rejection of missing values,
  duplicate baselines, broken event order and incorrect pool effects.
- Native Linux build and all four tiny checks passed. The repository's ten-task
  gate passed. No memory-series attempt is hidden inside that gate.
- Derivation: docs/teardown-derivation.md. Predictions and 39-attempt schedule:
  docs/teardown-prediction.md. Checker: docs/evidence/program-stage1/analyze.rs.
- Source cannot predict absolute process allocator counts after each drop.
  Named buffer sizes are separate exact predictions. Counter intervals and
  unknown metadata remain explicit. Physical settlement is a finite-window
  observation, not a promise that no later change occurs.
- Nonzero free effects are observable as shrink. Zero free and the caller's
  method identity are not visible at the MemoryPool boundary. This limitation
  blocks the literal instrumentation requirement. It must not be silently
  replaced with a pool-effect-only requirement.

## Historical stop: Stage 1a observation boundary (resolved below)

The source check establishes a mismatch with the requested instrument contract.
DataFusion 55.2.0 `memory_pool/mod.rs`, MemoryPool 188–228, has no free method.
MemoryReservation::free 393–398 calls pool.shrink only when the released size
is nonzero. A zero free has no observable pool event. Explicit shrink,
smaller resize and drop can produce the same callback as a nonzero free.

The current diagnostic records every actual pool effect, with synchronous
allocator readings. It cannot record every free invocation or identify its
caller. The user prohibited patching DataFusion. Accepting this narrower
observation contract needs a decision not supplied by the program prompt.
The source limitation had been noted during preparation, but preparation
continued before it was recognized as a stop condition. No experimental
control or large query ran during that preparation.

**Decision needed:** accept pool-effect records, with nonzero free labelled
shrink and zero free explicitly unobserved; or retain the literal every-call
requirement and specify an authorized instrumentation boundary that exposes it.
No alternative boundary was implemented. No DataFusion code was patched.

The derivation, schedule and checker are **unfrozen preparation**, not an
approved preregistration. No frozen file hashes exist for this stage.
The 39-attempt schedule is not authorized to start under this unresolved
interpretation. Stages 2–4 remain unstarted. The Stage 4 human gate was not reached.
See docs/teardown-result.md for the stop report. Resume from this blocked stage,
not from Stage 2. Do not rerun the already completed tiny checks without reason.

## Resumption decision

The user explicitly accepted pool-effect coverage. This resolves the prior
Stage 1a stop; the historical stop above is retained as history, not current
status. No sampled or predicted-size query preceded this decision.

- Rename the instrument and records to pool-effect readings.
- Record grow, shrink, refused requests, registration and unregistration.
  The pinned interface exposes both lifetime callbacks. Each record includes
  the allocator count and its uncertainty bound at that instant.
- Nonzero free is reported as shrink. Zero-byte free is **not observable**,
  never inferred. Callback caller identity is **not observable**.
- Attribute completion, error or cancellation from experiment design/outcome,
  not from the callback. Carry all three limits into the Stage 1 report and
  every datasheet using these records.
- Keep “verify event visibility before freezing” in the Stage 2 procedure.
- No instrumentation inside DataFusion. No existing production or Lean edits.

### Resumption validation before freeze

- Nine diagnostic unit tests passed on both native Linux and the Mac. The new
  lifecycle test observes register/unregister, waits for the final split handle,
  and checks that a zero free produces no reading.
- Three read-only checker tests passed. Complete runs must have matching
  registration/unregistration coverage and the intended release-path label.
- The four earlier tiny SQL checks were not repeated. No sampled query has run.
- Fresh capacity and allocator environment: evidence/program-stage1/resumption/.
  Native example SHA-256:
  `90243ccf2e4565f1a8e2452bf48ee7b6e70697e68507cd60df817886a5c3da6c`.

## Stop rules (still in force)

Stop the whole program on a failed control, a false stated proof obligation,
a missing material decision, or a blocked stage. Record the evidence and stop
reason here. Do not replace a failed attempt or edit frozen files. No work
beyond Stage 4 is authorized. Nothing is merged, deployed or posted upstream.
