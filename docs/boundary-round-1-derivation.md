# Boundary round 1: source derivation

Status: prospective source arithmetic, before any boundary measurement.
PR #13 starts from PR #12 at 6367810b98b9ad1a0ecfaeb49bf06de02e934493.
No new coefficient below is fitted to a measurement.

## Conditions and notation

DataFusion 55.2.0; Arrow 59.3.2; hashbrown 0.17.1; Rust 1.97.1.
The target is Linux aarch64, little endian, eight-byte NEON control groups.
The DataFusion tag source commit is
500744d5c25499055e3b2ca46b022bc425989203. Dependency sources, not main, are used.

G is the number of distinct output groups. N=16000000 is the input row count.
n=8192 is the capacity of a full batch's group-index vector. b is the OLD
bucket count at the last table doubling. Selected pairs are
(G,b)=(1000000,1048576) and (2000000,2097152).
q is the current bucket count. K and C are vector capacities, not lengths.
P0 is the input reservation at the sampler baseline. R=pool−P0.
H=allocator−baseline allocator is **whole-process growth**, not aggregate memory.
Container bytes count requested allocation layouts, not resident physical pages.

All fixtures use owned input batches, one partition, Single aggregate mode,
no ordering, filter, distinct aggregate or limit. Output batch target is N.
Only S1 enables temporary files. No actual spill is within this round.
Keys arrive in group-number order, repeated until N rows. The first key is
row_index modulo G. S2 substitutes NULL for group zero, keeping G total groups.
S4/S6 add a separately materialized second key equal to group_number+1.
S5/S6 add non-null Float64 value=group_number modulo 127. Thus AVG is exact
on these integer-valued inputs. S6 sums the first key. Changes in input schema
are necessary consequences of these shapes; their buffers are in the baseline.

## Pinned source index

Paths in this table are within the named crate's `src/`. Statements in the
table are **read from source**. Algebra below is **inferred from those sources**.

| ID | Version, file, function and lines | Read from source |
|---|---|---|
| F | physical-plan 55.2.0, aggregates/group_values/mod.rs, new_group_values, 128–224 | One primitive key selects the specialized primitive implementation. Several supported primitive keys select GroupValuesColumn. Schema nullability does not select the single-key implementation. |
| P | physical-plan, aggregates/group_values/single_group_by/primitive.rs, new/intern/size/emit, 122–239 | Table entry is (usize,u64). Null group has a separate index and a value-vector slot, not a table entry. Report is usable table capacity times 16 plus key-vector allocation. Emit All moves the values; actual nulls create an output validity bitmap. |
| A | physical-plan, aggregates/aggregate_hash_table/common.rs, aggregate_batch_inner 188–213, emit 225–268, memory_size 271–287 | Intern keys, then update accumulators. Report adds key storage, each accumulator size and group-index vector capacity. |
| T | physical-plan, aggregates/single_stream.rs, reservation_size_for_table 393–407, handle_reading_input 438–479, handle_producing_output 665–697 | Reservation changes after a whole batch. Spill context adds four bytes per building group. Output survives table destruction and release. |
| C | functions-aggregate 55.2.0, count.rs, update_batch 641–664, evaluate 700–707, size 777–778 | COUNT uses a Vec<i64>, reports eight bytes per capacity slot, moves it on Emit All. |
| V | functions-aggregate 55.2.0, average.rs, factory 377–385, AvgGroupsAccumulator 911–1000, evaluate 1002–1040, size 1136–1144 | Float64 AVG has count and sum vectors. It resizes count before sum. Size includes both capacities AND two Vec headers. Non-null evaluation collects sums.into_iter().zip(counts).map(...) into a result vector. |
| U | functions-aggregate-common 55.2.0, aggregate/groups_accumulator/prim_op.rs, update_batch 89–113, evaluate 118–123, size 192–194; accumulate.rs, NullState 134–189, build 297–326 | Primitive SUM uses one value vector. No-null, unfiltered SUM/AVG retain the All null state without a bitmap allocation. |
| M | physical-plan, aggregates/group_values/multi_group_by/mod.rs, fields 174–264, new 280–294, vectorized intern 455–505, collect context 522–591, append 595–614, equality 628–710, collision insertion 748–833, size 1163–1165, emit 1180–1198 | Multi-key storage has a 16-byte hash entry, key columns, hashes and scratch vectors. The report includes columns, map_size and hash vector, but excludes scratch vectors and collision lists. Table insertion precedes column appends. |
| Q | common 55.2.0, utils/proxy.rs, HashTableAllocExt::insert_accounted 158–185 | map_size initially adds 16 entries; later it adds old usable capacity. It is not actual table allocation size. |
| K | physical-plan, aggregates/group_values/multi_group_by/primitive.rs, new 58–65, vectorized_append 207–254, size/build 260–279 | Each non-null primitive column owns a Vec. Emit All transfers that allocation to an Arrow array. No null bitmap is built for non-null columns. |
| H | hashbrown 0.17.1, raw.rs, bucket_mask_to_capacity 182–190, TableLayout 201–235, resize_inner 2885–2956; control/group/neon.rs 14–21 | Usable capacity is 7q/8 at these sizes. A 16-byte entry table allocates 17q+8. During resize old and new tables coexist until rehash finishes. |
| R | Rust 1.97.1, alloc/src/raw_vec/mod.rs, grow_amortized 502–532; alloc/src/vec/mod.rs, resize 3522, extend_with 3648 | Vec capacity grows to max(twice old capacity, required). Reallocation need not move. |
| E | Rust 1.97.1, core/src/result.rs, FromIterator 2111 onward; core/src/iter/adapters/mod.rs, GenericShunt 209–238; zip.rs, SourceIter/InPlaceIterable 460–481; alloc/src/vec/in_place_collect.rs, from_iter_in_place 249–334 | Result collection and Zip forward the left input allocation. Equal-size Float64 output can reuse the sums vector and its capacity. |
| B | Arrow buffer 59.3.2, builder/null.rs, new 72–79, materialize 233–246; builder/boolean.rs, new 59–63; buffer/mutable.rs, with_capacity 131–150 | Output validity starts with G bits, rounded to the Arrow allocation alignment. Buffer capacities survive array construction. |

