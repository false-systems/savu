# COUNT plus SUM: source-only derivation

**Frozen before any sampled COUNT+SUM run or any COUNT+SUM run at a predicted
size.** Later corrections belong in a separate, explicitly post-hoc report.
Source base: Savu `08598ee`, DataFusion **55.2.0**, Arrow **59.3.2**, hashbrown
**0.17.1**, Rust **1.97.1**, Linux aarch64 little-endian with NEON.

Query: `SELECT key, COUNT(*), SUM(key) FROM t GROUP BY key`.
Input: 16,000,000 non-null Int64 keys, value `row_index % groups`, one
partition, owned batches of 8,192 rows. Temporary files are disabled.
Execution output batch setting is 16,000,000. These are experimental
conditions, not general restrictions imposed by the library.

## Independence and terminology

**S** means read from the pinned source cited below. **I** means arithmetic
or an inference under stated conditions. **J** marks a judgment needed to
turn source facts into a prediction of a sampled event.

No earlier residual, ratio or held-output bytes-per-group value is used in
the derivation. The hash-table layout, key-vector and group-index analysis
reuse the source inventory in [the earlier source section](relative-step-check.md#4-what-the-pinned-source-explains),
but each is rechecked below against the pinned files. The second aggregate
does not change their types or the interning loop [S3, S4]. The sampler,
baseline subtraction, recorded error bounds and witness selection reuse
[the frozen scale measurement procedure](scale-prediction.md#primary-witness-and-acceptance).
The only reused numerical tolerance is **[0, 857,782] bytes** for unexplained
whole-process growth. It is a measured envelope, **not source-derived**.

Let q be the current number of hash buckets, G the number of groups, and
K, C, S the capacities in elements of the key, COUNT and SUM vectors.
Let n be the group-index capacity in elements. Bytes below are requested
container allocation bytes, not RSS, allocator fragmentation or cgroup charge.
The container inventory is the persistent state included by
`AggregateHashTable::memory_size`, with the hash table's actual allocation
substituted for its reported estimate [S3, S4, S7]. It excludes expression
temporaries, object headers, plans, runtime and collector metadata. These
are explicitly left in X, not silently claimed to be zero.

H is whole-process allocator growth above the pre-query baseline. R is pool
growth above the same run's pool baseline. X = H minus the named containers.
X is not independently measured or assigned a predicted point value.

## Pinned source index

All line numbers refer to the crate version named here, not main.

| ID | Pinned file, function and lines | Source fact |
|---|---|---|
| S1 | [datafusion-functions-aggregate 55.2.0, `sum.rs`](https://docs.rs/crate/datafusion-functions-aggregate/55.2.0/source/src/sum.rs), `downcast_sum!` 78–85, `Sum::return_type` 232–235, `create_groups_accumulator` 304–320 | Int64 SUM returns Int64; non-distinct SUM uses `PrimitiveGroupsAccumulator` with wrapping addition. |
| S2 | [aggregate-common 55.2.0, `aggregate/groups_accumulator/prim_op.rs`](https://docs.rs/crate/datafusion-functions-aggregate-common/55.2.0/source/src/aggregate/groups_accumulator/prim_op.rs), struct 41–59, `new` 67–74, `update_batch` 89–113, `evaluate` 118–123, `size` 192–194 | SUM owns one native-value Vec and NullState. It resizes the Vec before accumulating, reports capacity × native width plus null-state size, and moves values into output. |
| S3 | [physical-plan 55.2.0, `aggregates/aggregate_hash_table/common.rs`](https://docs.rs/crate/datafusion-physical-plan/55.2.0/source/src/aggregates/aggregate_hash_table/common.rs), `new` 113–148, `aggregate_batch_inner` 188–213, `memory_size` 271–287 | One common group-key store and index vector serve all accumulators. Intern all batch keys first, then update each accumulator in expression order. Sum their sizes with key-store and index-vector sizes. |
| S4 | [physical-plan 55.2.0, `aggregates/group_values/single_group_by/primitive.rs`](https://docs.rs/crate/datafusion-physical-plan/55.2.0/source/src/aggregates/group_values/single_group_by/primitive.rs), struct 103–118, `new` 122–129, `intern` 138–181, `emit` 192–239 | Map entries are `(usize,u64)`. Lookup/insertion precedes key push; index push follows. Key Vec starts at 128 elements. Reporting uses usable map capacity, not bucket count. Non-null output has no key bitmap. |
| S5 | [aggregate-common 55.2.0, `aggregate/groups_accumulator/accumulate.rs`](https://docs.rs/crate/datafusion-functions-aggregate-common/55.2.0/source/src/aggregate/groups_accumulator/accumulate.rs), `SeenValues::get_builder` 64–83, `NullState::new/size` 134–145, `accumulate` 164–189, `build` 297–326 | NullState starts as `All`, costing zero heap bytes. With no filter and zero nulls it stays `All`. `build` returns no validity buffer. The allocating bitmap branch is not reached here. |
| S6 | [functions-aggregate 55.2.0, `count.rs`](https://docs.rs/crate/datafusion-functions-aggregate/55.2.0/source/src/count.rs), `CountGroupsAccumulator::new/update_batch` 641–664, `evaluate` 700–707, `size` 777–778; [common 55.2.0, `heap_size.rs`](https://docs.rs/crate/datafusion-common/55.2.0/source/src/heap_size.rs), Vec implementation 238–245 | COUNT owns an Int64 Vec, resizes to G and reports capacity × 8. Output moves that Vec and has no validity bitmap. |
| S7 | [hashbrown 0.17.1, `raw.rs`](https://docs.rs/crate/hashbrown/0.17.1/source/src/raw.rs), `bucket_mask_to_capacity` 182–190, `TableLayout::calculate_layout_for` 201–235, `reserve_rehash_inner` 2739–2790, `resize_inner` 2885–2956 | At these sizes usable capacity is 7q/8. A full insertion-only table grows; new allocation and old allocation coexist through reinsertion, then swap/free. |
| S8 | [hashbrown 0.17.1, `control/group/mod.rs`](https://docs.rs/crate/hashbrown/0.17.1/source/src/control/group/mod.rs) 24–33 and [`neon.rs`](https://docs.rs/crate/hashbrown/0.17.1/source/src/control/group/neon.rs) 14–21 | The stated target chooses an eight-byte control group. With 16-byte entries and eight-byte alignment, requested map allocation is 17q+8. |
| S9 | [Rust 1.97.1, `alloc/src/raw_vec/mod.rs`](https://github.com/rust-lang/rust/blob/1.97.1/library/alloc/src/raw_vec/mod.rs), `grow_amortized` 502–532; `alloc/src/vec/mod.rs`, `resize` 3522 and `extend_with` 3648 | Growth chooses max(2 × old capacity, required capacity), subject to the small initial-capacity rule. Vec resize reserves before extending. This is a toolchain implementation fact, not a permanent Vec API guarantee. |
| S10 | [physical-plan 55.2.0, `aggregates/single_stream.rs`](https://docs.rs/crate/datafusion-physical-plan/55.2.0/source/src/aggregates/single_stream.rs), `reservation_size_for_table` 393–407, `handle_reading_input` 438–479, `handle_producing_output` 665–687 | Without spill context, report table state only. The reservation update follows the entire batch update. Final output can outlive a reservation reduced to zero. |
| S11 | [physical-plan 55.2.0, `aggregates/aggregate_hash_table/common.rs`](https://docs.rs/crate/datafusion-physical-plan/55.2.0/source/src/aggregates/aggregate_hash_table/common.rs), `next_output_batch_inner` 225–268; [expr-common 55.2.0, `groups_accumulator.rs`](https://docs.rs/crate/datafusion-expr-common/55.2.0/source/src/groups_accumulator.rs), `EmitTo::take_needed` 42–48 | Output materializes with `EmitTo::All`; vectors are moved, not copied. |
| S12 | [physical-expr 55.2.0, `expressions/column.rs`](https://docs.rs/crate/datafusion-physical-expr/55.2.0/source/src/expressions/column.rs), `Column::evaluate` 121–123; physical-plan `common.rs` above, `evaluate_acc_args` 538–549 | SUM(key)'s argument shares the input column. Argument metadata and COUNT's literal materialization are outside the named state-container inventory. |
| S13 | [Arrow buffer 59.3.2, `builder/boolean.rs`](https://docs.rs/crate/arrow-buffer/59.3.2/source/src/builder/boolean.rs), `new` 59–62, `capacity` 123–125, `reserve/resize` 161–177; [`buffer/mutable.rs`](https://docs.rs/crate/arrow-buffer/59.3.2/source/src/buffer/mutable.rs), `reserve` 281–289, `reallocate` 375–390 | If the null branch were reached, its bits use byte storage rounded to 64-byte capacity, growing by max(required rounded capacity, twice old bytes). Reallocation may move. This branch contributes **zero** here [S5]. |

## SUM state and unchanged common state

**S/I:** SUM contributes exactly `8S` reported and requested value-buffer bytes.
Its NullState contributes zero heap bytes throughout this non-null, unfiltered
execution, including output [S1, S2, S5]. COUNT contributes `8C` [S6].
The extra accumulator does not create a second key table or group-index vector:
the common table constructs the key store once and iterates accumulators after
one interning pass [S3]. This rechecks the reusable key/index derivation rather
than extrapolating a measured bytes-per-group number [S4].

**I, reusing only the checked layout derivation [S7, S8]:** a q-bucket map reports
`16*(7q/8) = 14q` bytes, while its requested storage is `17q+8`. Therefore,
between reallocations:

```text
reported table state = 14q + 8K + 8C + 8S + 8n
held named containers = 17q + 8 + 8K + 8C + 8S + 8n
```

These are not whole-process equalities. Constant-expression arrays, evaluator
vectors, plan objects, allocator counter settling and runtime work are in X
[S3, S12; reused measurement boundary cited above]. The reused envelope for X
is an empirical tolerance; source does not bound all those terms by it.

## Growth events and order inside a batch

**S:** evaluate expressions → intern keys (map lookup/grow, insert, key push,
index push per row) → COUNT resize/update → SUM resize/update/null dispatch →
reservation update [S3, S4, S2, S6, S10]. The tiny plan below confirms COUNT
precedes SUM in the accumulator list. No bitmap is allocated [S5].

| Event | What coexists; release point | Derived container amount / range |
|---|---|---|
| Startup/index growth | Index Vec pushes grow to n=8,192; early map and key growth can happen repeatedly in the first batch, before either accumulator has grown [S3, S4, S9]. | With at most 8,192 groups in that batch, the named-container maximum is below 1 MiB, including conservative old/new Vec overlap. No exact startup whole-process total is asserted. |
| Map b → 2b at G=7b/8+1 | Both map allocations coexist during reinsertion; all three value Vec capacities are b and index capacity n. Old map dies before the pending key push and accumulator updates [S4, S7]. | `(17b+8)+(34b+8)+24b+8n = 75b+8n+16`, exact requested bytes under the capacity assumptions. |
| Key Vec a → 2a at G=a+1 | Map already has 2a buckets. COUNT and SUM still have capacity a. Old/new key allocations may coexist inside realloc; old key storage cannot survive its return [S4, S9]. | After growth `66a+8n+8`; conservative moving-realloc upper `74a+8n+8`. |
| COUNT Vec a → 2a, same batch | Key is now 2a; SUM still a. Old key realloc is finished; map does not also resize at this boundary [S3, S4, S6, S9]. | After growth `74a+8n+8`; moving-realloc upper `82a+8n+8`. |
| SUM Vec a → 2a, same batch | Key and COUNT are both 2a. COUNT realloc is finished. SUM then checks the no-bitmap null path [S2, S3, S5, S9]. | After growth `82a+8n+8`; moving-realloc upper `90a+8n+8`. |
| Null bitmap | No null input or filter can trigger `SeenValues::Some` under this fixture [S5]. | Exactly zero. The counterfactual growth policy is in S13; no bitmap term is borrowed from a measured fit. |
| Output | Three value vectors move to arrays; map and index die when the table finishes, then reservation drops [S4, S6, S2, S10, S11]. | Named value buffers retain `8(K+C+S)` capacity bytes, at least `24G` logical value bytes. No output value-vector doubling is needed. |

The Vec ranges describe after-growth storage through a conservative transient
upper bound. In-place realloc, moving realloc and physical allocator-internal
overlap cannot be distinguished from this source alone. They must not be
reported as exact observed overlaps. Map old/new coexistence, by contrast,
is explicit in hashbrown [S7]. The process counter need not expose every
allocator-internal realloc transient; this is part of the reused measurement
boundary, not an additional fitted constant.

## Capacity assumptions and why the last table growth is predicted to win

- **S:** key Vec starts at 128; COUNT/SUM start empty; index Vec is reused
  after clearing, not shrunk each batch [S2, S3, S4, S6].
- **I from S9:** after the first full 8,192-row batch, count/sum/index capacities
  follow powers of two. Key pushes follow the same sequence from 128. With
  batch length at most n, later Vec growth doubles rather than jumping beyond
  twice the old capacity.
- **I from S4, S7:** insertion-only unique integer keys give full-table growth
  at 7q/8 groups; no deletions/tombstone cleanup alter the schedule. A single
  group key and the second accumulator leave map layout unchanged [S3, S4].
- **I:** for each chosen last old bucket count b, `7b/8` is a multiple of
  8,192. The preceding batch ends exactly there. At this point K=C=S=b,
  because G is above b/2 and below b. The preceding reservation is therefore
  `R = 14b+24b+8n = 38b+8n` [S2–S10].
- **I:** all requested final group counts satisfy `7b/8 < G <= b`. The final
  bucket count is 2b, all three value capacities remain b, and n remains
  8,192. No further value-vector or table growth is needed.
- **I:** the last table-overlap debt is `(75−38)b+16 = 37b+16`. The last Vec
  boundary before it has a=b/2. Its old reservation is `52a+8n`, while the
  largest moving-realloc upper is `90a+8n+8`; its debt is at most
  `38a+8 = 19b+8`. Earlier table events are smaller powers of two. After
  the last table resize, stable container debt is `6b+8`; held output after
  release has `24b` named bytes [growth table; S10, S11].
- **J:** predict that the sampler observes the last table overlap and that
  unrelated process growth does not overturn this ordering. Source does not
  guarantee scheduling, a sample during a resize, or an all-times bound on X.
  The frozen witness can therefore refute this *sampled-witness prediction*
  even if it misses a shorter source-level event. Never replace the witness.

Thus the derived primary container formula is **75b+65,552**, with preceding
**R=38b+65,536**, not a ratio copied from the first query. The newly derived
leading-term factor is **75/38**. No prior residual value is added to it.

## Peak reservation and result floor

**I from S2–S10:** the greatest query reservation above baseline is
`28b+24b+65,536 = 52b+65,536`. Full raw query-window pool peak adds the input
baseline P0. Fixture construction briefly owns original and copies together,
so its reservation is 2P0; this is visible in harness `run` at the two `admit`
calls, lines 304 and 318, and `drop(input)`, line 329, in
[admission_boundary.rs](../crates/savu/examples/admission_boundary.rs).
Here `P0=16,000,000*8+1,048,576=129,048,576` follows from the fixture's declared
reservation, not a fitted memory value. Full-process peak prediction is
`max(2P0, P0+52b+65,536)`. Diagnostic successful-growth callbacks record it;
the ordinary sampler still begins after original-input drop.

**I from S1, S2, S4–S6, S11:** output contains three distinct non-null Int64
value arrays: key, COUNT and SUM. Their logical values require at least
`3*8*G = 24G` bytes. Under the stated no-copy/capacity path, their retained
capacity is `24b`. This is a fresh source derivation, not the earlier output
floor with a fitted adjustment. The secondary **H >= 24G** prediction concerns
net whole-process growth while these arrays are held; changes elsewhere in
the process mean this is not itself a theorem about H.

## Permitted tiny check, before freezing

Exactly one COUNT+SUM query ran before freezing: **32 rows, seven groups,
8-row owned batches, sampling explicitly disabled**. Every output key,
count and sum was checked; exit 0. No memory samples exist in its stdout.
The preserved [plan and log](evidence/count-sum/tiny/stderr.log) show:

```text
ProjectionExec: key, count(*), sum(t.key)
  AggregateExec: mode=Single, aggr=[count(Int64(1)), sum(t.key)]
    DataSourceExec: partitions=1
```

The reservation consumer is `SingleHashAggregateStream[0]`. The new outer
projection names the unaliased SQL output columns; the original COUNT-only
SQL used an alias. Column expressions clone array references rather than
value buffers [S12]; the plan is a source-path check, not memory evidence.
The large plans must be recorded independently. No predicted-size query or
sampled COUNT+SUM query was run to choose these formulas.
