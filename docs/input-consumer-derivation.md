# Input-consumer derivation: retained construction and two accounts

Status: prospective derivation, frozen with the prediction/checker before runs.
The initial source-only stop below is historical. The user removed the requested
admission split, not the retained-peak rule. Whole-process residuals still have
no source-derived bound.
PR #11, branch experimental-input-consumer, starts at a813df4.
The first variant, frozen evidence and existing Lean files are unchanged.

## Boundary and source index

A consumer is the owner named in the accounting ledger. A grant is permission
to hold bytes. A retained peak is the largest grant; it does not fall before
that consumer retires with no holdings. Input remains input-owned throughout.

The following references are to the inherited source at a813df4.

| Ref | File, function, lines | Read from source |
|---|---|---|
| I | experiments/retained-query/src/lib.rs, workload, 480–588 | Original input and owned copies are built separately. The original is dropped only after every copy and its validation exist. |
| H | Same, workload, 589–642; GatedInput::execute, 442–454 | Provider/stream clones input owners. The normal path drops table/context, copies and schema after collection. |
| A | crates/savu/src/admission.rs, admit, 90–130; Admitted, 19–32 | Registration precedes try_grow. The factory is invoked after a successful grant. The value drops before its reservation. |
| S | crates/savu/examples/support/string_keys.rs, Case::key/value_bytes/original, 33–75; owned_batches, 91–118 | Plain Utf8 uses value bytes and i32 offsets, no null buffer. Copies get independent buffers. |
| V | Same, verify_owned, 121–173 | Copy capacities must equal logical byte lengths. A temporary ranges vector has capacity 2 times the number of batches. |
| L | recover-contract-spec/ReCoverContract/Model.lean, Account/Policy/charge/Step, 5–34, 45–85 | Per-consumer factors and fixed parts; checked registration and grant; no ordinary peak reduction; retirement requires held=0. |
| R | recover-contract-spec/ReCoverContract/Arithmetic.lean, Terms/capacity/rounded, 36–44 | Factor 1 gives both capacity and charge P+s. |
| D | docs/datasheets/utf8-varying-count.md, source index and arithmetic, 39–67 | Pinned DataFusion 55.2.0, Arrow 59.3.2, Rust 1.97.1 source arithmetic: Rmax=100b+124064; factor=143/72. |

The engine sites behind D are physical-plan aggregates/aggregate_hash_table/
common.rs, aggregate_batch_inner 188–213 and memory_size 271–287;
single_stream.rs, reservation_size_for_table 393–407 and handle_reading_input
438–479. The existing pinned derivations remain the source authority.
No engine files were changed. No new runtime observation is claimed.

## Input data buffers

N=16000000 rows. T=ceil(N/8192)=1954 batches.
For varying strings define D(g)=16g+136*floor(g/17)+r*(r−1)/2, r=g mod 17,
and V=floor(N/G)*D(G)+D(N mod G). At G=16000000, V=383999964.

The values below are **derived named-buffer bytes**, not complete process or
input-consumer charges. The overlapping total is also a lower bound that remains
valid if an allocation has more capacity than its logical length.

| Shape | Original data buffers | All owned-copy data buffers | Original plus copies | Kind |
|---|---:|---:|---:|---|
| Int64 COUNT | 8N=128000000 | 8N=128000000 | 256000000 | Derived payload; no offsets/null buffer |
| Int64 COUNT+SUM | 8N=128000000 | 8N=128000000 | 256000000 | Derived; SUM does not change input |
| Fixed Utf8 COUNT | 16N+4(N+1)=320000004 | 16N+4(N+T)=320007816 | 640007820 | Derived values and offsets; no null buffer |
| Varying Utf8 COUNT, G=16000000 | V+4(N+1)=447999968 | V+4(N+T)=448007780 | 896007748 | Derived values and offsets; no null buffer |

Read from source: S reserves the entire original value and offset vectors before
filling them. It moves them into Arrow arrays. Each copy owns its offset and
value vectors. V explicitly rejects an oversized copy buffer. The Int64 path
collects values and then makes fresh per-batch to_vec copies (I, 533–578).
No aggregate SUM storage belongs in these input totals.

Original and copies coexist until workload reaches drop(input), after the
copy factory and check_batch loop (I, 551–587). This interval includes the
completed copies, not just a partially filled batch. During aggregation the
copied input remains held by the copied-batch owner and provider (H).
A lower remaining physical holding does not lower a retained peak.