Full DataFusion source links use
https://github.com/apache/datafusion/tree/500744d5c25499055e3b2ca46b022bc425989203 .
Crate name prefixes above abbreviate `datafusion-`. The source hash manifest
in the freeze identifies the exact local copies and Rust library sources.

## Single-key parametric arithmetic

This is a conditional formula for a family, not all fixed-width aggregates.
Let w be key width, a the total bytes per group-capacity slot in accumulator
vectors, j the accumulator headers counted by size() but not separate buffers,
and t=1 if a spill context exists. At a general stable state use the individual
vector capacities: `14q + wK + sum(width_i*C_i) + j + 8n + 4tG`.
Terms come respectively from P/H, P/R, C/V/U/R, V, A and T.

At the selected last growth, all these vector capacities equal b. Immediately
before growth, the last completed batch contains 7b/8 groups. Therefore:

* Rw = (14+w+a)b + j + 8n + 4t(7b/8).
* Named containers at old/new table overlap = (51+w+a)b + 8n + 16.
* Largest completed-query reservation = (28+w+a)b + j + 8n + 4tG.
* Retained result = sum of capacities of emitted buffers, plus any bitmap.

The 51b+16 term is `(17b+8)+(34b+8)`, not a fitted multiplier.
AVG's j=48 reports two 24-byte Vec headers. Those headers are fields within
the accumulator object, not extra allocations backing the two vectors.
Other object/header allocations are outside this named-container inventory.

| Shape | w | a | j | Rw | Containers at table overlap | Largest R | Held result buffers |
|---|---:|---:|---:|---|---|---|---|
| Anchor | 8 | 8 | 0 | 30b+8n | 67b+8n+16 | 44b+8n | 16b |
| S1 spill context | 8 | 8 | 0 | 67b/2+8n | 67b+8n+16 | 44b+8n+4G | 16b |
| S2 actual NULL | 8 | 8 | 0 | 30b+8n | 67b+8n+16 | 44b+8n | 16b+64*ceil(G/512) |
| S3 Int32 | 4 | 8 | 0 | 26b+8n | 63b+8n+16 | 40b+8n | 12b |
| S5 COUNT+AVG | 8 | 24 | 48 | 46b+8n+48 | 83b+8n+16 | 60b+8n+48 | 24b |

Ratios are each row's container expression divided by its Rw expression.
Leading ratios are 67/30, 2, 67/30, 63/26 and 83/46 respectively.
These exclude X and are not whole-process admission bounds.

S2 declaration-only with no null data has exactly the anchor arithmetic.
With actual nulls, map length is G−1 and the null slot occupies the values
vector. At the selected aligned boundary the next batch fills one map slot
before resizing, instead of resizing on its first row. Pre-batch R is unchanged.
The output bitmap is new during handoff, not a growing key-state bitmap.
Different null frequency/order could shift the alignment; it is not covered.

