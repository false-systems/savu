# ClickBench q0 whole-query ledger

q0 has ledger rows with no bound, so its tier stays **no bound**
regardless of what is measured. The study tests derived terms on one
real file and observes the remainder. It covers one query, one file,
one partition and one limit. It produces no benchmark result or timing.

## Observed

The subject is one local `hits.parquet`, one execution partition, and
`SELECT COUNT(*) FROM hits`. The start of the accounting window is cold
table registration. The end includes result destruction and any work still
holding covered memory. Session-owned caches and process background can
survive that window.

The Stage 4 observations are from `fedora.fritz.box` (x86_64). Each
control used `MemoryMax=4294967296` with `MemorySwapMax=0`. Each q0
attempt used `MemoryMax=536870912` with `MemorySwapMax=0`. Both controls
and all three case S attempts passed their frozen direct checks.
[Individual results](q0-result.md)

- The [PR #12 q0 record](coverage-map-plans/clickbench-q00.json) and
  [index](coverage-map-plans/coverage-index.json) at `6367810` show Single
  COUNT over a non-executable leaf with unknown statistics. S050 names the
  retained operator shape. The [PR #14 audit](first-query-candidates.md#b-clickbench-q0-from-the-saved-plan-and-index)
  identifies scan, handoff and background outside that scope.
- The [PR #18 planning record](https://github.com/false-systems/savu/blob/4bd2db3b69797acc317929bb011dcde718ea4bc8/docs/clickbench-q0-plan.json)
  supplies two distinct one-partition plans for the same file. **M** uses
  statistics and runs a one-row literal projection over a placeholder.
  **S** disables statistics collection and retains the Parquet scan and
  Single COUNT. The saved footer has 99,997,497 rows, 226 row groups and
  105 leaf columns. The recorder used a local sparse footer mirror and
  never executed either plan.
- Round 1, Round 2, the teardown study and the input-consumer stage used
  in-memory fixtures. Their saved observations constrain interpretation
  of ownership. Their memory numbers do not supply a q0 bound.

## Proved or derived

### A. Holders, accounting and bounds

References beginning `DF` use the named DataFusion crate at 55.2.0.
`PQ` is Parquet 59.3.2 and `AA` is Arrow Array 59.3.2. Paths are relative
to the crate's `src/`. `OS` is object_store 0.13.2. For the benchmark,
use [`benchmarks/src/clickbench.rs` at `500744d5`](https://github.com/apache/datafusion/blob/500744d5c25499055e3b2ca46b022bc425989203/benchmarks/src/clickbench.rs).
The [scan audit](q0-scan-audit.md) traces the empty projection and footer paths in detail.

The contract column describes what would cover a holder under the existing
contract. The stock path creates no such lease. **None** means coverage is
missing for that holder as currently run. A derived row covers only the
named quantity. Separate rows account for headers, allocator overhead,
unattributed physical memory and the other owners.

| Holder and path | Birth, handoff and teardown | Actual declaration to the pool | Contract term | Stage 1 bound status and evidence | Step A status for case S | Stage 4 status for case S |
| --- | --- | --- | --- | --- | --- | --- |
| File listing, file metadata and file-group entries (M, S) | Listing URL and store resolve path and object metadata. ListingTable builds file descriptors for the plan. A listing cache or plan can retain the descriptors. | None before or after. | Session margin if bounded, otherwise none. | Missing. Depends on file/path metadata, list cache, and simultaneous descriptor and plan copies. DF datasource `url.rs:247–305`, catalog-listing `table.rs:651–668,804–849`. | Missing. One file bounds the input descriptor count. It does not bound copies, capacity or listing/cache allocations. | Missing. One file group was observed. Descriptor allocations remain unmeasured. |
| Serialized footer range bytes (M, S) | The local read returns owned `Bytes` to the metadata decoder. The decoder holds supplied ranges through parse, then drops them when the fetch ends. The cache keeps parsed metadata. | None. | Cold planning step, kept under its owner's commitment through parse. | Derived for the saved file and successful cache miss. With hint `H=524288`, file length `F`, footer body `B=2439316`, and `8≤H<B+8`, the distinct returned range buffers total at most `min(H,F)+B=2963604` initialized data bytes, including overlap. No page index is present. DF datasource-parquet `metadata.rs:289–343`, PQ `file/metadata/push_decoder.rs:368–434`, OS `local.rs:447–459,976–1029`. | Conditional on the file. At most `min(H,F)+B = 2,963,604` initialized payload bytes within the specified single successful cache-miss fetch. File identity, layout and separately bounded validation are prerequisites. | Conditional on the file and matched. Both ranges returned 2,963,604 payload bytes in total, including their overlap. |
| Local I/O worker, read buffers' extra capacity and read-ahead (M, S) | The store copies range descriptors, opens the file inside a blocking job, fills buffers and hands the byte owners back. The job drops the handle when it exits. OS read-ahead can persist in page cache. | None. | Planning step for the worker and any still-owned bytes. Physical page charge needs an independently justified allowance. | Missing. Depends on actual allocation capacities, worker and cancellation overlap, runtime state and OS behavior. OS `local.rs:447–459,976–1029`, `util.rs:79–87`. | Missing. One range job at a time in the successful fetch sequence bounds active work count. Job allocation size, cancel-time overlap and kernel read-ahead remain open. | Missing. The range trace gives requested and returned lengths. Worker capacity, read-ahead and outstanding work have no separate witness. |
| Footer parser scratch (M, S) | The decoder reads a footer view and constructs Thrift/Parquet structures while raw ranges are still live. Parser scratch is dropped at decode/return. | None. | Cold planning step. | Missing. Depends on serialized representation, parser growth and simultaneous raw/decoded objects. PQ `file/metadata/push_decoder.rs:389–434`, `file/metadata/parser.rs:229–278`. | Missing. The footer length caps input bytes. Decoded list sizes influence allocations inside the parser before the completed footer can be validated. | Missing. The registration phase combines parser scratch with other live allocations. |
| Parsed footer and indexes (M, S) | The parser gives an `Arc<ParquetMetaData>` to registration, planner or reader. The runtime can cache a clone. Last owner determines teardown. No page index was recorded for this file. | None. | Retained planning charge while planning owns it, or session margin if the cache owns it from birth and its coverage is established. | Missing. Depends on metadata shape, nested storage and live cache readers. PR #18 reported a 9,886,275-byte structure estimate from `memory_size`, with no allocator-backed upper bound. PQ `file/metadata/mod.rs:272–298`, DF datasource-parquet `metadata.rs:188–241,274–285`. | Missing. The saved file has no page-index bytes, and cache clones share the parsed backing. Container capacities and the lifetime of all holders remain open. | Missing. The validated layout and registration sample leave decoded storage and final cache ownership open. |
| Schema inference, conversion and registered schema (M, S) | The Parquet format builds Arrow schemas, collects and merges them, applies binary/view settings and hands the resulting schema to the table. The table/view can outlive q0. | None. | Planning step and retained charge, or session margin for session-owned schema. | Missing. Depends on field count, names, nested types, metadata copies and live intermediate schemas. DF datasource-parquet `file_format.rs:331–411`, core `execution/context/mod.rs:1841–1863`. | Missing. One file supplies one schema for merge. Field counts and string lengths alone do not account for converted objects and overlapping owners. | Missing. The selected schema and registration samples do not isolate schema or conversion sizes. |
| File statistics and statistics cache (M, S) | M constructs exact counts and per-column statistics and can retain them in a cache. S makes unknown-statistics descriptors. Plan and cache lifetimes can differ. | None. | Planning step and cache-owner coverage from birth. | Missing. Depends on column statistics/coercion, temporary converter state, cache keys, slots and shared copies. DF datasource-parquet `metadata.rs:400–402,442–491`, catalog-listing `table.rs:830–849,1004–1046`. | Missing. S bypasses collected statistics and creates unknown-statistics descriptors. Per-descriptor slot count is derivable. Live copies, projection scratch and capacities are open. | Missing. The executed tree and settings identify the statistics-off path. Unknown-statistics descriptor storage has no size witness. |
| Scan planner, access plan and reader bookkeeping (S) | FileStream opens one file's morsel. The opener owns reader/schema/metrics and row-group work. The resulting stream owns the decoder and pending group indices. These drop at stream completion, error or cancellation, subject to outstanding I/O. | None. | Execution step under the query commitment. | Missing. Depends on row-group/column counts and overlapping containers, including the column-chunk slot vector even for an empty projection. DF datasource-parquet `opener/mod.rs:1084–1148,1424–1498,1548–1561`, PQ `arrow/push_decoder/reader_builder/data.rs:181–220`. | Missing. The footer gives lengths for named group and column slot arrays. Other containers, allocation sizes and phase overlap remain open. | Missing. The visible partition and range activity do not reveal access-plan and reader allocations. |
| Compressed column pages (M, S) | M has no row scan. S requests no column chunk ranges for its empty projection. | None. | No row-page charge on these paths. | Derived, 0 data-page bytes. PQ `arrow/in_memory_row_group.rs:58–130`, `arrow/push_decoder/reader_builder/mod.rs:748–789`. | Derived. `0` requested column-page bytes under S's empty projection. | Derived and matched. The empty projection and exact metadata-only ranges corroborate zero requested column-page bytes. |
| Decoded column buffers (M, S) | M has no Parquet decoder at execution. S uses the empty array reader and emits row counts without decoded column arrays. | None. | No decoded-column charge on these paths. | Derived, 0 data-column bytes. PQ `arrow/array_reader/builder.rs:180–203,445–455,582–606`, `arrow/array_reader/empty_array.rs:26–73`. | Derived. `0` decoded column-value bytes in S. | Derived and matched. The checked empty projection uses the empty reader with no column-value decoding. |
| Page dictionaries and codec scratch (M, S) | Neither execution path opens a column page reader. Footer parsing is accounted for separately. | None. | No column dictionary or codec charge on these paths. | Derived, 0 page/codec bytes for these projections. PQ `arrow/array_reader/builder.rs:445–455,582–606` and `file/serialized_reader.rs:394–462`. | Derived. `0` column dictionary or column codec bytes in S. | Derived and matched. The checked empty projection and metadata-only ranges leave the column codec and dictionary path absent. |
| Batches in flight, their headers and stream state (S) | The active row-group reader yields one row-count batch at a time. Projection preserves the row count, FileStream passes it to COUNT, and the current batch drops after the update. The reader and its buffers/metadata have their own lifetimes. | None for the batch or its transport. COUNT's later callback concerns accumulator growth. | Scan-owned step, with shared backing retained through the last owner. | Missing for headers, futures, metrics and overlap. Column backing is 0 as above. DF datasource-parquet `push_decoder.rs:249–321,393–423`, physical-plan `aggregates/aggregate_stream.rs:336–369`. | Missing. At most one yielded scan batch is processed by COUNT at a time. Its column payload is zero and its row count is at most 8,192. Header and stream allocation sizes are open. | Missing. The 12,218 COUNT update actions establish batches processed. Simultaneous owners and their headers have no direct witness. |
| Placeholder batch and stream (M) | PlaceholderRowExec constructs a one-row batch with Null placeholders. The projection consumes it and the memory stream drops at end of collection. | None. | Query execution step. | Missing for schema, Null array headers, one-element Vec, and stream. Placeholder value payload has no physical value buffers. DF physical-plan `placeholder_row.rs:73–93,167–187`, AA `array/null_array.rs:43–72`. | Derived for S. `0` bytes in this holder because the selected tree has no placeholder node. The stage 1 M status remains the historical assessment. | Derived and matched. The executed case S tree excludes the placeholder. |
| COUNT literal array values (S) | One non-null Int64 array is materialized for the current batch, borrowed by the accumulator, then dropped with the expression values. | No allocation grant. The accumulator-size delta is requested after expression evaluation/update. | Execution step under a prior commitment. | Derived, `8N≤65536` initialized value bytes at `N≤8192`, with no validity buffer, for one current batch. DF physical-plan `aggregates/aggregate_stream.rs:437–477`, common `scalar/mod.rs:1183–1188,3491–3494`, AA `array/primitive_array.rs:825–829`. | Derived. `8N ≤ 65,536` initialized value bytes, with `N ≤ 8,192` and no validity buffer. | Undecided. The update count matches, while a pool callback and the process counter cannot isolate the temporary value bytes. |
| COUNT accumulator body (S) | The stream creates one boxed non-distinct scalar COUNT before registering its pool consumer. It updates that i64 and evaluates it at EOF, then drops the accumulator with the stream. | No initial bytes requested. The fixed accumulator reports no growth, so completed updates call `try_grow(0)` after use. | Consumer commitment for startup and live body. | Derived, `size_of::<i64>()=8` bytes of accumulator body. The administrative storage below is separate. DF functions-aggregate `count.rs:328–346,574–621`, physical-plan `aggregates/aggregate_stream.rs:282–304,356–390`. | Derived. `size_of::<i64>() = 8` body bytes. Completed updates request zero growth. | Undecided. Zero growth and one reservation lifetime match. The counter cannot isolate the scalar body. |
| COUNT and expression administration (S) | Aggregate stream state owns the accumulator Vec, argument/filter structures and metrics. The evaluation call owns temporary value references and Arrow headers until the batch update returns. | Registration follows creation. No separate declared bytes for these owners. | Startup/step under the query commitment. | Missing. Depends on vector/buffer capacities, Arc allocations, schemas, metric storage and overlapping expression and batch owners. DF physical-plan `aggregates/aggregate_stream.rs:60–77,282–334,437–477`. | Missing. The plan has one accumulator and one literal expression. Stream state, metadata, temporary reference storage and capacity overhead are open. | Missing. The pool events give the declared effects. Administrative and expression sizes stay unmeasured. |
| Result value backing (M, S) | M's final projection materializes the footer literal. S finalizes the accumulator after dropping the input pipeline, then the projection clones its column reference. Collector/caller can be the last owner. | None before allocation or during handoff. | Retained query charge through final output owner. | Derived, `1×8=8` logical Int64 value bytes, no validity payload. S's alias adds no second value backing. DF physical-plan `aggregates/aggregate_stream.rs:372–390`, `aggregates/mod.rs:2937–2953`, physical-expr `expressions/column.rs:121–125`, `projection.rs:952–970`, AA `array/primitive_array.rs:825–829`. | Derived. One fresh Int64 value gives `1 × 8 = 8` logical value bytes. S's alias shares that backing. | Derived and matched. Each attempt returned a one-row Int64 batch with one 8-byte value backing and capacity 8. |
| Result batch and projection bookkeeping (M, S) | Schema, array wrapper, Arc and column vector accompany the result. In S the old and projected batch descriptors can overlap while sharing the value. Final drop is with the last result owner. | None. | Retained query charge. | Missing. Depends on descriptor/vector capacities, ownership and instrumentation overhead. AA `record_batch.rs:223–244,324–373`, DF physical-plan `projection.rs:679–706`. | Missing. One output column and shared value storage leave two sets of descriptors possible during projection. Their full sizes and lifetimes are open. | Missing. Batch shape and the named value backing were observed. Wrapper and schema allocation and last-owner timing remain open. |
| Collector, caller and sink (M, S) | DataFusion collects the stream into a Vec. The benchmark binds it to the iteration and reads its row count. The caller could retain or clone a batch. Application sink copies need their own owner. | None. | Retained charge for result holders. A separate bounded sink needs its own coverage. | Missing. Source fixes one result element on success, without a collector/caller allocation envelope. DF core `dataframe/mod.rs:1480–1485`, physical-plan `execution_plan.rs:1752–1785`, `common.rs:42–45`, benchmark `clickbench.rs:255–268`. | Missing. Successful collection has one result element. Collector capacity, caller/sink allocation and actual lifetimes remain open. | Observed only. Four batch slots were present at handoff, or 160 requested backing bytes on this target. The remaining caller and sink storage stays open. |
| Catalog, view, SQL, logical/physical plan and runtime objects (M, S) | Session and runtime exist before registration. Parser, view, optimizer, expressions, plan and task context share schemas and catalog objects across phases. Query-local state drops after planning and execution. The catalog and runtime can remain live. | None for construction and ordinary ownership. | Cold planning step or session margin, with attributed live plan objects retained under their owner. | Missing. Depends on query and schema shape, optimizer structures, type/metadata copies, tasks, runtime/cache lifetime and allocation capacities. Benchmark `clickbench.rs:155–216,289–348`, DF core `execution/context/mod.rs:1841–1863`, `dataframe/mod.rs:1480–1485`, physical-optimizer `aggregate_statistics.rs:52–102`. | Missing. One SQL statement and a fixed visible tree do not enumerate registration, optimizer or runtime memory. | Missing. Phase readings and the executed tree do not isolate catalog, optimizer or runtime objects. |
| Error, cancellation and pending work (M, S) | A failed/cancelled phase can leave stream, partial collect, error or blocking-task owners. The phase's resources retire when each owning object is destroyed or work is joined. | No general release event for these owners. An aggregate reservation can unregister while other state still exists. | Retained charge through destruction or join. | Missing. Depends on the phase, completion of blocking tasks and whether any error retains input or result state. DF physical-plan `aggregates/aggregate_stream.rs:336–411`, OS `util.rs:79–87`, [teardown evidence](teardown-result.md#cancellation-interpretation). | Missing. A successful completion need not create an error holder. It cannot bound the failure and blocking-task paths. | Missing. All attempts succeeded. There is no failure-path or detached-owner witness. |
| Process/allocator background (M, S) | Allocator arenas, fragmentation, retained pages, executor threads, stacks, logging and unrelated session tasks can outlive all query owners. | None. | Margin only with an independent all-times bound. | Missing. Depends on allocator, thread/task lifetimes, retained pages and other work. [Allocator and kernel accounting](../README.md#three-views), [contract assumptions](admission-design.md#the-proposed-rule). | Missing. The fixed cgroup limit is an external enforcement setting, without an attribution or background bound. | Observed only. Each before-registration requested-live counter was 112,570 bytes with 131,072 bytes of uncertainty. Physical background and an all-times margin remain open. |
| Kernel page cache and external cgroup charge (M, S) | File reads can charge cache pages. File/Arrow destruction does not retire kernel charges. Other processes in the cgroup can hold memory too. | None. | Physical headroom or separately justified background margin for the chosen account. | Missing. Depends on read-ahead, reclaim, cgroup hierarchy, allocator return and concurrent charges. [Accounting boundary](../README.md#why-they-disagree), [admission contract](memory-admission.md#budget-pressure-and-unknown-data). | Missing. Known request bytes and cache setup do not determine page-cache residency, read-ahead or other charges. | Observed only. The cgroup charge and file channels are measured at sample points, with no per-file attribution or continuous maximum. |

### B. Ownership rule and checks against saved evidence

**Retain.** Attribute each backing allocation once to its original
accountable consumer. A batch or slice uses the complete retained backing
allocation. Additional references are holders of those bytes. Passing or
cloning a reference preserves the original attribution. Count distinct
backings separately, including simultaneous originals and copies.
If a scan-owned backing is held by a result, keep its original consumer's
commitment and attributed holding live through the last holder. If scan and
result belong to the same query consumer, that query keeps one charge.
Retain applies before, during and after handoff. Reservation shrink, pool
unregistration, source-plan drop and query completion do not establish zero
holdings. The query lease must outlive attributable execution, cancellation,
error, I/O and result owners and may retire after their holdings are zero.
The recorded opaque ownership design achieves this by dropping owners before
the last lease reference. A spawned job must join or itself keep the lease.

**Re-cover.** If distinct consumers need a change of attribution, the
existing model moves `x` bytes on a checked atomic transition and computes
the receiver's required kept peak at its own terms:
`P′=max(P, ceil(d*max(h+x-s,0)/n))`. The giver keeps its peak while it
has a nonzero holding and retires only if its accounted holdings reach
zero. Refusal leaves attribution and charges in place. The transition
requires authoritative knowledge of ownership and bytes. Use retain
through shared lifetimes for this paper ledger. The model's re-cover
operation is available as a contract statement, and no experimental code
implements it for q0. Independently allocated copies need prior coverage
while the original remains charged.

**Cache and background.** The same retain logic applies to cache clones.
Reachability across registration, planning, and execution is accounted
for under the same original owner. A cache entry can stay charged to an
existing session/background allowance only if that owner covers its birth,
the time it is held and any outstanding clones. If a query-owned object is
placed in the cache, sharing leaves its charge with the query until last
drop (potentially after q0 returns). These are applications of the existing
retain and margin cases. Neither assigns an established byte ceiling to this
cache. [Model and assumptions](contract-model-v2-report.md#retain-and-re-cover)
· [Lease design](experimental-retirement-design.md#proposed-opaque-owner).

| Saved observation | What the rule explains | What the record leaves open |
| --- | --- | --- |
| Round 2 T3. Six attempts, 16 distinct original backings per result. | Destruction of the source plan leaves each of the 16 original holdings alive in its returned owner. Each allocation counts once. | No universal bound on the number, capacity or overlap of backings, and no evidence of when physical charge falls. |
| Round 2 T4. Six attempts, 16 slices of one original 32 MiB or 512 MiB backing after source-plan drop. | One complete backing remains charged through its last slice. Each current slice keeps the underlying allocation alive. | The fixture fixes the sharing pattern. It establishes no general upper bound on backing count or lifetime and no allocator/cgroup retirement signal. |
| Round 2 COUNT handoff. T1 and both T2 modes keep a fresh 8-byte result and no original backing. The fixture keeps its separate input grant through held output. | A distinction between result backing and input backing is required. The fixture can conservatively keep an input commitment longer than a given backing's life. | A flat pool and a new 8-byte array do not describe the original input's last owner or a whole-process delta. |
| Round 1 and earlier teardown. At result-held markers query reservation is zero while result buffers have the predicted capacities. All 33 net result-drop lower bounds in the teardown study are undecided. | The query lease retains result attribution beyond shrink and stream exit, including through the projected/collected owner. | Neither buffer capacity nor a sampled drop certifies allocator settlement or return of Linux charge. |
| Six teardown cancellations. Shrink/unregister occurs while named grouped state remains live by source order. The two classes of whole-process intervals include the named state. All six net cancel-drop lower bounds are undecided. | The original commitment would stay with the pending future through field destruction. A shrink/unregister callback cannot retire the consumer. | The observation does not determine residual bytes or the destruction of a detached task. This field-order account is for the saved grouped stream. |
| Separate-input stage. Result and cancelled-handle clones retain the session charge. In split mode input retires first, then query. All 45 retirement intervals fit the preregistered window. Error-bounded input-only coverage is undecided. | Original/copy overlap can raise input retained peaks. Holding the session keeps both fixed commitments in place through a clone and safely allows ordered retirement after owners drop. | The fixture neither implements re-cover nor proves a shared-backing move between accounts. Its measured fixed parts and input coverage do not transfer to q0. |

Sources for the table are the [Round 2 exact checks](boundary-round-2-result.md#exact-pool-and-result-checks-every-shape-attempt),
[Round 1 handoff report](boundary-round-1-result.md),
[teardown report](teardown-result.md), and
[input-consumer report](input-consumer-result.md). The retained and re-cover
envelope proofs assume valid real holdings and background bounds. The table
does not infer those hypotheses from observations.

### C. Count

**23 rows.** **7 derived**, **0 measured only**, **16 missing**. The seven
derived quantities are footer request bytes, three absent column-page
categories, the COUNT literal values, the accumulator body, and the result
value backing. The recorded metadata estimate and prior allocator readings
are observations outside a verified q0 bound.

### D. Re-derivation under the December 2 decisions

Case S is statistics off, one partition, Projection, Single COUNT and
the file data source. The cooperative wrapper inside the executable
leaf is accepted as a plan match with the saved schema-only tree.
The [saved case M plan](https://github.com/false-systems/savu/blob/4bd2db3b69797acc317929bb011dcde718ea4bc8/docs/clickbench-q0-plan.json)
is a literal projection of 99,997,497 over one placeholder row. Only
S is authorized for execution.

**23 rows.** **7 derived, 1 conditional on the file, 15 missing.**
The placeholder row becomes a source-derived zero for S. The footer
raw-range formula moves to the file-conditional column. Row status
covers the entire named row. A formula for one field of a missing
row remains a partial quantity.

- **Raw footer buffers.** Before using trailer/footer values as inputs,
  acquisition and validation need a separate bounded path. A fixed-size
  trailer read followed by a capped, bounded-buffer digest of the body
  can establish equality to the saved body without building the parsed
  graph. The original size, trailer, body digest and no-index evidence
  are in the [PR #18 report](https://github.com/false-systems/savu/blob/4bd2db3b69797acc317929bb011dcde718ea4bc8/docs/clickbench-q0-parquet-audit.md).
  The full-file SHA-256 is separate. This step uses only the saved facts
  and has no new validation read. For a successful metadata cache miss
  on the validated file, the named initialized bytes are bounded by
  `min(H,F)+B` with `8 ≤ H < B+8`, where `H` is the suffix hint,
  `F` the file length and `B` the body length. Both ranges can coexist
  even where their offsets overlap. A parser view aliases this memory.
  This is a per-fetch bound on named range payload. Copies outside the
  range buffers, allocator overhead, the decoded graph, file cache and
  late workers have their own rows. DF datasource-parquet
  `metadata.rs:289–343`, PQ `file/metadata/push_decoder.rs:368–434`
  and `util/push_buffers.rs:96–123,215–226`, OS
  `local.rs:447–459,976–1029`.
- **Excluded placeholders.** `placeholder_bytes = 0` for the
  selected S tree. `AggregateStatistics::optimize` installs the
  placeholder only when all aggregate expressions resolve.
  `Count::value_from_stats` requires an exact row count.
  `ListingTable::list_files_for_scan` supplies unknown statistics
  with collection disabled. The saved S tree confirms the path to
  check with EXPLAIN. DF physical-optimizer `aggregate_statistics.rs:57–102`,
  functions-aggregate `count.rs:386–420`, catalog-listing `table.rs:830–849`,
  and physical-plan `placeholder_row.rs:73–93,167–187`.
- **Named slots within missing rows.** With one listed object, the final
  single-file group has one file descriptor. For one unknown-statistics
  descriptor on schema `S`, its initialized slot bytes are
  `S.fields().len() × size_of::<ColumnStatistics>()`. Projecting an
  empty list leaves zero column slots in the projected result, while
  `project_impl` can still construct an intermediate slot vector from
  the original descriptor. For group count `G` and physical leaf
  count `C`, a fresh unpruned access plan has `G` access entries and
  `G` flags, its pending group deque has `G` indices, and one fresh
  group data request has `C` optional chunk slots. The initialized
  slot bytes of each container are its count times the size of its
  element type. For the saved file `G=226` and `C=105`.
  These counts describe the named containers, leaving their capacities,
  temporary copies, and overlap outside the formulas. DF datasource
  `url.rs:247–323`, catalog-listing `table.rs:651–668,804–849`,
  common `stats.rs:418–426,456–463,501–529`, datasource-parquet
  `access_plan.rs:259–265,569–591`, `opener/mod.rs:1478–1497`,
  and PQ `arrow/push_decoder/reader_builder/data.rs:181–220`.
- **Why footer length cannot justify parsing.** In
  `parquet_metadata_from_bytes`, a Thrift list header drives
  `Vec::with_capacity(list_ident.size)` before the group bodies are
  read and their ordinals checked. That also occurs during the stock
  cold path, independently of any separate digest validation. The
  source lines do not establish an application-side byte check before
  that allocation or a bound on the parser's total live allocations.
  Knowing a list length after reading it does not authorize the
  stock parser's allocation. PQ `file/metadata/thrift/mod.rs:792–839`.

### E. Planned observations for all 15 missing rows

These are prospective observation channels. The freeze will name the
actual readings and which checks they can judge. An aggregate reading
shared by several rows is reported once at its phase. It cannot be
assigned to each owner, added across rows, or treated as a continuous
peak. Any size first measured below would be **observed only** for this
run and could not serve as its independent prediction.

| Missing row | What the run can observe | What that observation can establish |
| --- | --- | --- |
| File listing, file metadata and file-group entries | Direct file identity and one file group in EXPLAIN. A process observation around registration can include this row. | Counts and selected object identity. The shared process delta cannot isolate descriptor or listing/cache bytes. |
| Local I/O worker, read buffers' extra capacity and read-ahead | No dedicated heap or worker barrier in the stock path. Cache state and cgroup readings accompany the registration and scan phases. | Sampled charge under the chosen cache protocol. Neither worker allocation capacity, kernel read-ahead nor cancel-time completion follows from those readings. |
| Footer parser scratch | Process samples during registration, without a parser-local allocation channel. | Sampled cold-phase growth including other work. It cannot identify scratch size or prove that the parser maximum was seen. |
| Parsed footer and indexes | Validated footer layout, plus phase readings before and after registration and drop. The existing `memory_size` is a structure estimate. | File geometry and the observed phase deltas. They do not isolate metadata capacity or show last Arc destruction and cache eviction. |
| Schema inference, conversion and registered schema | Final schema shape and registration phase readings. | Field/type agreement with the saved schema. Overlapping conversions and retained schema bytes have no direct size witness. |
| File statistics and statistics cache | Saved statistics-off setting and EXPLAIN plan. No cache allocation accounting for the execution. | Path selection and lack of an exact statistics rewrite. Transient unknown descriptors and cache objects are not individually sized. |
| Scan planner, access plan and reader bookkeeping | Plan partition and file-group evidence and scan-phase process readings. | Selected scan shape and aggregate growth in that window. The pending groups and reader containers have no attributable size witness. |
| Batches in flight, their headers and stream state | Scan output row/batch metrics where exposed, and pool effects of successful COUNT updates. | Emitted cardinalities and update count where visible. The readings cannot establish simultaneous header bytes, max in-flight memory or exact last-owner order. |
| COUNT and expression administration | Direct register/update/unregister effects and scan/COUNT process readings. | Reported reservation behavior. Administrative or expression allocation sizes and missed transient growth stay unknown. |
| Result batch and projection bookkeeping | Direct final batch shape and value buffer identity and capacity. Process readings while output is held and after its visible drop. | One result and its named backing. Wrapper, column Vec and schema bytes, hidden owners and physical return need separate evidence. |
| Collector, caller and sink | Result Vec length and capacity if exposed by the collector, plus held/drop phase readings. | Observed allocation slots for that Vec and observable ownership landmarks. Caller/sink costs and an all-times collector bound remain open. |
| Catalog, view, SQL, logical/physical plan and runtime objects | EXPLAIN tree, process readings around setup and teardown. | Tree identity and phase totals. They do not isolate catalog, optimizer scratch, runtime or background sizes. |
| Error, cancellation and pending work | Process exit and error path up to any failure. A successful run gives only its successful-path teardown. | A failure or refusal trace is a partial prefix. Neither outcome establishes the last owner of a detached task or bounds the cancellation path. |
| Process/allocator background | Process requested-live readings with their uncertainty, including baseline and the teardown window. | Whole-process values and net changes at recorded times. Neither attribution to background nor a margin for future work is established. |
| Kernel page cache and external cgroup charge | `memory.current`, memory-stat channels and memory events, paired with the file-cache protocol. | Cgroup charge and events at observed points. The readings do not establish per-file ownership, a continuous maximum or a reclaim guarantee. |

### F. Final count

**23 rows.** **5 derived and matched, 1 conditional on the file and
matched, 3 observed only, 2 undecided and 12 missing.** The final
whole-query tier is **no bound**. The three sized observations and
separate per-attempt readings appear in the [result report](q0-result.md).
All fifteen rows missing at Step A still lack a bound.

## Unknown

Whole-life envelope and continuous physical charge are missing in both
plans. The ledger can state the ownership rule using retain, existing
re-cover and query leases. The stock benchmark collector exposes ordinary
cloneable Arrow batches. No q0 wiring is shown to maintain that lease
across the collector, cache, late I/O and cancellation. The missing pieces
are accountable ownership in the implementation and valid byte bounds.

## Blocked

The schedule completed. Whole-query admission remains unproved. The
observed-only, undecided and missing rows lack bounds or sufficient
witnesses. Retain remains the accepted attribution rule. Last-owner and
I/O teardown evidence are still required for an enforcement claim.
