# Datasheet: Int64 key, COUNT

**Status: conditional source arithmetic tested on named fixtures, not a
contractual whole-process memory bound or permission to enable admission.**

## Conditions

Query: `SELECT key, COUNT(*) FROM t GROUP BY key`

Non-null Int64; key = row_index % G.
16M input rows in that order. Owned 8192-row batches (final batch may be
shorter), one input partition and one SingleHashAggregateStream.
No spilling: temporary files disabled. Execution/output batch target 16M.
DataFusion 55.2.0, Arrow 59.3.2, hashbrown 0.17.1, Rust 1.97.1;
Linux aarch64, little endian, NEON eight-byte control groups.
Utf8 uses foldhash 0.2.0. The lockfile includes common-runtime 55.3.0;
the aggregate and reservation sources are 55.2.0.
Experimental limits: 4 GiB cgroup, 3 GiB Greedy pool, unchanged pressure guard,
64 MiB margin, 250 ms observation-age bound, no swap, 300 s timeout.
These settings are conditions of evidence, not library-enforced constraints.
The original no-spill prediction and its two repeats used smaller limits:
512 MiB cgroup, 448 MiB pool, 32 MiB guard margin and 120 s timeout.
Their source path is the same; their capacity/admission environment is not.
The scale series, subsequent controls and Stage 1 use the raised limits above.

The selected-size shortcuts below apply at G=1M, 2M, 8M, 16M with respective
last old bucket count b=1048576, 2097152, 8388608, 16777216.
They require the recorded insertion order and aligned batch boundary before
the last table doubling. No extrapolation to arbitrary key order is tested.
At the tested capacity boundary, use 8K+8C, not the selected-size shortcut 16b. Both capacities double when G goes from 1048576 to 1048577, while the table stays at 2097152 buckets.

## Source and formulas

