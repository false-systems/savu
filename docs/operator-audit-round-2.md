# Operator audit, round 2: source only

Draft PR #14. Pinned DataFusion **55.2.0**, Arrow **59.3.2**, Rust **1.97.1**
as in round 1. References give crate-relative `src/` paths and line numbers
in those versions, not upstream main. No runtime evidence is introduced here.
The [candidate note](first-query-candidates.md) gives the saved-plan evidence.

**Notation.** `N` is an independently guaranteed maximum number of rows in
an *incoming* batch, `T` the operator's configured output/coalescer target,
`F` optional fetch, `K>0` the TopK fetch, `w_i` each audited fixed primitive
payload width, and `z=size_of::<usize>()`. A target is not an input bound.
`V(x)=ceil(x/8)` logical bitmap bytes; `A(x)=64 ceil(x/64)` when Arrow's
`MutableBuffer::with_capacity` is used (arrow-buffer `buffer/mutable.rs`
131–150; `builder/boolean.rs::new` 59–65). Requested capacity, metadata,
and actual page charge are distinct. For a sliced array, a row-width bound
does not bound the backing allocation; an input ownership contract must
bound that allocation separately (Arrow `record_batch.rs::slice` 681–700;
DataFusion common `utils/memory.rs` 138–149).

**Class.** Under the [contract](contract-model-explained.md), cooperative means
step zero; bounded means an independently justified finite step above the
live commitment for a named profile. An uncovered case is not presumed safe.
Below, “bounded payload/state” does not assign a class-2 step to a full
consumer. “Unbounded in these parameters” means the stated pre-run variables
do not bound a demonstrated source term, not that finite inputs have infinite
memory. Where the source inventory stops short of a complete bound, the class
is **not determined**. No allowance or process-margin number is selected.

**Pool callbacks (common to A2 and A3).** Read: execution
`memory_pool/mod.rs::MemoryConsumer::register` 341–349 starts at zero;
`MemoryReservation::{free,try_shrink,try_resize,try_grow}` 393–399, 423–439,
452–477 and the two `Drop` implementations at 363–367 and 518–523 provide
register, fallible grow/refusal, shrink on positive release, and final
unregister. An equal-size resize is silent; `try_grow(0)` still calls the pool;
free at zero does not. A callback cannot say which caller caused a shrink, or
establish array destruction, allocator settlement, or result ownership.

## A1. FilterExec and the coalescer

### 1. Storage implementation

**Read.** The planner sets the session batch size when constructing the filter
(datafusion `physical_planner.rs`, physical filter planning, 1155–1186);
direct builders default to 8,192 and can change batch size/fetch (physical-plan
`filter.rs::FilterExecBuilder` 80, 114–125, 171–180). `FilterExec::execute`
597–620 always builds `LimitedBatchCoalescer` from output schema, batch size
and fetch. Its `new` (physical-plan `coalesce/mod.rs` 57–68) configures
Arrow's bypass threshold at `floor(T/2)`; `push_batch` 90–120 slices to
remaining fetch only *after* the filter produced a batch.

`FilterExecStream::poll_next` (`filter.rs` 1264–1339) evaluates the
predicate on the original input, broadcasts a scalar to a Boolean array if
needed, applies optional projection, then materializes `filter_record_batch`.
It does not use the fused Arrow filter/coalesce path. Arrow-select
`filter.rs::{filter_record_batch,FilterBuilder::new,optimize,default_strategy}`
225–243, 255–295, 345–362 and `filter_array` 531–551 select empty, all-true
slice (aliases source), or filtering by ranges/indices. The builder can
allocate an optimized range/index vector, and combines validity with Boolean
values for a nullable predicate (167–170, 255–295). Primitive and Boolean
materialization are separate kernels (721–785).

