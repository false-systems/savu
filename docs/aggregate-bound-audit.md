# Aggregate bound audit — DataFusion 55.2.0

Source-only audit, 2026-11-21. **S** denotes a source fact; **I** denotes a
deduction with stated conditions. No new execution or measurement was made.
The source/archive verification and release inventory are in the
[release-ordering audit](release-ordering-audit.md).

**Conclusion (I): no whole-operator contractual step is established.** The
unrestricted aggregate must remain outside class 2. Fixed-width keys and
bounded-state accumulators admit useful component bounds under input caps,
but those are not a complete certificate for this consumer's lifetime.
In particular, output and cancellation cannot be omitted from the contract.

## 1. Which implementation, and what is accounted

**S:** The saved [rerun stderr](evidence/group-count-rerun/stderr.log), lines
8–16, identifies `SingleHashAggregateStream[0]`. It is not the legacy
`GroupedHashAggregateStream` cited in earlier reports. The migration flag
defaults to true ([common/config.rs:890][migration]);
`AggregateExec::execute_typed` and `should_use_single_hash_stream`
([aggregates/mod.rs:1183–1281][dispatch]) select this implementation for the
recorded unordered Single GROUP BY. Earlier attribution is corrected, not
treated as proof that every legacy path ran. Both implementations allocate
before checking the pool, but their release paths are materially different.

### Accounting map

**S:** Define `P = sum(accumulator.size()) + group_values.size() +
capacity(group_indices) × sizeof(usize)` for the migrated unordered table.
`AggregateHashTable::memory_size` ([common.rs:271–287][common-size]) returns
`P` while building/outputting, full materialized batch array memory while
materialized, and zero when Done. It is a report of selected state, not all
memory owned by the execution.

**S:** Reservation updates, exhaustively grouped by helper/lifecycle call in
these grouped implementations (precise release behavior is in the companion
report):

- **Single:** `reservation_size_for_table` ([single_stream.rs:393–407][s-size])
  returns `P + 4G` when spill is enabled, otherwise `P`. The `4G` is a sorting
  index allowance, not a measurement of free space. `handle_reading_input`
  updates after `aggregate_batch` at 441/452; `handle_spilling` resizes to P at
  550; preparing replay drops the table and zeroes at 596. Output updates
  materialized size at 679 or zero at 674/695. `poll_next` frees/zeroes at
  794/799/816. Registration starts at zero at 359–362, **after** table
  construction at 337–343. Default destruction also frees the reservation.
  [single_stream.rs:334–816][single]
- **Partial/Final hash:** Partial updates P after batch (644), pressure state
  materialization (658), output (783), and zeroes on exhaustion (806),
  Error/Done (969/974/991). Final updates `P + 4G` if spilling (1181), P after
  spill (1284), zero before replay (1330), materialized P or zero on output
  (1407/1412/1428), and zero/free on Error/Done (1528/1533/1550).
  [hash_stream.rs, the named handlers][hash]
- **PartialReduce:** P after batch (230), materialized P after output (286),
  zero on None/Done (300/361); implicit drop. Its errors can retain state
  and the old commitment. [partial_reduce_stream.rs:201–374][reduce]
- **Ordered variants:** `OrderedAggregateTable::memory_size` additionally
  includes `group_ordering.size()` ([common_ordered.rs:242–250][ordered]).
  OrderedPartial updates after batch/early output (268/296/309), then during
  drain (334/342); its async owner eventually drops. OrderedFinal updates
  after batch/early output (451/508), spill (610), before replay (659),
  output (748/756/777), and Done/error (869/885).
  [ordered_partial_stream.rs:211–345][ordered-partial],
  [ordered_final_stream.rs:389–885][ordered-final]
