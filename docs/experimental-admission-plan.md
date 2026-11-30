# Opt-in experimental admission: implementation plan

Status: the point-6 ownership gate was approved for Savu-only implementation.
The isolated experiments/retained-query package implements the first version.
It is unpublished and is not a dependency of the existing Savu release build.
Host integration stays deferred. No measurement has preceded the freeze.
The separate [retirement design](experimental-retirement-design.md) explains
the required ownership contract and alternatives.

## Scope and unchanged default

Add a separate explicit experimental selection. Absence of that selection uses
the present guard unchanged. No protection claim. Never silently route an
unsupported experimental request through the present guard under the new name.
No DataFusion patch, re-cover, concurrent query execution, second consumer,
outside review, merge, publication or deployment.

Keep existing admission functions, pressure adapter and frozen harnesses
unchanged. Put the new decision state and tests in separate files. Put the
experiment in a new binary using the existing diagnostic support where its
semantics match. New files must be declared as gate inputs. No release
dependency or host-repository change is included in this preparation.

## Supported profiles

The four [datasheets](datasheets/) are the authority. Validate the actual
physical path and input, not a caller-supplied profile name or SQL spelling.

| Profile | Fixed factor | Principal shape |
|---|---:|---|
| Int64 COUNT | 67/30 | One non-null Int64 key, COUNT |
| Int64 COUNT+SUM | 75/38 | Same key, COUNT and SUM(key) |
| Fixed Utf8 COUNT | 127/56 | Plain non-null Utf8, zero-padded 16-byte decimal keys |
| Varying Utf8 COUNT | 143/72 | Same prefix, followed by g mod 17 filler bytes |

Reject differences in engine/dependency versions, architecture, key type,
nullability, aggregate kernel, ordering/data distribution, partitions, spill
settings, physical operators or batch conditions. The exact restrictions in
each sheet still apply. The cancellation experiment's gated input is a
specifically documented diagnostic path, not permission for arbitrary streams.
The two measured capacity-boundary sizes use the sheet's general capacity
formula, not the selected-size shortcut.

Use a controlled constructor for supported inputs and execution settings, plus
physical-plan validation before execution. Unknown nodes fail closed. A public
generic MemoryPool wrapper alone cannot certify these conditions. Unsupported
targets must refuse the experimental path, not silently relax its checks.

## Query accounting

The single live query owns its input, execution state and retained result.
All its engine reservations contribute to one current total C. Its peak grant
P is the largest successful C. Charge Q=ceil(nP/d)+s uses checked whole-number
arithmetic, not floating point. Query shrink changes C but never P or Q.
Input construction grants belong to this query too; they are not a separate
consumer or an unreported fixed subtraction from its charge.

Registration checks s+M≤L and takes the single-query slot. A second registration
refuses while any execution, result, cancellation or failure owner retains
the first query's lease. Two racing requests for the remaining room serialize
one check and one record. Failed inner-pool grants roll back exactly; they do
not raise P. Overflow and corrupted accounting fail closed.

Retain only. No commitment moves to another consumer. Pool unregister is an
observation, not retirement. Retirement follows the approved ownership design,
not a count of pool registrations or a reading of process memory.

The infallible MemoryPool::grow path must not create an unvalidated fallible
admission bypass. Before coding the adapter, enumerate its uses on all four
supported paths and define a conservative fail-closed response to an unexpected
path. No universal protection is claimed for an interface that can bypass the
new decision. This is an implementation review item, not an invented measured
fact. It cannot be silently omitted from the tests.

## Explicit measured candidate for s

Propose s=2097152 bytes (2 MiB) for each query. It must be explicit in the
configuration and evidence, not hidden in the factor or margin.

The existing [replay](replay-result.md) reports a largest factor-only excess
of 1434412 bytes at line 11 of the varying-string 8M third attempt. It occurs
before the first query reservation, when R is zero. The baseline allocator
was 449521423 bytes; that reading was 450955835. Their uncertainty bounds
sum to 196608 bytes. The upper endpoint is 1631020 bytes. Rounding that observed
endpoint upward to the next MiB gives 2097152.

This is measured whole-process growth under the old diagnostic, not a derived
operator bound, quantile, confidence guarantee or exhaustive startup inventory.
Using MiB rounding is an explicit judgment. The unrounded observed upper
endpoint, 1631020, is a reasonable smaller alternative but has no future
guarantee either. The new instrument/owner may introduce additional overhead.
The historical growth-witness tolerance [0,857782] is not reused as s.