**Read (coalescer cases).** Arrow-select `coalesce.rs::push_batch` 444–530
skips empty input, directly queues an oversize batch if the buffer is empty,
or flushes an already oversize buffer then queues the batch. Otherwise it
fills, finishes and queues target-sized chunks, leaving a short tail.
`create_in_progress_array` 686–704 selects native primitive copy builders;
Utf8View/BinaryView special builders are separate and not audited for a byte
bound; the fallback, including Boolean, is the generic array-slice builder
(`coalesce/generic.rs` 32–80, 94–107). With an empty projection the Arrow
builder vector is empty but the coalescer still tracks row counts and queues
row-count-only batches (`coalesce.rs::new` 175–195,
`finish_buffered_batch` 547–569). That is S523, not a filter that necessarily
selects zero rows.

### 2. Held across input batches

**Read.** `FilterExecStream` 1193–1206 owns schema, predicate, input stream,
metrics, projection indices and coalescer. `LimitedBatchCoalescer` 27–36
owns fetch, rows-so-far, finished and Arrow state. Arrow `BatchCoalescer`
148–165, 175–195 holds schema, target/threshold, row count, specialization
flag, vector of boxed per-column builders and completed `VecDeque<RecordBatch>`.
`InProgressPrimitiveArray` (`coalesce/primitive.rs` 29–61, 149–171,
210–227) holds type, optional current source, capacity target, native value
Vec and lazy validity builder. Generic holds current source, buffered
`Vec<ArrayRef>` of slices plus sharing/size bookkeeping (`generic.rs`
32–80, 94–117); clearing can keep vector capacity. Sources are cleared
after a successful normal push (`coalesce.rs` 527–532), but a generic slice
or a queued bypass may still pin backing buffers. Predicate and filter
indices are per-call, not a batch history (`filter.rs` 1291–1320).

### 3. Declared or not

**Read.** `FilterExec::execute` 597–620, `FilterExecStream` 1193–1206 and
`poll_next` 1264–1342 have no pool consumer or reservation; neither wrapper
(`coalesce/mod.rs` 27–145) nor Arrow coalescer (`coalesce.rs` 148–195,
444–585) adds one. **Everything held by this operator is undeclared.**
Do not attribute the child's callbacks to it.

### 4. Birth, handoff, teardown

**Read.** Birth creates child and coalescer shells at execute; primitive
values allocate on first copy, validity lazily (Filter 608–620; Arrow
`coalesce/primitive.rs::{new,ensure_capacity,copy_rows}` 44–61, 153–171).
The poll loop pops finished output before polling input; Arrow
`finish_buffered_batch` makes a batch and enqueues it, and
`next_completed_batch` moves it out (547–569, 582–585). At EOF or fetch
completion it flushes, replaces the child with an empty stream, and drains
the queue (Filter 1270–1289, 1322–1334); a caller can keep the returned batch.
Child and predicate/coalescer errors are returned without the success
flush/empty-child sequence (1283–1319, 1338–1339); an Arrow error can
skip source clearing (Arrow 488–529). A dropped stream destroys its fields
and any queued/partial data still owned by it, subject to other Arrow
owners (Filter 1193–1206); there is no reservation to release on any path.

### 5. Source-derived bound

**Derived.** Immediately before another child poll there is no completed
queue and at most `T−1` unfinished rows (Filter 1270–1283; Arrow 495–525).
One push can add at most `N` logical rows, or `min(N,F−rows_so_far)` when
the fetch truncates that push (wrapper 96–118). Thus the queued plus
unfinished logical rows during that push are at most `T−1+N`. Pre-fetch
filter materialization still uses the original `N`. In normal coalescing
there are at most `Q=1+floor((T−1+N)/T)` completed/partial chunks, including
a forced final flush. Bypass is either one queued batch or a flush plus
one queued batch, not an unbounded number (Arrow 444–525).