### Inventory not yet fully bounded

Schema/field/name allocations, Arc headers, Arrow Buffer owner headers,
RecordBatch column vectors, the outer batch vector and its growth, weak-owner
tracking, registration metadata and provider/stream clones are not zero.
Their complete capacities and overlapping totals were not established before
the stop. No total input bound or numerical input fixed part is selected.

The Utf8 ownership checker alone has a temporary Vec<(usize,usize)> with
2T elements of capacity (V, 134–160). On the stipulated 64-bit target its
requested element storage is 32T=62528 bytes, derived, in addition to payload.
Case::key uses a 32-byte stack array (S, 34–43); that is not a separate heap buffer.
These facts do not complete the metadata inventory or bound physical charge.

## Grant ordering and classification

Read from source: the two payload factories run only after successful grants
(A, 121–127). The original grant and copy grant each include an existing
1048576-byte allowance (I, 528–551). That allowance is not a derived exact
overhead measurement.

However, the schema is constructed before either input grant (I, 510–518).
MemoryConsumer creation/registration occurs before try_grow (A, 121–124).
The admit documentation explicitly identifies unreserved registration and
error/panic overhead (A, 90–101). If those bytes belong to the input consumer,
the full input path cannot be called step-zero cooperative merely because
its bulk payload factory is grant-first. A positive step or earlier covering
grant is required. Its numeric bound is unknown in this stopped stage.
No new input class was tested. The first variant's query-wide 2 MiB candidate
is not silently reassigned as an established input-specific bound.

## Existing model and the blocking arithmetic

Read from source: L supports n=2 with independent terms. Registration checks
the full ledger. Retaining input attribution needs no re-cover transition.
For a current reservation increase, only the amount by which the old peak is
exceeded needs a model grant. Shrink leaves the peak unchanged. This is a
source-level correspondence, not a new Rust refinement proof.

Read from source: the input cannot retire when the original is dropped, because
the copied input is still held. L has no transition that reduces this still-live
consumer's peak. It has no partial retirement of the original buffer within one
input consumer. Adding such a rule would change the stated contract.

**Derived lower bound:** let sI be any nonnegative input fixed part.
At the construction overlap, factor-1 coverage requires:

    Pinput + sI >= 896007748

Retain-only keeps that charge while the copied input remains alive.
At the stipulated final aggregate reservation:

    Pquery = 100*16777216 + 124064 = 1677845664
    Qquery = ceil(143*Pquery/72) + 2097152 = 3334485068
    Qinput + Qquery + 67108864 >= 4297601680
    4297601680 - 4294967296 = 2634384

This already excludes all additional metadata. Choosing sI differently cannot
make the required factor-1 charge lower than the payload it must cover.
Keeping the existing two padded input grants instead gives Pinput=898104900
and total-with-margin=4299698832+sI, exceeding 4 GiB by 4731536+sI.

For comparison, the unchanged first variant's frozen total-with-margin is
4293469751, leaving 1497545 bytes. Its exact formula is recorded in
docs/experimental-admission-prediction.md, 33–46, and measured in the
first-variant report. The new lower bound is 4131929 bytes larger.
With a common margin, that difference does not depend on the margin's value.

Consequently, no lowered shared ledger limit can make the first variant refuse
for ledger capacity while this retained-peak second variant completes the same
unchanged construction/path. Prediction (b)'s required split is incompatible
with these conditions. At the stipulated 4 GiB, even the lower bound refuses.

**Historical stop:** a decision was needed about the retained input construction peak.
Changing construction, lifetime semantics, ownership attribution or the model
to obtain the desired split would be a further choice, not a proved consequence
of removing the aggregate factor. No such change has been made or selected.

## Event visibility: preliminary source facts, not a completed gate

The first variant's experimental_pool_effect format records a combined peak and
charge but no consumer identity (experiments/retained-query/src/policy.rs,
Governor::record, 125–148). Its old records cannot distinguish the proposed
two ledger consumers.