AVG's internal count buffer is consumed during output evaluation. Under E,
the averages retain the Float64 sum buffer. Result storage is key+COUNT+AVG,
three eight-byte vectors of capacity b. This is a source specialization claim,
not a reuse of a previous measured bytes-per-group value.

## Multi-key branch and S6 prediction

A single b,n-only additive rule does **not** cover both implementations.
M owns per-row hashes, append indices, comparison indices, comparison bitmaps
and possible collision lists. Their capacities depend on which rows match.
Its table accounting also differs from P. These are explicit boundaries.

Conditional direct formula: no two distinct tuples have the same full hash;
groups arrive first in increasing order; key and accumulator capacities at
the chosen table growth equal b; n is a full batch. Let W be total key width,
A total accumulator vector width and J their reported header bytes.

Q first reserves 16 entries, giving q=32 and usable capacity 28, but records
only 16*16=256 bytes. The deficit is 192 bytes. Subsequent doublings preserve
it: map_size=14q−192. At the last new-group pass, hashes and group indices
each retain 8n bytes, append-row indices retain 8n bytes, and equality and
collision buffers have not been populated. Thus:

* Rw = (14+W+A)b + 16n − 192 + J.
* Containers = (51+W+A)b + 24n + 16.
* Largest R = (28+W+A)b + 16n − 192 + J.

| Shape | W | A | J | Rw | Containers | Largest R | Held buffers | Leading ratio |
|---|---:|---:|---:|---|---|---|---|---|
| S4 Int64,Int64; COUNT | 16 | 8 | 0 | 38b+16n−192 | 75b+24n+16 | 52b+16n−192 | 24b | 75/38 |
| S6 Int64,Int32; COUNT,SUM,AVG | 12 | 32 | 48 | 58b+16n−144 | 95b+24n+16 | 72b+16n−144 | 36b | 95/58 |

S6 is substituted into this branch formula, not extrapolated from S4 data.
The conditional substitution predicts S6 before either shape runs.
The unconditional formula is an **edge**: source inspection does not prove
collision freedom for these tuples. The seed is fixed (aggregates/mod.rs,
AGGREGATION_HASH_SEED 233–235), but that is not an injectivity proof.
If collisions occur, map entries count hashes rather than groups; scratch
and collision-list allocations can grow. Their unreported capacities must
be added. Numeric forecasts above are explicitly conditional, not exact
unconditional bounds. The diagnostic does not patch or inspect private state.

## Growth order, ranking and handoff

Read from P/A/M/V: map growth happens during key interning. Primitive keys
append after their map entry. Multi-key columns append after all context-map
inserts for a batch. COUNT resizes after key interning. AVG resizes count then
sum. No earlier Vec realloc is claimed to overlap a later call after return.

Inferred ranking under the stated capacities: the last old/new map overlap
has the largest named-container minus reported-size gap. A vector realloc
has a range from the completed new allocation to old+new while moving.
Earlier vector doublings and earlier table doublings are smaller at these G.
Repeated-key multi-column comparisons retain index/bitmap scratch after the
last growth; they add batch-scale terms, not the last table's O(b) overlap.
Without collision freedom this ranking is not an unconditional theorem.

Handoff is emitting a batch whose buffers outlive the aggregate's reservation.
P/K/C/E move or reuse the listed buffers. T later destroys the table and
returns the reservation. The output remains in the collector until dropped.
S2 additionally constructs its validity bitmap. These requested buffer sizes
are exact under the source/capacity conditions. Other live process objects,
allocator retention and the cgroup's charged pages are not these quantities.

## Judgment and unknowns

The witness is still the first maximum H−R among ordinary samples before
the first recorded pool decrease. A 5 ms sampler might miss a short table
overlap. That is a prediction about observation, not something source proves.
An alternative witness is a later stable state; its containers replace 51b+16
by 34b+8. The checker never changes the selector to match expected numbers.

Other process growth X has no source-derived bound here. [0,857782] bytes is
only the earlier **measured tolerance**, reused unchanged. No earlier residual
point, ratio or result-byte constant is reused. Counter uncertainties add
between baseline and witness; they do not silently cancel.

Whole-process or physical peaks, actual sampling coverage, collision freedom,
and no-spill execution are not established by this derivation. S1 spill
capability is not evidence that spilling happened. Each run must report that
separately. Predictions and measured verdicts remain separate documents.