**Derived (native primitive builder only).** Per built chunk the named value
and validity capacities are bounded by
`sum_i[w_i*max(T,mincap(w_i)) + nullable_i*A(V(T))]`, where `mincap` is the
first-allocation floor in Rust `alloc/src/raw_vec/mod.rs::min_non_zero_cap`
158–166 and `grow_amortized` 502–525. The initial reserve is `T`, appends
do not exceed `T`, and finish transfers the buffers (Arrow primitive
58–61, 153–171, 210–219). Validity uses the target on first materialization
(arrow-buffer `builder/null.rs::materialize` 240–246; `builder/boolean.rs::new`
59–65). Multiply by `Q` for normal builder/queued payload. Add the current
filtered backing if it can overlap those builders, or the bypass backing
plus a possible final built chunk for bypass. Do not count a source slice
as a new copy or price its backing by slice length. The upstream backing
maximum must be supplied by its owner.

For the current filter call, primitive copies have at most `N*sum(w_i)`
logical value bytes, plus per-column validity bits; Boolean copies have
`V(N)` value bytes per column (Arrow `filter.rs` 721–785,
`FilterPredicate::filter_nulls` 492–527). The predicate has at most
`V(N)` logical bytes each for values, optional validity and null-stripped
mask; optional optimized indices/ranges contain at most `N` entries of
`z` or `2z` bytes (Filter 1293–1310; Arrow 167–170, 255–295).
Those are named buffer terms, not a bound for arbitrary predicate evaluation.
An empty projection has **zero output column buffers** here; the queue,
batch headers, input batch and predicate work remain (Arrow coalescer
175–195, 547–569; Filter 1291–1319).

### 6. Unknowns

**Inference.** A generic builder can pin up to `T−1` nonempty slice
contributions before the next push; one selected row per input batch realizes
the relevant shape. Even for a fixed-width fallback type the byte term
depends on the backing capacities of those batches and on type-specific
concat scratch/overlap (`generic.rs::copy_rows,finish` 69–107).
Unknown unless supplied: incoming batch/backing cap, actual selectivity and
bitmap/run pattern, predicate implementation and internal intermediates,
generic/view backing and concat, metadata/capacity rounding outside the
named payload, and post-handoff ownership. A coalescer target and a width
alone do not settle any of those (Filter 1291–1319; Arrow 444–530,
686–704, `generic.rs` 69–117).

### 7–9. Spill; contract class; event visibility

**Read (7).** No spill, disk manager or spill reserve on this path
(Filter 597–620, 1264–1342; wrapper 57–145). Default temporary files do not
change its zero reservation.
**Inference (8).** Noncooperative. Empty output and primitive copy payload
are bounded components under the stated inputs; a complete bounded class
is conditional on the missing expression/backing/metadata contracts.
With only `T` and column widths, the generic/bypass backing has no bound
in those parameters (A1.5–6).
**Inference (9).** An outside pool observer sees no register, grow, refusal,
shrink or unregister for the filter itself, and cannot see filter birth,
buffer fullness, handoff or destruction at this interface (A1.3–4).

## A2. Non-grouped AggregateStream

### 1. Storage implementation

**Read.** `AggregateExec::execute_typed` (physical-plan `aggregates/mod.rs`
1150–1159) selects this implementation on `is_true_no_grouping()`, before
grouped specializations. `AggregateMode::{input_mode,output_mode}` 367–392
chooses raw update versus partial-state merge, and final scalar versus
intermediate state. `aggregate_expressions` 2875–2921 selects raw argument
expressions or generated state columns; `create_accumulators` 2924–2933
builds one boxed scalar accumulator per expression, not a grouped vector.
No separate hash map for groups or top-k limit is involved on this path.

**Saved index, not source inference.** The non-grouped candidate inventory
for these five functions uses no DISTINCT: COUNT on Int64 or Utf8View,
SUM on Int64 or Decimal128(15,2), (26,2), (31,4), (38,4), AVG on Float64
or Decimal128(15,2), MIN on Date32, MAX on Date32 or Decimal128(38,4).
These are argument types in the index, not the widths of promoted sum
state. The Utf8View argument to non-distinct COUNT still uses the scalar
count; its input backing is outside the fixed-width audit.