This is not an engine-interface impossibility. The existing Stage 1 instrument
records consumer IDs and names. PoolEffectPool register/unregister/grow/
try_grow/shrink pass consumer identity to Trace::push
(crates/savu/examples/support/pool_effect_readings.rs, 184–248).
Mapping those engine IDs to the proposed input/query ledger owners, preserving
the first variant and synchronizing both charges with sampler readings has not
been implemented or verified. The stage stopped at the capacity/model conflict.
No missing identity was inferred from event order, and no frozen instrument changed.

## Resumption decision and implementation boundary

The user retained the rule and revised prediction b to permit derived refusals.
The incompatibility above remains a negative result. It no longer blocks the
comparison. Original construction, padded grants and retained peaks stay intact.

Before implementation, the ownership choice is conservative retain-only. One
opaque session lease keeps both accounts alive through execution, failure,
cancellation and all result clones. Input stays attributed to the input account.
Both accounts may outlive the physical input. After all watched array owners and
reservations are gone, the input account retires first, then the query account.
Neither pool unregistration nor completion alone retires either account.
The alternative is earlier input retirement through separate owner tracking;
that additional mechanism is not selected for this first two-account comparison.

The new package is unpublished and separate from experiments/retained-query.
The old implementation remains unchanged. A comparison mode reproduces its
single-account decisions, checked against the original policy source by tests.
The comparison permits the explicitly frozen lower ledger limit; that is a
diagnostic configuration, not a change to the original public runner's profile.

For the split mode, registration creates the input account before schema or
payload construction. Query registration occurs after the original is dropped,
before runtime, provider or plan construction. Each reservation callback carries
the engine consumer ID plus an explicit input/query role. MemoryPool exposes
consumer arguments on registration/unregistration and reservation.consumer() on
growth/shrink (DataFusion 55.2.0 memory_pool/mod.rs, MemoryPool, 188–228).
The identity-capable Stage 1 wrapper demonstrates the available boundary.
The new wrapper must test this mapping before a freeze. Zero-byte free remains
not observable; callback method attribution remains unavailable; allocator and
kernel readings are not one atomic observation.

The proposed input fixed part is 196608 bytes, **a measured candidate**, not a
source-derived bound. The historical varying-16M-r1 trace has allocator 0 at
baseline and before the first payload grant, with counter bounds 65536 and
131072 respectively (experimental-admission/varying-16000000-r1/stdout.log,
records Baseline, QueryRegister, Register and first TryGrow). Their sum is
196608. This candidate covers a startup interval, not an established universal
metadata bound. The existing 1 MiB padding on each payload grant is retained,
not reclassified as derived storage. Query s remains separately 2097152 bytes.
Any clearly above-charge input-only reading refutes this candidate. An interval
crossing the boundary is undecided. This is a positive-step input hypothesis,
not a claim that all input allocations are cooperative.

The model mapping uses two fresh accounts (ReCoverContract/Model.lean, Step,
72–85). A reservation increase grants only max(new current − old peak, 0).
Shrink retains the peak. Registration checks the summed rounded charges and
margin. Retirement requires zero holdings; watched-array checks are an executable
ownership check, not a proof of all heap holdings. No new model transition or
unconditional safety hypothesis is asserted.

## Extended input container inventory

This inventory distinguishes requested storage from libc's private bookkeeping.
It uses the pinned 64-bit target. Let T=1954, A=sizeof(the Arrow array type),
F=sizeof(Field), and Z=sizeof(Schema). The sizeof terms are compiler layout
parameters, not numbers borrowed from a prior process trace. The original and
copy payload formulas above are unchanged.

