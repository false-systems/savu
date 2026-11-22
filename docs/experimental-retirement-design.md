# Experimental query retirement: design before code

Status: the user approved the opaque ownership contract for Savu only.
The implementation is isolated in experiments/retained-query. Host integration
is deferred. Existing production admission and unsafe-code safeguards stay unchanged.
This design is retain-only. One query stays registered until all attributable
execution, result, cancellation and failure state has been destroyed.
Pool unregistration cannot discharge that obligation.

## Source facts

- Savu `crates/savu/src/admission.rs`, Admitted 19–38, explicitly warns that
  cloning an inner owner can outlive its reservation. Its shared `get` does
  not enforce a no-escape rule. Reusing it unchanged is insufficient here.
- Arrow array 59.3.2, `record_batch.rs`, RecordBatch 223–224 derives Clone;
  column/columns 625–638 expose ArrayRef owners. Borrowing a RecordBatch does
  not prevent a caller from cloning its arrays.
- Arrow buffer 59.3.2, `buffer/immutable.rs`, Buffer 70–71 derives Clone;
  slice 251 and slice_with_length 286 retain shared backing storage.
  from_custom_allocation 144–165 can attach a lifetime owner, but is unsafe
  and requires validity of the pointer for the given byte length.
- Savu `crates/savu/src/lib.rs`, line 23, denies unsafe code. This design
  does not relax that safeguard or patch Arrow/DataFusion.
- [Stage 1 cancellation evidence](teardown-result.md) observed full state at
  aggregate shrink and unregister. A callback is not evidence of zero holdings.

The host's collected, streaming and encoded response ownership paths were
also inspected read-only. Collected results expose cloneable Arrow batches;
encoded responses can outlive the initial result. Private host source and
identifiers are not copied into this document. Local audit references are
retained in the session handover, not published with this draft.

## Proposed opaque owner

The implementation uses Execution, ResultHandle, Failure and Cancelled as the
public opaque owners, and a private Lease for the shared query lifetime.

`QueryLease` represents the one live query and its fixed factor/s terms.
Only the trusted execution/ownership layer can clone it. It is not obtained
from MemoryPool registration or released by unregister.

`RunningQuery` owns the execution future, plan/provider/input state and a lease.
Each owning field is destroyed before its lease reference. A pending cancelled
future retains the lease until destruction finishes. Cancellation notification
alone does not retire it. Any task permitted by the validated physical path
must be joined or retain the same query lease; detached ownership is forbidden.

`QueryResultHandle` owns all result batches and a lease. Cloning the handle
clones one shared owner; it does not detach its batches. There is no Deref to
RecordBatch, ArrayRef, ArrayData or Buffer, no raw-batch getter, no into_inner
and no generic borrowed visitor that can clone an owner. Inspection exposes
only non-owning scalar views or bounded operations that cannot return an
Arrow owner. Scope those operations to the four result schemas.

The final owner drops batches before dropping its lease. A forgotten/leaked
owner keeps the query slot charged indefinitely; it must not make room for
another query. This is conservative refusal, not automatic reclamation.

Error and panic payloads that retain attributable state need the same ordered
ownership. Unwinding or logging an error cannot retire first. If safe cleanup
cannot establish destruction, retain the charge instead of guessing zero.

Only the final query lease can retire, after all trusted owners have run their
destruction. The ledger clears the whole charge once. It never uses a pool
callback, a low pool total or an approximate allocator reading as a substitute.
This lifetime argument must be tested; writing Drop alone is not proof.

## Encoded responses and the host boundary

A host response can survive its original Arrow batch. That future integration
still needs an ownership and coverage decision. The approved first version
offers only write_to on a caller-supplied sink. It lends plain formatted bytes,
not an Arrow owner. Allocations by the sink are the caller's and are explicitly
outside the query lease. The experiment writes to std::io::sink, which does
not retain output allocations. No HTTP or Flight integration is implemented.

Those response encodings have memory behavior beyond the four engine
datasheets. The first experiment must not silently extend the profile to
HTTP/Flight serialization. Supporting those host paths would require both
ownership wiring and an explicit bound or rejection before encoding.

The current host result interface permits extracting cloneable Arrow owners.
Replacing that access with the opaque contract is an API/ownership change.
Existing response-lifetime owners are useful integration points, but do not
make the query-wide lease appear automatically. Host integration is therefore
not claimed to be drop-in, and no host source will be edited without approval.

## Alternatives considered

| Alternative | Benefit | Problem / disposition |
|---|---|---|
| Retire on pool unregister | No result API change | Refuted by Stage 1; rejected |
| Wrapper exposing &RecordBatch, plus a no-clone convention | Familiar access; similar to existing Admitted | Safe Rust can escape an owner; does not enforce required lifetime; rejected |
| Opaque result/future owners with one shared query lease | Safe Rust, explicit retain semantics, testable destruction order | Approved for Savu only; host adoption deferred |
| Attach the lease to every Arrow allocation | Could preserve raw batch cloning while extending lifetime | Requires audited unsafe custom-allocation construction, exhaustive buffer ownership and extra wrapper overhead; not implemented; no safeguard relaxed |
| Keep charge forever after first query | Cannot retire too early | Prevents useful sequential operation; not a substitute for retirement |
| Savu-only closed experimental runner first | Can test the opaque design without host edits or new release dependencies | Does not establish compatibility with the current host API; a scope decision, not an unnoticed workaround |
| Copy-out with re-cover | Could give a recipient independent owned storage and accounting | Requires a second accountable consumer, allocation-before-copy coverage and the atomic re-cover rule; both second consumer and re-cover are deferred, not implemented |

Copying results does not eliminate the problem. The copied output also needs
an owner and charge, and changes the measured memory path. No copying workaround
is selected.

## Approval recorded and validation obligations

The user approved a Savu-only implementation, with no host changes. Eight
compile-fail cases prohibit raw owner access. A deliberate batch getter made
the API check fail. Drop-order tests check output-array destruction at retirement
and cancellation/error payload destruction while the lease is still live.
Moving the lease before result batches made the retirement test fail.

At retirement the diagnostic checks weak input/result array owners, reads the
allocator while the old kept charge is present, then clears the live charge.
A nonzero reservation or live watched array blocks retirement and keeps admission
closed. Weak references do not retain array buffers. Lease/watcher bookkeeping
itself remains administrative process memory at the reading, not result data.
The frozen report must not describe that counter as literally zero allocation.

The allocator's absolute after-drop value is not derivable from the engine
source. The measurement freeze will separate zero named result/state storage
from an empirical, baseline-relative process-counter prediction, with both
counter error bounds. No measurement has run during this implementation step.
