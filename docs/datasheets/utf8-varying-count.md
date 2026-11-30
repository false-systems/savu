# Datasheet: Varying 16–32-byte Utf8 key, COUNT

**Status: conditional source arithmetic tested on named fixtures, not a
contractual whole-process memory bound or permission to enable admission.**

## Conditions

Query: `SELECT key, COUNT(*) FROM t GROUP BY key`

Plain non-null Utf8, not Utf8View. Zero-based group g=row_index % G, decimal zero-padded to 16 ASCII bytes, followed by g mod 17 ASCII x bytes.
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

The selected-size shortcuts below apply at G=1M, 2M, 8M, 16M with respective
last old bucket count b=1048576, 2097152, 8388608, 16777216.
They require the recorded insertion order and aligned batch boundary before
the last table doubling. No extrapolation to arbitrary key order is tested.
At the selected sizes D=32b and O=C=b; G<b is required for the offset shortcut. All keys exceed the eight-byte inline cutoff. Varying lengths change byte capacity, not the entry type. The byte-sum formula is specific to this key distribution and order.

## Source and formulas

A named-container byte is a requested allocation byte, not physical page charge.
q is current buckets. K/C/S are key/COUNT/SUM capacities in elements.
D is key-byte capacity; O is i32 offset capacity including the terminal offset.
h/n are per-row hash/index capacities, 8192 after a full input batch.
Only variables used by this shape apply.
Source links for every indexed file are in the
[pinned derivation](../string-key-derivation.md#pinned-source-index).
The following citations are file/function/line in those exact versions.

| Ref | Pinned source | Fact |
|---|---|---|
| A | physical-plan 55.2.0, aggregates/group_values/mod.rs, new_group_values 136–182; single_group_by/bytes.rs, intern 48–72, size 75–76, emit 87–120 | Schema selects GroupValuesBytes<i32>; reporting and output. The plan does not print this private type. |
| B | physical-expr-common 55.2.0, binary_map.rs, new 210–256, insert_if_new_inner 338–475, size 546–550, Entry 579–599 | Bytes, offsets and hashes; 32-byte entries; zero initial map accounting; long-key path. |
| C | common 55.2.0, utils/proxy.rs, allocated_size 109–110, insert_accounted 158–184 | Capacity reports and incremental table estimate. |
| D | hashbrown 0.17.1, raw.rs, capacity_to_buckets 104–163, capacity 182–190, TableLayout 201–235, resize_inner 2885–2956; control/group/neon.rs 14–21 | Requested table 33q+8; old and new tables coexist. |
| E | Rust 1.97.1, alloc/src/raw_vec/mod.rs, grow_amortized 502–532; alloc/src/vec/mod.rs, append_elements 2930–2939, extend_with 3648 | Byte/offset/count capacity policy; moving realloc remains a range. |
| F | functions-aggregate 55.2.0, count.rs, update_batch 624–670, evaluate 700–707, size 777–778; physical-plan aggregates/aggregate_hash_table/common.rs, update 188–213, memory_size 271–287 | COUNT after key insertion; shared indexes; reporting after the batch. |
| G | physical-expr-common 55.2.0, binary_map.rs, into_state 485–525; Arrow buffer 59.3.2, buffer/immutable.rs, from_vec 128–132 | Bytes/offsets/count move to retained output, without capacity shrinking. |
| T | physical-plan 55.2.0, aggregates/single_stream.rs, reservation_size_for_table 393–407, handle_reading_input 438–479, handle_producing_output 665–697, fields 87–102 | No spill allowance; account after batch; result survives release; reservation field precedes state. |

Read from source: the storage types, reported size methods and operation order.
Inferred arithmetic under those conditions:

| Quantity | Formula, bytes | Source | Kind |
|---|---|---|---|
| Reported building state | 28q-7168+D+4O+8C+8h+8n+160 | A–C, F | Derived; selected boundary values tested |
| Stable named storage | 33q+8+D+4O+8C+8h+8n | A–F | Derived only as an isolated component |
| R immediately before last table growth | 72b+124064 | Above inventory, pinned growth policy, T | Derived and tested at historical primary witnesses |
| Named containers during last table overlap | 143b+131088 | B, D, F; old/new tables explicitly coexist | Derived; tested only through whole-process residual tolerance |
| Largest successful query reservation Rmax | 100b+124064 | Reported formula at q=2b, T | Derived and tested on completed runs only |
| Stable state after last growth batch | 110b+131080 | Stable inventory at q=2b | Derived; cancellation consistency where measured below |
| Retained result | D+4O+8C; selected-size 44b | F, G, T | Derived; direct capacities tested at 1M/8M in Stage 1 |
| Leading growth factor | 143/72 | Leading overlap coefficient / pre-growth reported coefficient | Derived ratio, not an all-times whole-process bound |
| Exact event ratio | (143b+131088) / (72b+124064) | Same | Derived finite-size ratio, excluding all residual X |
| Whole-process residual X | No source bound; [0,857782] used only as historical empirical tolerance | Historical prediction/checker | Measured only |
| Physical charge and settlement time | No formula | libc/kernel policy outside container inventory | Unknown from source |

bytes(g)=16g+136*floor(g/17)+r*(r-1)/2, r=g mod 17. V=floor(16000000/G)*bytes(G)+bytes(16000000 mod G). P0=V+4*(16000000+1954)+1048576; Poriginal=V+4*(16000000+1)+1048576. Full setup-inclusive pool peak=P0+max(Poriginal,Rmax).
The input reservation is not the input allocator count. The above setup peak
is a reservation formula, not a total allocator bound.

Vector reallocations have source ranges between completed new storage and
old-plus-new storage during movement. They are not asserted simultaneous with
other reallocations after those calls return. The detailed
[interval/ranking table](../string-key-derivation.md) keeps those ranges.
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

Nine supported completed shape attempts: three each at 1M, 2M and 8M. Three 16M attempts were refused: supported witness arithmetic in their prefixes, undecided full-run predictions, no successful result. [Individual results](../string-key-result.md) and [post-hoc capacity omission](../string-key-post-mortem.md). Freeze 73f0ef039a95b02ad1711c28d2570e9b616f4162.

Stage 1 adds six completions at 1M/8M and three cancellations at 8M. All six output capacities matched (46137344 and 369098752 bytes). Cancellation retained whole-process H=922882240 ±196608 at shrink and unregister; named state 922877960. This does not supply missing 16M completion evidence.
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

For varying Utf8 COUNT at G=16000000, N=16000000 and T=ceil(N/8192)=1954.
**Derived named-buffer bytes:** original 447999968; all owned copies 448007780;
their construction overlap 896007748. At G=16000000, values occupy 383999964 bytes per full input. Original i32
offsets occupy 64000004 bytes; copied offsets occupy 64007816 bytes.
No validity buffer is constructed. Copy capacity equality is checked by verify_owned.
The original stays alive until all copies are built and checked. It is then
dropped; copies remain alive through aggregation. These numbers exclude metadata
and are not total input-consumer charges. **Unknown:** a contractual metadata
bound. Stage 6 selects input s=196608 as a **measured startup candidate**.
The retained construction grant is **derived** as 898104900 bytes, including the
unchanged 1 MiB padding on each original/copy grant. Factor-one charge is
**derived conditional arithmetic**: 898301508 bytes with that candidate.
This is not a measured payload total or a contractual all-times bound.
Per-run coverage, including refusals and cancellation, belongs in the Stage 6
result report. No completed-run result is inferred from a partial trace.

Stage 6 measured this input at 16M groups; split runs refused and are partial.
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