- **Legacy fallback:** `update_memory_reservation`
  ([grouped_hash_stream.rs:983–1014][legacy-size]) adds accumulator, key,
  ordering and group-index sizes; spill mode with nonempty groups additionally
  reserves another accumulator+key estimate. It is called after batch, emit,
  clear/shrink, and EOF/replay transitions. `spill` additionally grows an
  estimated sort amount at 1191 and shrinks it at 1211
  ([grouped_hash_stream.rs:1167–1215][legacy-spill]). Implicit drop frees the
  remainder. The release report lists every caller and error/drop distinction.
- **Merge/spill dependencies:** Single replay creates two sibling reservations
  sharing one registration ([single_stream.rs:283–306][replay]). Their sort
  and ordered replay updates are not zero-cost transfers outside the consumer;
  see rows O1–O4 and T5–T10 of the release report. `split`/`take` preserve the
  pool total ([execution/memory_pool/mod.rs:489–515][reservation]).

**I:** None of these sums is established as an exact whole-consumer size. Some
components are exact capacities of one vector, some are estimates, and some
allocations are omitted:

- **S:** Primitive keys report `map.capacity() * sizeof((usize,u64))` plus
  vector capacity ([primitive.rs:180–182][primitive]). Hashbrown's capacity
  is usable item capacity, not allocated buckets/control bytes. Its
  `TableLayout::calculate_layout_for` allocates aligned bucket storage plus
  control bytes ([hashbrown 0.17.1 raw.rs:201–235][layout]).
- **S:** COUNT reports its counts vector heap size
  ([count.rs:777–778][count-size]); group indices report capacity bytes via
  `VecAllocExt::allocated_size` ([common/utils/proxy.rs:109–110][vec-size]).
  Neither includes all boxes, Arcs, schemas, metrics or expression evaluation.
- **S:** Multi-column keys report group-column sizes, map estimate and hash
  scratch ([multi_group_by/mod.rs:1163–1165][multi]); row-encoded keys include
  row converter, rows, map estimate and hash scratch
  ([row.rs:187–193][rows]). These are different representations, not the
  primitive-key formula with a different constant.
- **S:** ARRAY_AGG keeps input ArrayRefs and per-row entries, while `size`
  sums slice memory and entry capacities ([array_agg.rs:624–647,800–811][array-agg]).
  **I:** logical slice size need not bound an allocation retained by a slice.
  Arbitrary `GroupsAccumulator` implementations supply their own `size` and
  `update_batch`; the trait has no maximum allocation per call
  ([expr-common/groups_accumulator.rs:126–132,238–245][acc-trait]).

### Allocation map and intervals

Definitions for the table: `n` input rows this call; `I` unique input backing
bytes; `G` resident groups before the call; `d <= n` new groups for a single
grouping set; `K(G)` key storage including capacities; `A(G)` accumulator
storage; `H(b)` hash allocation for b buckets; `J(n)` group-index capacity
bytes; `E(n,I)` expression/filter/encoding temporaries; `Q` unique full output
backing; `Tsort` sort scratch and output copies; `Z` other retained metadata.
For grouping sets replace d by the sum of new groups across sets. All bounds
are on bytes alive at once, not total allocation traffic.