**Read (cases).** In the next two tables, paths without a prefix are
datafusion-functions-aggregate. “Common” means functions-aggregate-common.

| Case and source factory | Retained accumulator state and output path |
|---|---|
| Non-distinct COUNT: `count.rs::accumulator` 328–345 | `CountAccumulator` 574–621: one `i64`. Raw update counts non-nulls, merge sums `Int64` states; both state and result are one non-null `Int64`. Multi-arg null counting folds logical null masks (784–801), not persistent storage. |
| Non-distinct SUM: `sum.rs::accumulator` 263–279 | `SumAccumulator<T>` 469–514: `Option<T::Native>` and `DataType`. Kernel reduces a batch, adds to the one sum; merge calls update. State and result are a nullable typed scalar. Use the selected accumulator width, not the original SQL argument width. |
| Float64 AVG: `average.rs::accumulator` 254–310 | `AvgAccumulator` 578–628: `Option<f64>` sum and `u64` count; partial state is count plus sum; final result is nullable Float64. |
| Decimal AVG: same factory 287–299 | `DecimalAvgAccumulator<I,S,F>` 647–660, 735–779: optional promoted sum, count, sum/result type data, averaging closure and phantom marker; state uses the promoted sum and count, result uses the result type. |
| Duration AVG: same factory 301–307 | `DurationAvgAccumulator` 798–879: optional i64 sum, u64 count, two time units; partial count and duration sum, final duration. |
| Fixed-width MIN: `min_max.rs::Min::accumulator` 512–516 | Common `min_max.rs::MinAccumulator` 436–475: one `ScalarValue`, replaced with the selected minimum, merge reuses update, state/result one scalar. |
| Fixed-width MAX: `min_max.rs::Max::accumulator` 218–222 | Common `min_max.rs::MaxAccumulator` 395–433: analogous maximum. Numeric/decimal scalar comparison and the fallback for other representations are distinct (Common `min_max_scalar_same_variant` 195–390). |

**Separate growing or variable cases (not bounded by the fixed-width formula).**

| Source path | What changes the bound |
|---|---|
| COUNT DISTINCT, `count.rs::get_count_accumulator,get_small_int_accumulator,accumulator` 177–280, 328–345; Common `aggregate/count_distinct/{native,bytes,dict}.rs` 46–128 (native), 39–150 (bytes), 25–68 (dictionary); generic `count.rs` 812–908 | Primitive/float sets grow with distinct values; byte/view variants depend on value widths and distinct cardinality, dictionary delegates to a value accumulator, generic keeps a scalar set. 8/16-bit integer paths are an exception: fixed-domain arrays/bitmaps (Common `native.rs` 180–252, 260–332, 344–429, 437–523), not generic hash sets. Their partial list output still needs a separate domain-sized term. |
| SUM DISTINCT, `sum.rs::accumulator,state_fields` 263–291; Common `aggregate/sum_distinct/numeric.rs` 37–91 | Set of selected native values and materialized partial list; the result width does not bound the set. |
| AVG DISTINCT, `average.rs::accumulator` 254–283; Common `aggregate/avg_distinct/{numeric,decimal}.rs` 30–79 and 39–132 | Float64 and decimal distinct sets; cardinality and state materialization, not count-plus-sum alone. |
| Variable-width/nested/dictionary MIN/MAX, Common `min_max.rs::min_max_generic_scalar,min_max_dictionary_scalar` 98–171 and accumulator implementations 395–475 | Still one winning value, but scalar payload, compaction and any nested/dictionary backing are not bounded by fixed numeric width. This is variable-sized state, not a distinct-values history. Sliding MIN/MAX are different window accumulators (`min_max.rs` 347–451, 641–746); their moving deques are not used by AggregateStream. |

### 2. Held across input batches

