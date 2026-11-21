# Experimental query retirement: design before code

Status: proposed, awaiting the ownership-interface decision. No new code.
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

Names below describe the design, not existing APIs.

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

A result converted to JSON or Flight bytes can survive its original Arrow
batch. Retain attribution with the same query. A response owner must keep the
same lease through delivery and every shared response clone, with bytes
destroyed before the lease. There is no second consumer and no re-cover.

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
| Opaque result/future owners with one shared query lease | Safe Rust, explicit retain semantics, testable destruction order | Changes host-facing result ownership; proposed, approval required |
| Attach the lease to every Arrow allocation | Could preserve raw batch cloning while extending lifetime | Requires audited unsafe custom-allocation construction, exhaustive buffer ownership and extra wrapper overhead; not implemented; no safeguard relaxed |
| Keep charge forever after first query | Cannot retire too early | Prevents useful sequential operation; not a substitute for retirement |
| Savu-only closed experimental runner first | Can test the opaque design without host edits or new release dependencies | Does not establish compatibility with the current host API; a scope decision, not an unnoticed workaround |

Copying results does not eliminate the problem. The copied output also needs
an owner and charge, and changes the measured memory path. No copying workaround
is selected.

## Approval required

Approve or revise the opaque result/future ownership contract. A concrete
bounded continuation is to implement and test it in Savu only, with host
integration explicitly deferred. That leaves the host's current behavior and
API unchanged now, but does not promise compatibility when integration is
eventually attempted. No host changes are included in that continuation.

This is the user's point-6 approval gate, not a new repository-imposed approval
step. Implementation, freeze and measured controls remain unstarted.