| Interval / allocation site (S) | Allocations and overlap (S → I) | Bound available from the inspected source (I) |
|---|---|---|
| Construction → first reservation; `AggregateHashTable::new_with_filters`, [common.rs:112–147][common-new], `GroupValuesPrimitive::new`, [primitive.rs:122–128][primitive] | Accumulator objects, expression vectors, group schema; primitive map capacity 128 and values capacity 128 exist before registration | Primitive map `H(256)` + 1,024 key bytes on 64-bit Int64, plus accumulator/metadata allocations. General extension construction: **no bound found** |
| Prior update → expression evaluation; `evaluate_batch`, [common.rs:154–179][common-batch], `evaluate_acc_args`, [538–559][acc-args] | Evaluated group expressions, argument arrays, filters and vector containers coexist with input and old state. Scalars may be expanded to n rows | `E(n,I)`; no bound in n or I alone for arbitrary expressions. A direct column can share input, not copy it |
| Key insertion; `aggregate_batch_inner`, [common.rs:193–209][common-batch]; primitive `intern`, [primitive.rs:138–175][primitive] | `map.entry` may allocate a new table before inserting. Keys and group indices grow. Each input row can add a group | Primitive fixed-width storage follows `H`, `K(G+d)`, `J(n)`; variable keys require total encoded-key bytes, not just G |
| Hash resize itself; `RawTableInner::resize_inner`, [raw.rs:2885–2956][rehash] | New table allocated at 2898; old+new coexist throughout copy loop 2904–2939 and swap 2954; old allocation destroyed as guard leaves function | Exact simultaneous map allocation `H(b_old)+H(b_new)` (excluding other state). Resize happens **inside intern**, before next reservation |
| Accumulator update/merge; [common.rs:204–209,568–591][common-batch], COUNT [count.rs:648–660][count] | COUNT resizes its counts vector to total groups; grouping set loop repeats updates. A reallocation may overlap old/new allocation during allocator grow call | COUNT: capacities of an i64 vector. General accumulator: `A(G+d)` is insufficient unless state per group and update scratch are bounded; **no API bound** |
| End batch → `try_resize`; [single_stream.rs:441–455][s-read] | Argument temporaries have dropped when `aggregate_batch` returns, but table growth already happened; input batch still local | New report `P(+4G)` does not bound the earlier transient peak; debt is relative to the **old** C until grant succeeds |
| Start/produce output; [common.rs:225–268,341–349][common-output] | Index vector dropped at start. Keys and accumulator values materialized for **all** groups, then full batch sliced. COUNT/key vectors transfer their backing into arrays | COUNT payload `Q=8(cap_keys+cap_counts)`. General evaluate/state can allocate additional output/scratch; no bound without accumulator/output conditions |
| Early emit/partial pressure; [hash_stream.rs:653–676][hash], ordered [common_ordered.rs:370–408][ordered] | Output stays live after reservation lowering; ordered emit may split/rebuild remaining state | Whole Q, not emitted row count. Primitive prefix splitting allocates for smaller side, [common/utils/mod.rs:406–412][split]; byte-key prefix emission slices old output and re-interns remainder, [bytes.rs:87–115][bytes] |
| Spill state materialization → next update; [common.rs:306–330][take-state], `SingleSpillContext::spill_table`, [single_stream.rs:236–262][spill] | Emit all keys/states, clear key/index storage, sort iterator owns Q. New Single does not lower reservation until this synchronous call returns | `Q + Tsort + remaining metadata`; the reserved `4G` covers an index estimate, **not a proved upper bound for lexsort, take copies and encoding** |
| Sort iterator; `IncrementalSortIterator::next`, [sorts/stream.rs:338–383][sort-iter] | Evaluate sort columns, `lexsort_to_indices`, then take each output batch while Q and indices remain. Last iteration drops original Q/indices before returning final copy | At least Q, indices and one taken output can overlap. No complete `Tsort` bound established for arbitrary sort types |
| Spill writing and merge replay; [spill_manager.rs:118–164][spill-manager], [single_stream.rs:283–306][replay] | Writer, spill file metadata, read buffers, merge cursors/builders, ordered aggregate and its outputs. Sibling reservations share registration | Need file count, buffered-batch backing, encoding scratch and ordered-state bounds. **No whole-path bound found**; see release report O/T rows |
| Refusal/error → return; [single_stream.rs:457–479,810–818][s-read] | Current batch/table exist at the failed request. Handler eventually destroys its owned table; caller then closes input and frees | Failed request leaves old C. Subsequent cleanup cannot retroactively bound peak `held-C` at rejection |
| Mid-execution drop; [single_stream.rs:87–102][fields] | Reservation drops before table state, so own C becomes zero with table alive | At least the **whole still-owned state**, less any sibling commitment. This can dominate the growth-only debt |

**I:** This is an allocation-path inventory, not an enumeration of all heap
calls inside arbitrary user-defined expressions, accumulators, sort kernels,
or codecs. Their missing bounds are explicit, not treated as zero. The legacy
path performs analogous evaluation/intern/update at
[grouped_hash_stream.rs:839–937][legacy-batch], but L2–L4 in the release audit
show why its spill/output accounting cannot substitute for the migrated path.