A named-container byte is a requested allocation byte, not physical page charge.
q is current buckets. K/C/S are key/COUNT/SUM capacities in elements.
D is key-byte capacity; O is i32 offset capacity including the terminal offset.
h/n are per-row hash/index capacities, 8192 after a full input batch.
Only variables used by this shape apply.
Source links for every indexed file are in the
[pinned derivation](../count-sum-derivation.md#pinned-source-index).
The following citations are file/function/line in those exact versions.

| Ref | Pinned source | Fact |
|---|---|---|
| A | datafusion-physical-plan 55.2.0, aggregates/aggregate_hash_table/common.rs, aggregate_batch_inner 188–213, memory_size 271–287 | Intern keys, update accumulators, then sum their reported sizes and index capacity. |
| B | physical-plan 55.2.0, aggregates/group_values/single_group_by/primitive.rs, new 122–129, intern 138–181, emit 192–239 | Primitive table entries, key/index growth and output movement. |
| C | functions-aggregate 55.2.0, count.rs, update_batch 641–664, evaluate 700–707, size 777–778 | COUNT capacity and moved output. |
| D | aggregate-common 55.2.0, aggregate/groups_accumulator/prim_op.rs, update_batch 89–113, evaluate 118–123, size 192–194; accumulate.rs, NullState 134–189, build 297–326 | SUM capacity and the allocation-free All state under the specified input. |
| E | hashbrown 0.17.1, raw.rs, bucket_mask_to_capacity 182–190, TableLayout 201–235, resize_inner 2885–2956; control/group/neon.rs 14–21 | Usable 7q/8 versus requested 17q+8; explicit old/new table overlap. |
| F | Rust 1.97.1, alloc/src/raw_vec/mod.rs, grow_amortized 502–532; alloc/src/vec/mod.rs, resize 3522, extend_with 3648 | Pinned capacity growth; realloc movement is not fixed by source. |
| T | physical-plan 55.2.0, aggregates/single_stream.rs, reservation_size_for_table 393–407, handle_reading_input 438–479, handle_producing_output 665–697, fields 87–102 | No spill allowance; account after batch; result survives release; reservation field precedes state. |

Read from source: the storage types, reported size methods and operation order.
Inferred arithmetic under those conditions:

| Quantity | Formula, bytes | Source | Kind |
|---|---|---|---|
| Reported building state | 14q+8K+8C+8n | A–D | Derived; selected boundary values tested |
| Stable named storage | 17q+8+8K+8C+8n | A–F | Derived only as an isolated component |
| R immediately before last table growth | 30b+65536 | Above inventory, pinned growth policy, T | Derived and tested at historical primary witnesses |
| Named containers during last table overlap | 67b+65552 | B, C, D, E; old/new tables explicitly coexist | Derived; tested only through whole-process residual tolerance |
| Largest successful query reservation Rmax | 44b+65536 | Reported formula at q=2b, T | Derived and tested on completed runs only |
| Stable state after last growth batch | 50b+65544 | Stable inventory at q=2b | Derived; cancellation consistency where measured below |
| Retained result | 8K+8C; selected-size 16b | B–D, T; Arrow Buffer::from_vec 128–132 | Derived; direct capacities tested at 1M/8M in Stage 1 |
| Leading growth factor | 67/30 | Leading overlap coefficient / pre-growth reported coefficient | Derived ratio, not an all-times whole-process bound |
| Exact event ratio | (67b+65552) / (30b+65536) | Same | Derived finite-size ratio, excluding all residual X |
| Whole-process residual X | No source bound; [0,857782] used only as historical empirical tolerance | Historical prediction/checker | Measured only |
| Physical charge and settlement time | No formula | libc/kernel policy outside container inventory | Unknown from source |

P0=129048576; full setup-inclusive pool peak=max(2P0,P0+Rmax).
The input reservation is not the input allocator count. The above setup peak
is a reservation formula, not a total allocator bound.

Vector reallocations have source ranges between completed new storage and
old-plus-new storage during movement. They are not asserted simultaneous with
other reallocations after those calls return. The detailed
[interval/ranking table](../count-sum-derivation.md) keeps those ranges.
Sampling a last table overlap is a judgment, not guaranteed by source.
The factor is a leading-term comparison at that named event. It excludes
initial unreserved work, metadata, whole-process residuals and physical retention.
It is not by itself the contract condition held≤kP+s.

## Birth, handoff and teardown

| Moment | What this sheet covers | What still needs coverage |
|---|---|---|
| Birth: allocation before commitment | Named table/vector growth and startup intervals in the pinned derivation | A source bound for all excluded objects and process growth; enforcement of input/path constraints |
| Handoff: output survives aggregate | Exact moved-buffer capacity; Stage 1 direct capacity and R=0 release readings | The collector/next owner is not automatically a new reserving consumer. A query-wide commitment or valid transfer is not implemented here |
| Teardown: destruction | Result/input drops measured; cancellation field order derived from T | Exact all-process residual, error paths not run, eventual physical-page return and a trustworthy retirement signal |

Pool-effect coverage has three limits: **nonzero free is reported as shrink;
zero-byte free is not observable, never inferred; caller identity is not
observable**. A callback cannot distinguish free, shrink, resize or drop.
DataFusion execution 55.2.0 memory_pool/mod.rs, MemoryPool 188–228,
MemoryConsumer::register 341–350 and SharedRegistration::drop 363–367 expose
registration/unregistration. Both are recorded with allocator bounds.
Unregistration marks last shared reservation handle destruction, not the end
of buffer lifetime. Completion or cancellation attribution comes from experiment
design/outcome, never the callback. No error-path experiment ran in Stage 1.

## Evidence and verdicts

21 supported historical completed attempts: original no-spill and two repeats (3), scale series including controls (12), COUNT+SUM controls (3), Utf8 controls (3). [No-spill](../no-spill-result.md), [repeats](../no-spill-repeats.md), [scale](../scale-prediction-result.md), [SUM](../count-sum-result.md), [Utf8](../string-key-result.md). Freeze commits: 0f14108571cad7424843a4ea1bb2239025bb1d70, 4d8d5ca638b0f27becd73234347b4e737c0164a9, cf06a1d96e637a37468e0d209469aaf50a8abbd5 and 73f0ef039a95b02ad1711c28d2570e9b616f4162. The first no-spill series used a ratio-band test, not the later residual test.

Stage 1 adds 15 completions (three controls, six teardown, six boundary) and three cancellations. All 15 output-capacity predictions matched. Cancellation at 8M groups retained whole-process H=419500288 ±196608 at both shrink and unregister; named state 419495944. The 1048576/1048577-group outputs retained 16777216/33554432 bytes, three attempts each.
[Stage 1 individual results](../teardown-result.md).
Freeze ee9ddecdabb9aab438225040a90ddad0be43e9e4; result closure c47a0e6.
All Stage 1 net result/cancel drop lower-bound comparisons are undecided within
the counter interval. All input-payload lower-bound comparisons are supported.
Exact direct capacities are a separate check, not inferred from those intervals.
No new measurement was made to write this datasheet.

Historical H is whole-process allocator growth minus baseline, not aggregate
memory alone. Historical R is pool minus baseline. The primary witness is the
first maximum H−R among ordinary samples before first recorded pool decrease.
A 5 ms sampler can miss events. Counter bounds are retained, not averaged away.
Stage 1 pool-effect readings add synchronous boundary evidence but not atomic
pool/allocator/kernel snapshots or allocator-internal realloc visibility.

## Input payload clarification from Stage 6

For Int64 COUNT, N=16000000 and T=ceil(N/8192)=1954.
**Derived named-buffer bytes:** original 128000000; all owned copies 128000000;
their construction overlap 256000000. The original and each copy have one Int64 values buffer. No offset or validity
buffer is constructed. COUNT+SUM uses the same input layout.
The original stays alive until all copies are built and checked. It is then
dropped; copies remain alive through aggregation. These numbers exclude metadata
and are not total input-consumer charges. **Unknown:** a contractual metadata
bound. Stage 6 selects input s=196608 as a **measured startup candidate**.
The retained construction grant is **derived** as 258097152 bytes, including the
unchanged 1 MiB padding on each original/copy grant. Factor-one charge is
**derived conditional arithmetic**: 258293760 bytes with that candidate.
This is not a measured payload total or a contractual all-times bound.
Per-run coverage, including refusals and cancellation, belongs in the Stage 6
result report. No completed-run result is inferred from a partial trace.

Stage 6 measured this input at the two capacity counts and cancellation size.
Measured nominal input coverage passed for count and varying strings. Their
262144-byte combined counter bound exceeds the 196608-byte startup candidate.
Error-bounded input coverage is **unknown / undecided**, not derived or proved.
See [the per-run result](../input-consumer-result.md). These readings cannot
establish a contractual input step for this sheet.

Sources at a813df4: experiments/retained-query/src/lib.rs, workload 510–588,
637–640; crates/savu/examples/support/string_keys.rs, original 61–75,
owned_batches 91–118 and verify_owned 121–173. The full arithmetic and the
retained-construction-peak stop are in [the input derivation](../input-consumer-derivation.md).

## Not covered

Other versions, targets, nullable/filtered/distinct aggregates, wider or multiple
keys, different insertion order, batch bounds, partition counts, spilling,
early emit, other result sizes or concurrent work require fresh derivation.
Allocator requested bytes do not prove cgroup charge or eventual page return.
No measured tolerance is promoted to a contractual constant.
No claim of universal safety, OOM protection or zero observer effect is made.