| Container | Capacity / requested bytes | Lifetime and source |
|---|---|---|
| Original numeric values | N i64 = 8N bytes | Trusted-length range/map collection; moved, not copied, into PrimitiveArray. arrow-array 59.3.2 primitive_array.rs, def_numeric_from_vec 1534–1542; arrow-buffer mutable.rs, From<Vec>, 879–897 |
| Original string values and offsets | V u8 and N+1 i32 | Explicit with_capacity; filled without growth. string_keys.rs, Case::original 61–75 |
| Copy numeric values | Each batch's row count i64 | Slice to_vec copies once. retained-query/lib.rs, workload 571–578 |
| Copy string values and offsets | Each value slice length u8; rows+1 i32 | Slice copy and trusted-length offset iterator. string_keys.rs, owned_batches 96–116; capacity equality checked at 145–151 |
| Null buffers | Zero | Both constructors pass None. primitive_array.rs 1538–1541; string_keys.rs 109–113 |
| Arrow payload owner | One Arc<Bytes> per data buffer; 56 requested bytes on this layout | Bytes has pointer, length, three-word Deallocation; Arc adds two counters. arrow-buffer bytes.rs 53–66; alloc/mod.rs 36–43, 64–68; immutable.rs 71–85, from_vec 128–132; Rust alloc/sync.rs ArcInner and Arc::new |
| Array object | A+16 per array | One Arc::new per original/batch; no copied payload on Arc clone. retained-query/lib.rs workload 532–540, 571–578; string_keys.rs 109–113 |
| RecordBatch columns | One fat Arc pointer = 16 bytes per original/batch | The vec literal owns one column. RecordBatch stores that vector, schema reference and row count. arrow-array record_batch.rs 223–232 |
| Outer owned-batch vector | 2048 RecordBatch slots; sizeof(RecordBatch)=40, hence 81920 bytes | Result collection has a zero lower size hint. It starts at four slots and doubles. Rust 1.97.1 core/iter/adapters/mod.rs GenericShunt 170–186; alloc/vec/spec_from_iter_nested.rs 14–45; alloc/raw_vec/mod.rs grow_amortized 502–532. A moving final realloc may transiently retain the previous 40960 bytes. |
| String copy validation ranges | 2T pairs of usize = 62528 bytes | Exists after all copies exist, then drops before the copy factory returns. string_keys.rs verify_owned 134–173. sort_unstable does not allocate heap scratch. |
| Schema and field | Schema Arc: Z+16; one Field Arc: F+16; Fields Arc slice: 24; field name: 3 bytes | Shared, not duplicated per batch. Empty metadata maps have no entries. arrow-schema schema.rs new/new_with_metadata 214–240; fields.rs FromIterator/From<Vec> 267–287; field.rs Field::new. The temporary Vec<Field> owns F bytes during conversion. |
| Reservation registration | Two original/copy SharedRegistration Arc owners and consumer-name strings | MemoryConsumer::register allocates its Arc after the register callback but before try_grow. memory_pool/mod.rs 341–350, SharedRegistration 358–365. These are before-payload-grant metadata, not zero. |
| Provider batch clone | T RecordBatch headers and T one-column vectors, shared arrays/schema | Built after query registration. It does not duplicate input payload or move its attribution. retained-query/lib.rs workload 601–621; RecordBatch Clone at record_batch.rs 223. |
| Weak-owner watcher | Fat weak pointers, plus retained Arc headers while weak refs exist | Administrative lifetime tracking, not a second payload copy. New lease must clear the watcher storage before retirement readings, after all strong counts are zero. |

The sum of stable array/payload-owner/column metadata per batch is A+88 for
Int64 and A+144 for Utf8. These expressions include one or two Bytes owners.
They do not turn A, F or Z into a portable ABI guarantee. Exact whole-process
allocator counts still cannot be derived by adding this table: execution and
diagnostic objects, error strings, allocator counter settlement and runtime
administration remain. Transient realloc storage is a range, not an exact
simultaneous peak. The fixed part and the existing grant padding remain measured
candidates for the excluded growth. The experimental test is consequently
conditional; this inventory does not establish a contractual input bound.

## Preparation outcome before freeze

Implementation: acac35e. Gate-input correction: d78781b. Native Linux passed
22 library tests, three checker tests and 12 compile-fail checks. The exact-commit
15-task gate passed at d78781b, run
30d4f1f5e680948ebdfd50f7c1dfbf5460e79e64e49c2d0ea8ca1b745cd386be.
Deliberate-fault evidence is in docs/evidence/input-consumer/preparation.
All query fixtures were tiny and unmeasured. No sampled run preceded the freeze.
This tests the implemented boundary, not continuous safety or all envelopes.

The inventory was extended during implementation preparation. The initial
pre-coding audit covered payloads and grant ordering but not every metadata
container. That sequencing falls short of the requested complete inventory
before coding. No prediction was frozen and no sampled run occurred during it.
Remaining unknown totals are labelled rather than replaced by zero.

## Historical status before resumption

No implementation, new model, new-variant fixture execution, new unit checks, frozen
prediction/checker/schedule, controls or measurements. Input totals beyond the
named buffers remain unknown. The first variant and all its recorded costs
remain intact. This is a source-derived incompatibility, not a measured refusal.