## 2. A useful exact component result, and its limits

**S → I:** For 64-bit `(usize,u64)` entries and hashbrown 0.17.1's aarch64
NEON control group (`Group` is `uint8x8_t`, [neon.rs:16–21][neon]), an allocated
table with power-of-two `b >= 16` buckets has:

```
H(b) = 17b + 8                 allocation layout bytes
reported_map(b) = 14b         16 × usable capacity (7b/8)
unreported_map(b) = 3b + 8
```

This follows from [`bucket_mask_to_capacity`, raw.rs:182–190][capacity] and
[`calculate_layout_for`, :216–234][layout]. It excludes allocator bookkeeping,
other containers and shared metadata. It is not an empirical fit.

**I:** A doubling from b to 2b can therefore hold `51b+16` map bytes while
the previous map report was only `14b`: **map-only difference `37b+16`**.
This is not necessarily the consumer's debt: its previous commitment includes
other components and sometimes sort headroom. Conversely, their allocations
can also grow. Do not promote this component equation into `step=37b+16`.

### Conditional managed-container bound, not a full step

**I:** For one non-null Int64 key, one COUNT, one grouping set, the migrated
Single path **without spilling**, at most `g` distinct groups and at most `n`
rows per input batch, the following deliberately loose bound covers the
primitive map, key vector, count vector and group-index vector, including
old/new allocation overlap, output ownership transfer and dropping C to zero:

```
b = next_power_of_two(ceil(8 × max(g,128) / 7))
v = max(128, 2g)
j = max(4, 2n)
Ucontainers(g,n) = 2 × (17b + 8) + 32v + 16j
step_sufficient = Ucontainers(g,n) + Emax + Zmax
                  ONLY IF Emax and Zmax independently bound all other
                  simultaneous consumer allocations throughout its lifetime.
```

**Conditions/evidence:** the map starts at capacity 128 and grows on insertion
([primitive.rs:122–175][primitive]); hashbrown's capacity calculation and
growth select the next power-of-two bucket count
([raw.rs:104–190][capacity], [2739–2789][growth]). Two maximum-sized maps is
an overestimate of old+new. Keys and counts need at most g entries each;
indices need at most n. For this calculation, Rust 1.97.1's
`RawVecInner::grow_amortized` selects `max(2*old_capacity,required_capacity,
minimum_capacity)` ([alloc/raw_vec/mod.rs:502–529][rust-vec]); the saved rerun
[environment](evidence/group-count-rerun/environment.txt) records Rust 1.97.1.
The calculation counts two maximum allocations for each vector even though
these reallocations do not all happen simultaneously. COUNT output and
primitive-key output move rather than copy those vectors
([count.rs:700–714][count-output], [primitive.rs:208–239][primitive]).

**I:** `Emax` includes expression/literal/filter temporaries and output wrapper
allocations; `Zmax` includes other owned metadata and any required input
ownership attribution. Their numeric bounds have **not** been derived.
This conditional inequality is **not an established contractual step** and
does not apply to spill/replay, variable keys, additional accumulators,
grouping sets or unrestricted extensions. Naming the unknowns avoids hiding
them inside a constant. The formula is a container bound plus explicit proof
obligations, not a proposal for admission logic.

**I, release cross-check:** COUNT's final output values are at most `16v`
under these conditions, so `Ucontainers >= Q`. Its map/vector portion also
covers the whole retained container state at cancellation, where C is zero.
Thus this **component** bound passes S5/S8's corresponding component lower
bounds. A proposed whole-operator bound lacking `Emax`, `Zmax`, spill coverage,
background ownership and valid retirement would not pass the full audit.
There is no certified whole bound here to compare as a numerical pass.

## 3. Which form of bound is justified?

**I, with source mechanisms above:**