**Read.** `AggregateStreamInner` (`aggregates/aggregate_stream.rs` 48–77,
323–334) owns schema, mode, child, nested expression Vecs, shared filter
expressions, boxed accumulator Vec, optional dynamic-filter state, completion
flag, metrics and reservation; outer stream owns schema and boxed fused
unfold. In `aggregate_batch` 437–477 each accumulator sees one current
batch, optional filtered copy, expression array Vec and per-call kernel
temporaries. The next accumulator is processed serially; arrays are local
to that iteration unless the chosen accumulator retains data. The closed
fixed-scalar cases above do not keep a batch collection.

**Read (dynamic MIN/MAX case).** `AggregateExec::init_dynamic_filter`
(`aggregates/mod.rs` 1734–1787) is for non-grouped Partial MIN/MAX, picks
single column arguments, and stores per-accumulator mutex-protected scalar
bounds, column refs and a dynamic expression. Constructor respects
`optimizer.enable_aggregate_dynamic_filter_pushdown` (aggregate_stream
305–334; common `config.rs` 1528); updates build candidate predicates and
combine with OR when bounds change (aggregate_stream 95–204). COUNT and
Single in q0 do not take this path. Other multi-partition state is out of scope.

### 3. Declared or not

**Read.** `AggregateStream::new` 284–304 executes the child and allocates
expressions and accumulator boxes **before** registering
`AggregateStream[partition]` at zero. For each successful batch
`aggregate_batch` 456–477 sums positive per-accumulator changes,
`d_j=sum_i max(size_after(i,j)−size_before(i,j),0)`; it neither accounts
for initial sizes nor credits later decreases. After updating accumulators
and the dynamic predicate, unfold calls `try_grow(d_j)` (342–369).
For the ordinary fixed-scalar cases and inline types the size does not grow,
so `d_j=0`. For a growing state, updates can allocate before a refused
grant. Expression arrays, filter copies, initial object sizes, predicate
updates, and output are not separate terms in this reservation.

### 4. Birth, handoff, teardown

**Read.** Birth order above; registration does not cover even the initial
accumulator boxes. On EOF unfold drops/replaces the child *before*
finalizing and packages a one-row result or state batch (372–395;
`aggregates/mod.rs::finalize_aggregation` 2937–2963; common
`scalar/mod.rs::to_array` 2754–2761). Both output and stream state can
coexist. Success or error yields the item with the finished state
(371–404), not an immediate explicit free. On next poll returning `None`,
or early stream drop, the state is destroyed; its accumulator fields precede
the reservation (inner 60–77; unfold 336–340, 398–405). Thus normal field
destruction drops those owners before returning nonzero reservation and
unregistering; the yielded batch can survive either. A child/update/finalize
or pool error is returned without the EOF sequence unless it occurs during
finalization; an update/refusal can leave mutated state in that finished
stream until release. No callback establishes physical freeing.

### 5. Source-derived bound

**Derived.** Named retained accumulator allocation requests are
`sum_i size_of::<ChosenAccumulator_i>() + cap(accumulators)*size_of::<Box<dyn Accumulator>>()`
for the inline fixed-scalar profile (`create_accumulators` 2924–2933 and
the types/size methods in A2.1). In particular COUNT is an 8-byte state,
SUM/AVG are the listed inline fields with target layout, and primitive
MIN/MAX use a scalar enum, not merely its value width; a type with owned
metadata needs that separately. The boxed vector has one item per aggregate;
its length is known at planning, whereas actual capacity and inline object
layout are not SQL column widths. Expression Arc lists, filters, stream
shell and metrics are distinct metadata terms (A2.2). Optional dynamic
filter has at most one stored current scalar per eligible aggregate, plus
the predicate DAG and transient rebuild (`aggregates/mod.rs` 1751–1787;
`aggregate_stream.rs` 104–153, 159–202), not a row history.

