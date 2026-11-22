# Utf8 keys: source derivation, frozen before measurement

Source base: Savu `e6e9004`, DataFusion **55.2.0**, Arrow **59.3.2**,
hashbrown **0.17.1**, foldhash **0.2.0**, Rust **1.97.1**, Linux aarch64,
little-endian NEON. No DataFusion patch. Preserve this document after its
preregistration push; later corrections belong in a separate post-mortem.

Query: `SELECT key, COUNT(*) FROM t GROUP BY key`. Plain non-null Utf8 input.
Group numbers are **zero based**, `row_index % groups`. Case A encodes that
number as 16 zero-padded decimal ASCII bytes. Case B appends `group % 17`
ASCII `x` bytes. The prefix makes every group distinct. There are 16M rows,
one partition, owned batches of 8,192 rows and no temporary files. The
execution/output batch target remains 16M.

**S** means read from the cited source. **I** means derived arithmetic or
layout inference. **J** means a choice needed to predict a sampled event.
No Int64 table layout, key storage, per-row buffer, observed capacity pattern,
ratio, residual point or output bytes-per-group value is reused. All are
derived below. Only measurement properties and the explicitly empirical
`[0, 857782]` tolerance for unexplained growth are reused, from
[the frozen scale procedure](scale-prediction.md#primary-witness-and-acceptance)
and [the recorded counter envelope](relative-step-check.md).

## Pinned source index

All references are file, function and line in the stated version, not main.
The [source manifest](evidence/string-key/source-files.sha256) covers 19
files checked against cached crate archives and the Linux build's files.

| ID | File, function, lines | Relevant source fact |
|---|---|---|
| S1 | [physical-plan 55.2.0, `aggregates/group_values/mod.rs`](https://docs.rs/crate/datafusion-physical-plan/55.2.0/source/src/aggregates/group_values/mod.rs), `new_group_values` 136–182 | One Utf8 group column selects `GroupValuesBytes<i32>`, not the primitive, row or Utf8View implementation. |
| S2 | [physical-plan, `aggregates/group_values/single_group_by/bytes.rs`](https://docs.rs/crate/datafusion-physical-plan/55.2.0/source/src/aggregates/group_values/single_group_by/bytes.rs), struct/new 31–43, `intern` 48–72, `size` 75–76, `emit` 87–120 | Owns `ArrowBytesMap<i32,usize>` and group count. Clears/pushes the shared group-index Vec. Reports map size plus its own struct size. Full emit takes the map and moves its output. |
| S3 | [physical-expr-common 55.2.0, `binary_map.rs`](https://docs.rs/crate/datafusion-physical-expr-common/55.2.0/source/src/binary_map.rs), struct/new 210–256, `take` 261–264, `insert_if_new_inner` 338–475, `size` 546–550, Entry 579–599 | Separate hash table, bytes, offsets and per-batch hashes. Initial table requests 128 entries; map counter starts at zero. Bytes start at 8,192; offsets start `[0]`. Long-key insertion appends bytes and offset before table insertion. Inline cutoff is `size_of::<usize>()`. |
| S4 | [common 55.2.0, `utils/proxy.rs`](https://docs.rs/crate/datafusion-common/55.2.0/source/src/utils/proxy.rs), `VecAllocExt::allocated_size` 109–110, `HashTableAllocExt::insert_accounted` 158–184 | Reports Vec capacity × element width. At full table, adds old usable capacity × entry size, then reserves that many additional entries. |
| S5 | [hashbrown 0.17.1, `raw.rs`](https://docs.rs/crate/hashbrown/0.17.1/source/src/raw.rs), `capacity_to_buckets` 104–163, `bucket_mask_to_capacity` 182–190, `TableLayout` 201–235, `RawTable` 557–580, `resize_inner` 2885–2956 | Usable capacity is 7q/8 at these sizes. Layout includes buckets plus control bytes. Resizing explicitly allocates a new table, reinserts, swaps, then frees the old table. |
| S6 | [hashbrown, `control/group/mod.rs`](https://docs.rs/crate/hashbrown/0.17.1/source/src/control/group/mod.rs) 24–33, [`neon.rs`](https://docs.rs/crate/hashbrown/0.17.1/source/src/control/group/neon.rs) 14–21 | This target uses an eight-byte control group. |
| S7 | [Rust 1.97.1, `alloc/src/raw_vec/mod.rs`](https://github.com/rust-lang/rust/blob/1.97.1/library/alloc/src/raw_vec/mod.rs), `grow_amortized` 502–532; `alloc/src/vec/mod.rs`, `append_elements` 2930–2939, `extend_from_slice` 3556, `extend_with` 3648; `vec/spec_extend.rs` 50–57 | Vec growth selects max(double old capacity, required capacity), with a small initial minimum. Byte slices reserve before copying. Resize reserves before extending. This is a pinned implementation, not a timeless Vec API promise. |
| S8 | [functions-aggregate 55.2.0, `count.rs`](https://docs.rs/crate/datafusion-functions-aggregate/55.2.0/source/src/count.rs), struct/new/update 624–670, evaluate 700–707, size 777–778; [common `heap_size.rs`](https://docs.rs/crate/datafusion-common/55.2.0/source/src/heap_size.rs) 238–245 | One Vec of Int64 counts, resized to group count, reported by capacity. No null tracker. Output moves values. |
| S9 | [physical-plan, `aggregates/aggregate_hash_table/common.rs`](https://docs.rs/crate/datafusion-physical-plan/55.2.0/source/src/aggregates/aggregate_hash_table/common.rs), new 113–148, evaluate 154–179, update 188–213, output 225–268, memory size 271–287, start output 341–349, accumulator fields 357–374, argument evaluation 538–559 | Intern keys before updating COUNT. Report key store, COUNT and group-index capacity. Expression arrays and metadata are separate. Output materializes all groups, then slices; group-index storage is dropped when output begins. |
| S10 | [physical-plan, `aggregates/single_stream.rs`](https://docs.rs/crate/datafusion-physical-plan/55.2.0/source/src/aggregates/single_stream.rs), state 87–158, `reservation_size_for_table` 393–407, `handle_reading_input` 438–479, `handle_producing_output` 665–697 | Without spill context there is no sorting allowance. Pool update follows the whole input batch. On completion it drops table state and lowers reservation before returning the still-live batch. |
| S11 | [physical-expr-common `binary_map.rs`](https://docs.rs/crate/datafusion-physical-expr-common/55.2.0/source/src/binary_map.rs), `into_state` 485–525; [Arrow buffer 59.3.2 `buffer/immutable.rs`](https://docs.rs/crate/arrow-buffer/59.3.2/source/src/buffer/immutable.rs), `from_vec` 128–132; [`mutable.rs`](https://docs.rs/crate/arrow-buffer/59.3.2/source/src/buffer/mutable.rs), `From<Vec>` 879–895; [`scalar.rs`](https://docs.rs/crate/arrow-buffer/59.3.2/source/src/buffer/scalar.rs) 213–218; [expr-common `groups_accumulator.rs`](https://docs.rs/crate/datafusion-expr-common/55.2.0/source/src/groups_accumulator.rs), `take_needed` 42–48 | Offsets, bytes and counts move into output buffers without copying or shrinking their Vec capacities. No validity buffer without nulls. |
| S12 | [common `hash_utils.rs`](https://docs.rs/crate/datafusion-common/55.2.0/source/src/hash_utils.rs) 26–42; [foldhash 0.2.0 `fast.rs`](https://docs.rs/crate/foldhash/0.2.0/source/src/fast.rs), `FixedState` 213–215; [physical-expr `expressions/column.rs`](https://docs.rs/crate/datafusion-physical-expr/55.2.0/source/src/expressions/column.rs), `evaluate` 121–123 | Hasher state is one u64. A column expression shares the input array; it does not copy the key values. |

## Inventory and accounting

Let q be buckets, G live groups, D byte-vector capacity in bytes, O offset
capacity in i32 elements, C count capacity in i64 elements, h hash capacity
and n group-index capacity. Capacities below are requested Rust allocation
sizes, not committed physical pages, malloc usable size or cgroup charge.

| Owned storage | Growth and coexistence | Size reported to pool | Included in named containers? |
|---|---|---|---|
| Hash table of Entry<i32,usize> | Initial q=256 (224 usable); doubles when full. Old/new coexist through rehash [S3–S6]. | `28q − 7168` after growth; initially zero [S3, S4]. | Yes: `33q+8` for each live table. |
| Key bytes, Vec<u8> | Starts 8192, then doubles as lengths exceed capacity [S3, S7]. A moving realloc may temporarily retain old storage; an in-place realloc need not. | D [S3]. | Yes. |
| Offsets, Vec<i32> | Starts one zero; one push per new group, including terminal offset. Pinned Vec growth; old/new overlap only within realloc [S3, S7]. | 4O [S3, S4]. | Yes. |
| Hashes, Vec<u64> | Clear/resize to each input batch before insertion. Reused, not shrunk. Capacity 8192 after first full batch [S3:348–355, S7]. | 8h [S3, S4]. | Yes. |
| Group indexes, Vec<usize> | Clear, then one push per input row. Reused, not shrunk while building [S2, S9]. | 8n [S9]. | Yes. |
| COUNT, Vec<i64> | Resize after all batch keys are interned. Realloc is separate from key-byte/offset/table growth [S8, S9]. | 8C [S8]. | Yes. |
| Inline key/null storage | Entry contains offset or inline word, length, hash and payload. Cutoff eight bytes; both cases are longer. `null` is None; no allocated bitmap [S3, S11]. | Part of table/struct above. | No extra buffer. |
| Key-store box and COUNT box | Fixed object layouts, not group-sized buffers [S2, S3, S8]. | Key-store struct 160; COUNT reports only Vec heap bytes. | No: fixed headers stay in X; alternative below includes 184 bytes. |
| Accumulator/argument vectors, evaluated arrays, schemas, expressions, metrics | `accumulators`, each `arguments`, nested evaluated argument/group arrays and the materialized output's ArrayRef vector are also owned/referenced [S9]. COUNT's expression may materialize an argument array; input key arrays are shared [S9, S12]. | Not included in the building-state sum except the named state above [S9:271–287]. | No: explicitly inventoried but not fully byte-counted; left in X. Their exact combined whole-process size is not predicted. |
| Spill/sort buffers | Spill context absent under disabled temporary files [S10]. | No sort allowance [S10]. | Not allocated on the predicted successful path. Refusal/alternate plan is a result, not silently excluded afterwards. |

**I:** Entry has u64 hash, usize offset, i32 length and usize payload, giving
32-byte stride and eight-byte alignment on this target [S3:584–599]. Table
storage is therefore `32q+q+8=33q+8` [S5, S6]. The initial 224 usable entries
are never added to `map_size`: its later increments telescope to
`32*(7q/8−224)=28q−7168` [S3, S4]. This omission is source-derived, not a fit.

**I:** The map header is 152 bytes: 32-byte table handle, 8-byte size counter,
three 24-byte Vec descriptors, eight-byte hasher, 24-byte optional null pair,
one-byte output enum plus padding. GroupValues adds one usize, making 160
[S2, S3, S5, S12]. The diagnostic's tiny layout test checks this concrete
source-layout premise on both targets; it runs no SQL or memory sampling.

Thus the building-state reported size and stable named buffers are:

```text
reported = 28q − 7168 + D + 4O + 8C + 8h + 8n + 160
buffers  = 33q + 8    + D + 4O + 8C + 8h + 8n
```

H is **whole-process** allocator growth above baseline, R is pool growth above
baseline, and X=H−named buffers. The inventory is not a claim that every byte
held by the aggregate is in the formula. Its excluded metadata and expression
storage are explicit above. Source does not prove the empirical tolerance for X.

## Capacity derivation and growth-event ranking

**I from S3, S7:** unique key bytes after g groups are
`A(g)=16g` and `B(g)=16g+136*floor(g/17)+r(r−1)/2`, r=g mod 17.
Byte capacity is the next power of two at least this sum, with minimum 8192.
Offset capacity is the next power of two at least g+1 (small minimum four).
COUNT capacity follows the pinned resize policy at batch ends. No observed
capacity pattern is used. The two per-row vectors settle at 8192 elements.

**S:** hash batch → for each new key append bytes → append offset → insert
table entry (possibly rehash) → append group index → after all keys update
COUNT → update reservation [S2–S4, S8–S10]. Old key-byte storage cannot survive
its realloc call into a subsequent offset/table realloc; these overlaps must
not be added as though simultaneous. Table rehash has explicit simultaneous
allocations; vector realloc has a range, not an exact physical-overlap claim.

**I:** For all scheduled sizes, final old bucket count b is given in the
prediction table, `7b/8 < groups < b`. The last table doubling starts at
group `7b/8+1`; its preceding batch ends exactly at `7b/8`. At that event
O=C=b, h=n=8192, D=16b in A and D=32b in B. Appending that key does not
grow another buffer. The reported reservation still describes the old table.

```text
A: R = 56b + 124064; named overlapping buffers = 127b + 131088
B: R = 72b + 124064; named overlapping buffers = 143b + 131088
Both: table-event gap = 71b + 7024
```

The [integer arithmetic helper](evidence/string-key/arithmetic.rs) enumerates
the source capacity transitions, not DataFusion execution. Its
[event table](evidence/string-key/source-event-ranges.tsv) records, for each
case/size/kind, the group triggering the largest upper debt, previous batch's
R, container lower/upper endpoints and upper debt. It asserts last-table
dominance over every enumerated vector-growth event and held output.

| Event | Largest upper debt for these sizes | Why it cannot overtake last table |
|---|---|---|
| A key bytes or COUNT | `21b+7016` | Separate reallocation intervals; both endpoints considered. |
| B key bytes | `37b+7016` | Includes old plus new byte storage, rather than assuming in-place growth. |
| B COUNT | `13b+7016` | Key-byte growth has finished at this boundary. |
| Either offsets | `9b+7016` | Terminal-offset growth occurs at a different group from table growth. |
| Earlier table doubling | At most `71b/2+7024` | Same freshly derived layout, half the bucket count. |
| Startup | Named buffers below 2 MiB | At most 8192 groups, table at most 16384 buckets, byte capacity at most 262144; add conservative vector overlaps [S3–S9]. |
| Result, after reservation release | A: 28b; B: 44b | Named output capacity only [S8, S11]; metadata is still in X. |

Every nonzero vector-overlap interval in the event table is **weak** under
the specified 2%-of-midpoint rule. We retain those ranges. They do not widen
the primary map-overlap prediction: both map allocations explicitly coexist,
and even the conservative vector upper endpoints have smaller derived debt.

## Output and reservation peaks

**S/I:** full emit moves byte and offset Vecs into a Utf8 array; COUNT moves
its Int64 Vec. `Buffer::from_vec` preserves the original allocation layout
and capacity [S8, S11]. No key values are copied or shrunk. The temporary
replacement empty map allocated by `take` is destroyed with the finished table
[S2, S3, S9, S10]. It is not an additional retained result buffer.

Named retained output capacity is A `16b+4b+8b=28b`, B `32b+4b+8b=44b`.
Logical value/offset/count bytes are `A(G)+12G+4` or `B(G)+12G+4`.
These are distinct exact source quantities. Whole-process end H is **not
predictable from source alone**: unrelated allocations can grow or shrink.
The secondary prediction chooses H at least the logical byte floor, not
equality with retained capacity or an aggregate-only counter.

Largest query R is A `84b+124064`, B `100b+124064` [reported formula above].
The fixture reserves original and copied input concurrently before dropping
the original. Source in the diagnostic `run` and `string_keys::Case` gives:

```text
V = floor(16000000/G)*bytes(G) + bytes(16000000 mod G)
P0 = V + 4*(16000000+1954) + 1048576
Poriginal = V + 4*(16000000+1) + 1048576
full pool peak = P0 + max(Poriginal, maximum query R)
```

Each input copy owns exact-sized bytes and offsets. The ownership validator
checks both buffers, disjointness, original drop and equal values before
sampling. The original and copy reservation differ by the additional terminal
offsets, so `2*P0` would be the wrong setup peak here.

## Judgment calls and numerical alternatives, fixed before measurement

1. **Container inventory.** Choose the six dynamic buffer classes above;
   leave metadata/argument arrays in X. Reasonable alternative: include the
   fixed 160-byte key-store box and 24-byte COUNT box. It predicts containers
   **184 bytes higher**, with unchanged R, at every primary event; the exact
   values are the `box_inventory_alternative` column in the arithmetic table.
   Neither inventory proves a whole-process residual bound. There is no
   source-derived numeric alternative bound for all X; it remains unknown.
2. **Capacity and realloc policy.** Use the pinned Vec policy for requested
   capacities; do not assume physical in-place growth. A reasonable alternative
   is in-place realloc: predict the **lower** container endpoint of each
   `bytes`/`offsets`/`count` row in the event table. A moving-realloc accounting
   model predicts the **upper** endpoint. We retain both, labelled weak, and
   rank with the upper. The primary map numbers are unchanged under either.
   Different future Rust growth policies are outside this pinned prediction,
   not an excuse to substitute observed capacities.
3. **Sampling catches the last table overlap.** Choose this as the primary
   event, subject to the unchanged selector. A reasonable alternative is that
   shorter/last overlaps are missed and the preceding table overlap is the
   selected maximum. The exact alternative R/container numbers are recorded
   below. This is a specified alternative sampling outcome, not a claim that
   every missed-last trace must select it. Source cannot determine scheduling.
4. **Held-result comparison.** Choose the logical output floor for end H.
   A reasonable stronger alternative compares it against full retained value
   capacity. The exact two numbers for every case/size are in the prediction
   table (`logical floor` versus `retained capacity`). Neither is a theorem
   about whole-process baseline-subtracted H.

| Case | Groups | Alternative: preceding-table R | Alternative: containers |
|---|---:|---:|---:|
| A | 1000000 | 29484192 | 66715664 |
| A | 2000000 | 58844320 | 133300240 |
| A | 8000000 | 235005088 | 532807696 |
| A | 16000000 | 469886112 | 1065484304 |
| B | 1000000 | 37872800 | 75104272 |
| B | 2000000 | 75621536 | 150077456 |
| B | 8000000 | 302113952 | 599916560 |
| B | 16000000 | 604103840 | 1199702032 |

Other procedure choices are retained, not hidden: use the empirical X
tolerance rather than a source bound (source-only alternative: X has no
numeric bound, so full H acceptance is not predictable); compare the full
pool peak rather than just the query window (both exact numbers are below);
add baseline and witness counter errors rather than assume cancellation
(alternative interval is narrower by twice the baseline error bound). No
unknown is filled with a number from earlier query measurements.

## Permitted tiny checks and remaining limits

Exactly one check per case ran before freezing: 48 rows, 19 groups, eight-row
owned batches, sampling disabled. Every key and count was validated, including
all 17 filler lengths. Both exited 0. [A](evidence/string-key/tiny-a/stderr.log)
and [B](evidence/string-key/tiny-b/stderr.log) record plain Utf8 output, a naming
projection, one Single aggregate and one source partition. The internal key
implementation is inferred by that schema and factory S1, not printed by
DataFusion as a runtime private type. Tiny allocation/pool log values were
not used to derive or adjust predictions. No sampled string query or query at
a predicted size preceded freezing.

The source identifies an exact conditional event and requested storage. It
does not establish a process memory bound, sample timing, allocator physical
overlap, cgroup charge, residual attribution or behavior for other Utf8 lengths,
nulls, orderings, collations, views, spilling or concurrent partitions.