- **Fixed-width keys + bounded-state built-ins:** growth is a combination of
  accumulated groups/capacity, current batch work and output size—form **(d)**
  under explicit caps, not a universal fixed byte constant or batch-only rule.
  For the concrete COUNT/Int64 containers the formula above is one conservative
  example. In the building phase, the table component relates to previously
  reported state, but cancellation/last output sets C to zero while bytes
  remain. Pure `step = k*C` is therefore not a lifetime bound. Construction
  at C=0 is another counterexample. This does not refute every possible mixed
  proportional contract; it refutes that unqualified formula here.
- **Variable-width keys:** G and n alone do not bound key bytes. Encoding,
  re-interning, views and retained backing require caps on total encoded
  distinct-key bytes, maximum expression results and backing allocation size.
  A row limit or visible slice size is insufficient. With those caps and
  bounded accumulators, expect form **(d)**; no certified coefficients were
  derived for all representations. [key dispatch: mod.rs:136–213][key-dispatch],
  [bytes::emit:87–115][bytes], [bytes_view::emit:89–118][bytes-view]
- **State-growing accumulators:** even one group can retain input from
  arbitrarily many batches (`ArrayAggGroupsAccumulator::update_batch`,
  [array_agg.rs:624–647][array-agg]). Fixed n and G are insufficient; total
  retained values/bytes and evaluate/merge scratch need bounds. Arbitrary
  extensions lack an allocation contract entirely ([GroupsAccumulator][acc-trait]).
  Unrestricted form is **(e), no justified finite workload-independent step**.
  This does not mean any individual finite query holds infinite bytes.

**I:** Under draft 5, “class 2” requires a justified, fixed-at-registration
step for the supported lifetime. The unrestricted operator is therefore
class 3 for this integration. The restricted component calculation identifies
conditions toward class 2; it does **not** certify even the measured query as
class 2 yet. Retirement and background obligations are separate from the
size inequality.

## 4. Refusal and concurrency

**S:** `SingleHashAggregateStream::handle_reading_input` calls `aggregate_batch`
before `try_resize` ([single_stream.rs:441–455][s-read]). On
`ResourcesExhausted`, enabled spilling transitions to Spilling; without spill
it returns an error. Other errors return directly (459–479). `poll_next`
then closes input and frees the old reservation after handler-owned state
has been destroyed (810–818). A failed grow has not increased C
([MemoryReservation::try_grow, mod.rs:473–476][reservation]).

**I:** At refusal the new table is already allocated against the old C.
Neither an eventual spill nor a clean query error proves an allocation bound
for that preceding interval. In contrast, the legacy fallback and
PartialReduce can retain state after returning an error (release rows L6/R1).

**S:** Each `AggregateExec::execute(partition,context)` creates the selected
stream for that partition ([mod.rs:2121–2127][execute]). Partial and
PartialReduce allow arbitrary input partitioning; Single/Final require one
partition; partitioned Single/Final require grouping-key partitioning
([input_distribution_requirements, mod.rs:2000–2010][distribution]).

**I:** Count instances from the **physical plan**, not SQL aggregate count:
`Nlive <= sum(partitions of concurrently live aggregate plan stages)` for a
single execution without re-execution. Multiple aggregates inside one GROUP
BY share a table but add accumulator storage. Partial/final stages may
overlap; multiple GROUP BY nodes, concurrent executions and repartitioning
multiply instances. A target-partitions setting alone is not a universal
consumer-count bound. Spill merge/replay shares a registration but adds
simultaneously owned storage ([single_stream.rs:283–306][replay]).

**S:** This harness fixes target partitions to 1, supplies one MemTable
partition, and runs one GROUP BY key/COUNT query
([admission_boundary.rs:196–258,284–293][harness]). The committed plan shows
one Single aggregate. **I:** Its evidence is for that single instance, not a
concurrent-query allowance.

## 5. Comparison with committed measurements only