For one batch, per-accumulator named argument payload can be bounded by
`N*sum(argument widths)` plus validity where arrays are independently
materialized; use the maximum per-accumulator term rather than summing their
disjoint temporary lifetimes. That term excludes filter copies and arbitrary
expression/kernel intermediates (aggregate_stream 451–477; physical-expr-common
`utils.rs::evaluate_expressions_to_arrays_with_metrics` 411–425).
Final logical payload is one row of the result widths, or one row of all
state fields (e.g. AVG count and sum) for Partial, plus validity as needed
(`finalize_aggregation` 2937–2963 and A2.1). For q0 raw COUNT specifically,
the literal `Int64(1)` expands to `8N` value bytes per batch, with no null
bitmap, and the result is one 8-byte value (physical-expr
`expressions/literal.rs::evaluate` 106–110; common
`scalar/mod.rs::build_array_from_option,to_array_of_size` 1183–1195,
3440, 3494; `count.rs` 574–621). At an independently guaranteed
`N=8192` that literal payload is at most **65,536 bytes**. This adds
temporary column payload, not in-place state or process margin.

### 6. Unknowns

**Inference.** Full step still needs bounds on input/backing and expression
evaluation/filter paths, actual compiler/allocator capacities, scalar/type
metadata and any dynamic-filter sharing, plus result ownership. Growing
distinct state needs a domain/cardinality and state serialization envelope
including old/new overlap; the variable-width extrema need maximum winning
value/backing bytes and compaction scratch. (N) alone does not cover those
terms (A2.1–2, 4–5). No fitted startup constant is used.

### 7–9. Spill; contract class; event visibility

**Read (7).** No spill or spill reservation in this stream; errors propagate
from `try_grow`, unaffected by temporary-file enablement (constructor
284–334 and unfold 342–404). **Inference (8).** Noncooperative. Fixed scalar
state and specified output/argument payload are bounded components;
contract class for the complete operator is not determined without the
remaining terms. Generic distinct and variable-sized state are unbounded
in batch size and output width alone (A2.1, 5–6).
**Inference (9).** The pool can see zero-byte register, a fallible grow
attempt after each successful update (including zero), a refusal if the
pool declines, nonzero shrink at teardown, and unregister. It cannot see
initial state, allocation before approval, zero free, error or handoff
as distinct events (A2.3–4; common pool callbacks above).

## A3. SortExec in TopK mode

### 1. Storage implementation

**Read.** `SortExec::execute` (physical-plan `sorts/sort.rs` 1367–1452)
checks child ordering. Satisfied + fetch uses `LimitStream`, satisfied +
no fetch passes through, unsatisfied + finite fetch uses `TopK`, and
unsatisfied + no fetch uses the out-of-scope `ExternalSorter`. TopK takes
the session batch size and asserts positive K (`topk/mod.rs::try_new`
349–391, `TopKHeap::new` 879–887). All keys use Arrow row encoding on this
branch, including single-column keys; types and sort options choose the
codec (`build_sort_fields` 328–340; Arrow-row `lib.rs::RowConverter::new`
958–973, `Codec::new` 636–720).

**Read (prefix and filter cases).** No common prefix means no prefix
converter or prefix early exit. Otherwise an additional converter and a
last-input-row comparison can terminate early (`try_new` 371–388,
`attempt_early_completion` 687–735, `encode_topk_common_prefix_row`
752–785). SortExec's `create_filter` 1001–1023 starts the local threshold
expression at true. The pushdown branch (`sorts/sort.rs` 1533–1547)
exposes it to the child when `optimizer.enable_topk_dynamic_filter_pushdown`
is true (common `config.rs` 1504). Disabling pushdown does not bypass the
local path: `insert_batch` 397–450 still evaluates the keys and current
predicate, rejects, accepts all, or filters keys using a selection mask.

### 2. Held across input batches

**Read.** `TopK` (`topk/mod.rs` 113–140) has schema, metrics, reservation,
batch size, sort expressions, converter (fields and codecs), persistent
`Rows` (byte Vec and offset Vec), heap, optional prefix converter and
prefix expressions, filter Arc and done flag. `Rows::clear` retains
both capacities (Arrow-row `lib.rs` 1177–1189, 1401–1424). `TopKDynamicFilters`
and `TopKThreshold` (146–178) keep full encoded threshold and optional
prefix Vec, dynamic predicate and emitter count. The shared filter can
survive the local stream. Rebuilding holds scalar thresholds, candidate
predicate nodes and old/new thresholds temporarily (`update_filter`
542–593, `build_filter_expression` 597–678). The child is owned by the
surrounding future (SortExec 1411–1425).