Keep M separate. It covers a distinct background-account hypothesis, not a
convenient place to hide any profile excess. The future freeze must identify
the baseline, input grants and full query charge consistently. Earlier
post-input-baseline H figures cannot be compared with an input-inclusive P
without stating that difference. Absolute process bytes are not isolated
query holdings. Record the total counter and baseline as well as the comparison.

Refutation: under the frozen comparison boundary, a pool-effect reading above
the query charge contradicts the tested profile even if the query completes.
Record the point value and counter interval separately. The user's stricter
point-reading acceptance rule must not be changed to rescue an excess that
falls inside uncertainty. A new startup excess over the configured s, while
the applicable P is zero, also refutes the candidate. No post-run tuning.

## Byte bound before engine handoff

Validate owned backing-buffer bytes, not only logical row length. A short
slice of a large allocation must not evade the bound. Validate data type,
offset/value storage, null state, sharing and per-batch ownership before
registration with a provider or stream delivery to the engine.

Enforce both the sheet's row condition and an explicit byte limit derived from
its allowed input layout. The single large batch is refused before engine
handoff; this version must not silently split or shrink it to fit. Batch bytes
do not include only string characters: offsets and any validity buffers count.
Input construction is not made physically safe by a later handoff check.

## Test plan after retirement approval

1. Mirror the Lean initialization, registration, grant/refusal, monotone peak,
   retain and retirement transitions. Include exact rational rounding vectors
   and overflow cases. No re-cover implementation.
2. Race two requests against room for one grant using a barrier, not sleeps.
   Exactly one succeeds. Race two query registrations; exactly one succeeds.
3. Verify refusal leaves state unchanged, inner refusal rolls back, shrink and
   unregister do not lower charge, and the last result clone keeps admission
   closed. Exercise cancellation, error, unwind and deliberately retained owners.
4. Show buffer destruction precedes retirement using drop probes. Add compile-
   fail/API checks for raw owner escape. Do not rely only on total refcounts.
5. Reject every unsupported condition and byte-bound bypass. Check the default
   guard's decisions remain unchanged. Deliberately break meaningful checks
   once, restore them, and preserve the failure evidence.
6. Build and test the actual Linux binary in linux-dev. Before the freeze,
   only tiny correctness/plan checks may execute the new mode with sampling off.

## Frozen schedule preparation, not yet a freeze

After implementation checks pass, derive and commit predictions and checker
before any sampled run. Record their hashes and push them. Proposed schedule:
three present-guard Int64 1M controls, then three attempts each for varying Utf8
16M, oversized single-batch refusal, COUNT at 1048576, COUNT at 1048577, and
COUNT cancellation at 8M. No retries or tuning. A failed control stops the stage.

Each prediction must state the admission outcome, exact or explicitly bounded
peak charge, and whether any recorded pool-effect reading is allowed above it.
Compute limits from input-inclusive peak grants, s and M, the inner pool,
setup coexistence, held results and the new governor's rule. Check actual
available host/VM memory first. Do not assume the old 4 GiB setting admits
the new accounting. Record limits and timeout before the freeze.

Report each run separately. Kills and refusals are partial traces. A profile
excess is a negative result, not permission to raise s or adjust a factor.
Stop after the scheduled report. No concurrency feature, re-cover, second
consumer or outside review follows.

## Implementation boundary after approval

The user approved the opaque handles, fixed s=2 MiB, retain-only lifetime and
caller-owned sink boundary. Public access is limited to scalar metadata,
complete value validation and sink writing. No engine/schema/Arrow object is
returned. The default Savu library and guard have no reference to this package.
An explicit --experimental command is required to run its measurement binary.

The fixture runner constructs only the named data/order and hardcoded queries.
It does not accept arbitrary SQL, providers or Arrow batches. Runtime settings
and the physical path are checked; unmatched shapes are not routed to the guard.
Compiler/dependency versions are checked at build and unsupported builds refuse
the experimental path. The frozen lockfile remains the dependency authority.

The private pool supports the fallible growth used by the pinned paths.
Unexpected infallible growth panics and becomes an opaque retained failure;
it is not silently granted. This is not a general-purpose MemoryPool adapter
that promises arbitrary infallible growth. No supported-path infallible call
was found in the inspected Single aggregate code. A recorded such call would
be an unsupported-path failure, not a successful admission.

Eight API compile-fail tests and deliberate API/drop-order/one-byte faults
exercise the principal obligations. Ordinary tests execute only tiny unsampled
fixtures before the measurement freeze. No host edit is authorized or made.