**S:** Harness shape: 16,000,000 rows, non-null Int64 key, `COUNT(*)`, owned
8,192-row input batches; execution batch setting 16,000,000; one partition;
512 MiB cgroup, 448 MiB pool, 32 MiB pressure margin; input reservation
129,048,576 bytes remains resident. Sources: [harness][harness],
[group-state report](group-state-report.md#3-group-cardinality-experiment),
[rerun report](group-count-rerun.md), original
[summaries](evidence/group-count-runs.jsonl) and
[rerun summary](evidence/group-count-rerun/summary.jsonl).

These are largest sampled **process allocator-minus-pool** gaps, not measured
aggregate-only debt. The negative low-cardinality gap is not changed into a
positive measurement; its candidate nonnegative step is zero. The damaged
original third high-cardinality record remains damaged; the separately saved
rerun supplies the third valid observation. No OOM trace is used as a full peak.

| Distinct input groups | Valid observations / outcome | Largest signed sampled process gap | Candidate nonnegative debt | Conditional `Ucontainers(g,8192)` only | Values-only Q lower bound if all groups finish |
|---|---|---:|---:|---:|---:|
| 1,000 | 3 successes | -14,651 | 0 | 395,792 | 16,000 |
| 100,000 | 3 successes | 2,148,659 | 2,148,659 | 11,118,608 | 1,600,000 |
| 1,000,000 | 3 successes | 35,080,422 | 35,080,422 | 135,565,328 | 16,000,000 |
| 16,000,000 | 2 original refusals + 1 rerun refusal | 70,207,750 | 70,207,750 | 2,165,112,848 | 256,000,000 (not reached/observed) |

**I:** The conditional container calculations are all above the observed
process-gap candidates, but this is **not validation**: they bound a different
quantity, exclude unbounded terms, and conservatively assume all input groups
become resident. The high-cardinality runs stop at refusal, so their resident
group count/complete-output requirement is unknown. The source predicts
stepwise capacity growth and potentially large output/cancellation debt;
the observations are compatible with that, not a fitted proof.

**I:** No existing measurement refutes the stated component inequality under
its conditions; none directly measures all its terms. No certified whole
bound exists here for a measurement to validate or refute. In particular,
70,207,750 bytes is not a proven lifetime maximum. A *completed* 16-million-
group COUNT result would retain at least 256,000,000 value bytes at the last
zero-reservation release, even with small output slices (release S5). That
source-derived requirement alone exceeds the candidate; it is not a claim
that the refused runs reached it.

## 6. What constraints or upstream work would be needed?

**I:** There is no unique “smallest” input constraint covering opaque
extensions: an extension can allocate arbitrarily on one row. For the
specific Int64/COUNT managed containers, caps on **resident distinct groups
and batch rows** suffice for the component bound. To turn it into a whole
contract requires bounded expression/metadata allocations, a specified
no-spill path or separately bounded spill path, ownership of output/background,
and a valid retirement lifecycle. Variable keys additionally require encoded
and retained-backing byte caps. Growing accumulator state requires a cap on
retained state/input values (total rows/bytes is one sufficient restriction),
not just on group count. These are proof obligations, not newly implemented
input restrictions.

**I:** The smallest local change addressing the identified hash-resize
interval would be a checked reservation for the new allocation **before**
`map.entry` can resize, retaining the old allocation's charge until its
destruction. Fixing that one interval would not establish the whole contract.
Whole-lifetime coverage would also need the other growth sites to obey a
bounded/precharged allocation contract, outputs to retain charge until
ownership is safely transferred, and cancellation to drop state before
releasing/unregistering its owner. A size-estimate correction alone cannot
fix allocation-before-check or output/drop ordering. No patch or upstream
draft was written; no Savu enforcement design is selected here.

## What is still unknown

- Numeric whole-lifetime bounds for expression temporaries, metadata,
  variable/nested keys, arbitrary accumulators, sorting, spill codecs, merge
  buffers, aliases and generated-future cancellation.
- The exact capacity and held-memory trajectory at the saved samples. The
  harness does not log group count or table capacity; source cannot recover
  a missing runtime trace.
- How much reservation slack was physically unused at each nonzero release;
  `P` is not an exact held-memory certificate.
- A background margin for result collection and other non-reserving holders,
  and a registration/retirement refinement satisfying draft 5.
- A certified maximum number of concurrent consumers for other physical
  plans; this single-query harness provides none.
- **Validation scope:** source/archive checks and documentation checks.
  The separately authorized six-task repository gate reused cached results
  for every task, and its receipt verified. No new tests, builds, workloads,
  performance traces or Lean changes. A cached gate pass does not prove the
  inferred memory bound or establish any of its unknown terms.

[migration]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/common/src/config.rs#L890
[dispatch]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/mod.rs#L1183-L1281
[common-new]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/aggregate_hash_table/common.rs#L100-L150
[common-batch]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/aggregate_hash_table/common.rs#L154-L213
[common-size]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/aggregate_hash_table/common.rs#L271-L287
[common-output]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/aggregate_hash_table/common.rs#L225-L349
[acc-args]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/aggregate_hash_table/common.rs#L538-L591
[take-state]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/aggregate_hash_table/common.rs#L306-L330
[s-size]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/single_stream.rs#L393-L407
[s-read]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/single_stream.rs#L438-L479
[single]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/single_stream.rs#L334-L818
[fields]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/single_stream.rs#L87-L102
[spill]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/single_stream.rs#L236-L262
[replay]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/single_stream.rs#L283-L306
[hash]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/hash_stream.rs#L644-L1552
[reduce]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/partial_reduce_stream.rs#L201-L374
[ordered]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/aggregate_hash_table/common_ordered.rs#L242-L408
[ordered-partial]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/ordered_partial_stream.rs#L211-L345
[ordered-final]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/ordered_final_stream.rs#L389-L885
[legacy-size]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/grouped_hash_stream.rs#L983-L1014
[legacy-spill]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/grouped_hash_stream.rs#L1167-L1215
[legacy-batch]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/grouped_hash_stream.rs#L839-L937
[reservation]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/execution/src/memory_pool/mod.rs#L473-L521
[primitive]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/group_values/single_group_by/primitive.rs#L122-L246
[count]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/functions-aggregate/src/count.rs#L648-L660
[count-size]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/functions-aggregate/src/count.rs#L777-L778
[count-output]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/functions-aggregate/src/count.rs#L700-L714
[array-agg]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/functions-aggregate/src/array_agg.rs#L624-L811
[acc-trait]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/expr-common/src/groups_accumulator.rs#L126-L245
[multi]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/group_values/multi_group_by/mod.rs#L1152-L1165
[rows]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/group_values/row.rs#L135-L193
[vec-size]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/common/src/utils/proxy.rs#L109-L110
[split]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/common/src/utils/mod.rs#L399-L412
[bytes]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/group_values/single_group_by/bytes.rs#L87-L115
[bytes-view]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/group_values/single_group_by/bytes_view.rs#L89-L118
[key-dispatch]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/group_values/mod.rs#L136-L213
[layout]: https://docs.rs/crate/hashbrown/0.17.1/source/src/raw.rs#216
[capacity]: https://docs.rs/crate/hashbrown/0.17.1/source/src/raw.rs#104
[growth]: https://docs.rs/crate/hashbrown/0.17.1/source/src/raw.rs#2739
[rehash]: https://docs.rs/crate/hashbrown/0.17.1/source/src/raw.rs#2885
[neon]: https://docs.rs/crate/hashbrown/0.17.1/source/src/control/group/neon.rs#16
[rust-vec]: https://github.com/rust-lang/rust/blob/1.97.1/library/alloc/src/raw_vec/mod.rs#L502-L529
[sort-iter]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/sorts/stream.rs#L338-L383
[spill-manager]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/spill/spill_manager.rs#L118-L164
[execute]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/mod.rs#L2121-L2127
[distribution]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/mod.rs#L2000-L2010
[harness]: ../crates/savu/examples/admission_boundary.rs#L164