The heap (867–887, 920–977, 1084–1118) holds a `BinaryHeap<TopKRow>`,
each row an encoded-key Vec, batch id and row index. `RecordBatchStore`
1142–1163, 1175–1199, 1219–1246 is a map of **whole input batches** with
use counts, next id, summed backing bytes and logical row count. A
batch is kept if any winning row refers to it; last eviction removes it.
Eviction momentarily clones the old batch reference and encoded key
even on the ordinary path (`add` 932–970, caller 493–503). The in-flight
entry, key arrays, masks, Arrow encoders and prefix scratch are per-call
(397–483, 687–785; Arrow-row `RowConverter::append` 1041–1094). With more
than one batch and more than twice the heap row count, `maybe_compact`
1022–1066 interleaves winners into one new batch **before** clearing old
entries, then rewrites indices and rebuilds the heap.

### 3. Declared or not

**Read.** `try_new` 349–391 registers `TopK[partition]` at zero, then
allocates converters/scratch (requests `20T` byte slots and `T+1` offsets;
20 is the source's starting estimate, not a bound; 307–308, 367–375 and
Arrow-row `empty_rows` 1177–1189). `insert_batch` 397–483 evaluates,
encodes, mutates, retains and may compact **before** `try_resize(self.size())`.
Only heap replacements cause resize: scratch can grow without it on a
no-replacement batch, and prefix checking and filter updates follow it.
Fully rejected batches return without resize. Refusal propagates after
the new state already exists.

The **reported** number is
`sizeof(TopK)+row_converter.size()+scratch_rows.size()+heap.size()`
(833–838). `heap.size` 1070–1075 adds its struct, capacity times
`sizeof(TopKRow)`, store size and live key Vec capacities (963–975,
1116–1118). `store.size` 1243–1247 adds its struct, map capacity times
`sizeof(u32)+sizeof(RecordBatchEntry)`, and summed distinct buffer
capacities **per batch**, not across batches (1185–1191, 1219–1238;
common `utils/memory.rs` 110–179). Embedded shells can be counted again,
and separate batches can count shared backing more than once. This
expression omits separate prefix/filter terms, unretained batch working
memory, and temporary compaction/output overlap. Arrow-row `size`
1270–1275, 1419–1424 lists converter fields/codecs and offset/data Vecs.

### 4. Birth, handoff, teardown

**Read.** The child starts first (SortExec 1379–1411). On EOF or prefix
finish the future explicitly drops it before `TopK::emit` (1413–1424).
`emit` 789–829 consumes TopK, binds the heap and other locals, and does
not move the reservation into the output. `TopKHeap::emit_with_state`
989–1017 takes the heap into a sorted Vec, creates a batch-ref Vec,
batch-id/index map and tuple index Vec, and builds a new interleaved
batch while source batches remain live. The output stream owns a Vec
of slices that can share the output backing (Arrow `record_batch.rs::slice`
681–700).

**Derived release order.** Applying Rust's [drop scopes](https://doc.rust-lang.org/1.97.1/reference/destructors.html#drop-scopes)
and struct field order: in `emit` the wildcard leaves the reservation
in the partially moved `self`; it does not drop at the match. The
moved local heap drops on function exit before remaining parameter
fields, including reservation; reservation precedes later unmoved
converter/scratch fields (TopK 113–140, 789–829). The returned output
does not inherit the reservation. Interleave error has the same local
destruction without successful handoff. Child/insert errors exit via
`?` before emit (SortExec 1413–1424). Early stream drop destroys the
owned input or output state. Whole TopK field order before emit
releases the reservation before converter/scratch/heap fields; async
drop order between TopK and its child is not asserted. A shared filter
or other Arrow owner can remain alive (A3.2; common pool callbacks).

### 5. Source-derived bound

**Derived (rows).** Let `L<=K` be heap length. With incoming batches
capped at `N`, between successful calls at most `L` stored batches
have a live heap reference. Their logical rows are at most `max(N,2K)`:
a sole stored batch need not be compacted; a multi-batch store either
passes the `2L` test or becomes one compacted result. Insertion can
temporarily add `N` rows, and compaction/handoff can materialize another
`K` simultaneously (add 920–977; store 1185–1191, 1219–1238; compaction
1022–1066; interleave 989–1017). For densely owned primitive input and
fixed-width output the logical value payload is therefore at most
`(max(N,2K)+N+K)*sum_i(w_i)`, plus per-batch validity and capacity
rounding. If each incoming or compacted backing instead has a separately
certified cap `U`, a conservative referenced-backing bound is `(K+1)*U`
before the new compacted/result batch; add that simultaneous output.
These count buffers conservatively, not unique ownership. Arrow-select
`interleave.rs::interleave_primitive` 164–217 and `interleave_record_batch`
912–927 provide primitive output Vecs and validity. Output has at most
`ceil(K/T)` slices (TopK 815–829), not that many full backings.

**Derived (flat primitive sort keys).** Encoded row width
`D=sum_i(1+w_i)` includes the tag (Arrow-row `fixed.rs::FixedLengthEncoding,
encoded_len` 41–45, 205–211; `lib.rs::row_lengths` 1788–1803).
Boolean contributes two bytes if used as a key. At most `K` key Vecs
have logical length `D`, plus one eviction copy per add. Their constant
encoding width allows reuse (`TopKRow::new,replace_with` 1097–1118).
Scratch lengths are at most `ND` bytes and `N+1` offsets, with initial
requests `20T` and `T+1`. A pinned-Rust conservative capacity bound
is `max(20T,2ND,mincap(1)) + z*max(T+1,2(N+1),mincap(z))`: growth is
the maximum of double old capacity and needed length (with a minimum
initial capacity), and only when old capacity is below that length
(Arrow-row `append,empty_rows,clear` 1064–1094, 1177–1189, 1401–1404;
Rust RawVec 158–166, 502–525). Add old capacity for a moving reallocation.
The single full threshold and optional prefix use the same encoding
rule, but predicate rebuild and prefix scratch add separate terms
(TopK 542–593, 687–785). Compaction/output uses up to K index pairs and
K batch references plus an ID map (989–1017).

### 6. Unknowns

**Inference.** No complete step without input backing/sharing, metadata and
map capacities, moving reallocations, sort-expression and encoder/interleave
scratch, selection masks, dynamic predicate lifetime, and downstream
ownership bounds. Variable-width, nested and dictionary encodings are
not bounded by column count or K (Arrow-row `lib.rs` 1788–1868;
Arrow-select `interleave.rs` 221–377). Actual retained batch capacities
and when resize happens are runtime-dependent. K alone does not even
bound retained logical rows without an input cap (A3.2/5).

### 7–9. Spill; contract class; event visibility

**Read (7).** TopK compacts only in memory and propagates refusal.
Sort spill reservation, in-place threshold and compression are passed
only to ExternalSorter (`sorts/sort.rs` 1398–1448; TopK 461–483,
1022–1066). Default temporary files do not add a TopK reservation or
enable a TopK spill path.
**Inference (8).** Noncooperative: allocation precedes approval, some
growth bypasses it, and output can outlive it. The fixed primitive
cases have conditional named terms, but full class is not determined;
the K-only backing term is unbounded in that parameter (A3.3–6).
**Inference (9).** An observer sees registration, positive fallible
grow/refusal on resize, shrink and unregister. Equal resize,
no-replacement allocation, compaction, threshold update, prefix exit,
interleave, output ownership and actual destruction are not independent
pool events (A3.2–4; common pool callbacks).
