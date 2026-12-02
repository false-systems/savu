# ClickBench q0 source audit at one partition

## Observed

The saved [q0 plan](coverage-map-plans/clickbench-q00.json) and
[coverage index](coverage-map-plans/coverage-index.json) from PR #12
describe a schema-only provider. Its leaf cannot execute. The plan has
Projection, Single COUNT, CooperativeExec and the schema-only leaf.
[PR #14's audit](first-query-candidates.md#b-clickbench-q0-from-the-saved-plan-and-index)
accounts for named COUNT terms and records the executable scan as missing.

[PR #18's saved Parquet plans and footer summary](https://github.com/false-systems/savu/blob/4bd2db3b69797acc317929bb011dcde718ea4bc8/docs/clickbench-q0-plan.json)
give two local-file cases at one partition:

| Case | Statistics | Saved physical plan |
| --- | --- | --- |
| M | On, exact row count available | `ProjectionExec: 99997497 as count(*) → PlaceholderRowExec` |
| S | Off | `ProjectionExec → AggregateExec: Single count(Int64(1)) → DataSourceExec: parquet`, one file group and one file |

The saved object length is 14,779,976,446 bytes. The footer body is
2,439,316 bytes. The recorded file has 226 groups, 105 leaf columns, no
page indexes, and group row counts of 151,669 to 819,200. The footer
reports 99,997,497 rows. This count was cross-checked against the footer
group counts in PR #18. Row pages were outside that record. Its 9,886,275
bytes from `ParquetMetaData::memory_size` is a structure estimate. Stages
1 and 2 reused the records without fetching any dataset bytes, running
a plan, or sampling memory. [PR #18 report](https://github.com/false-systems/savu/blob/4bd2db3b69797acc317929bb011dcde718ea4bc8/docs/clickbench-q0-parquet-audit.md)

## Proved or derived

The sections label what is **read** in source and what is **inferred**
for the saved file and configuration. DF references use the named crate
at **55.2.0**, source revision
[`500744d5`](https://github.com/apache/datafusion/tree/500744d5c25499055e3b2ca46b022bc425989203).
PQ, AA and AB refer to Parquet, Arrow Array and Arrow Buffer **59.3.2**.
OS is object_store **0.13.2**. Paths in dependency references start at
that crate's `src/`. Versions are from
[`tools/coverage-map/Cargo.lock`](../tools/coverage-map/Cargo.lock).
The benchmark paths start at the upstream repository root.

### 1. Registration, plan selection and the empty projection

**Read.** `RunOpt::run` starts with common settings, applies explicit
configuration, sets `binary_as_string`, applies the requested pushdown
flags and registers the table before the first query.
`CommonOpt::config/update_config` starts from `SessionConfig::from_env` and
applies requested partition and batch settings. The ordinary unsorted
single-file registration uses `register_parquet("hits_raw", ...)` with
default read options, then creates the `hits` view with the `EventDate`
cast. The optional sort-order DDL and simulated latency store are
outside these saved settings. The default local object store resolves
`file://` to `LocalFileSystem`. [ClickBench runner, lines 37–40, 69–76, 155–216 and 287–349](https://github.com/apache/datafusion/blob/500744d5c25499055e3b2ca46b022bc425989203/benchmarks/src/clickbench.rs)
· [Common options, lines 46–52, 79–99 and 143–154](https://github.com/apache/datafusion/blob/500744d5c25499055e3b2ca46b022bc425989203/benchmarks/src/util/options.rs)
· DF execution `object_store.rs`, `DefaultObjectStoreRegistry::new`, 207–215.

**Read.** `SessionContext::register_parquet` creates Parquet listing
options and delegates to `register_listing_table`. The latter infers
schema when none was supplied, builds a `ListingTable` and installs the
runtime's statistics cache. `ListingOptions::infer_schema` lists and passes
the file objects to `ParquetFormat::infer_schema`. `ListingTable::scan_with_args`
sets projection and file groups on `FileScanConfig`. `ParquetFormat::create_physical_plan`
installs a cached reader factory on `ParquetSource` and returns
`DataSourceExec`. DF core `execution/context/parquet.rs:66–85`,
`execution/context/mod.rs:1841–1863`, catalog-listing `options.rs:275–306`,
`table.rs:506–513,651–670`, datasource-parquet `file_format.rs:331–411,485–522`.

**Read and inferred for M.** Statistics collection defaults to true.
`ListingTable::list_files_for_scan` fetches or reuses file statistics
when enabled. `DFParquetMetadata::statistics_from_parquet_metadata`
sums group rows and marks the result exact. `Count::value_from_stats`
requires `Precision::Exact(num_rows)` and the non-distinct COUNT-star
literal with an `i64` conversion that fits. `AggregateStatistics::optimize`
accepts the ungrouped, unfiltered Single aggregate and replaces the
entire input when all aggregate expressions resolve. The saved M plan
therefore executes a projection over one placeholder row. Registration
and planning still occurred before the optimizer could do this.
`PlaceholderRowExec::data/execute` constructs one row, and
`ProjectionStream::poll_next` materializes the literal.
DF common `config.rs:844–848`, catalog-listing
`table.rs:830–849,1004–1046`, datasource-parquet `metadata.rs:400–402,442–491`,
functions-aggregate `count.rs:386–420`, physical-optimizer
`aggregate_statistics.rs:52–102,115–129`, physical-plan
`placeholder_row.rs:73–93,167–187`, `projection.rs:679–706`.

**Read and inferred for S.** With statistics off, `list_files_for_scan`
creates unknown statistics. The optimizer then has no exact row count
for its rewrite. The COUNT argument is a literal, and the query has no
predicate or data-column reference. `OptimizeProjections` collects needed
aggregate input columns and passes `Some([])` to the scan. The physical
planner forwards that projection, and `with_projection_indices` pushes
even an empty explicit projection into the source. The file-scan
formatter omits the projection when the projected schema is empty.
This explains the recorded plan display. With statistics on but no
usable exact count, the same source behavior is conditional on the
physical plan retaining this empty-projection scan. DF optimizer
`optimize_projections/mod.rs:142–224,269–281`, core
`physical_planner.rs:558–583`, catalog-listing `table.rs:834–842`,
datasource `file_scan_config/mod.rs:386–409,732–770`,
datasource-parquet `source.rs:692–707`, functions-aggregate `count.rs:403–420`.

**Read.** `DecoderProjection::try_new` builds the mask from the projected
expressions. `build_projection_read_plan/root_level_plan` accepts an empty
root list, and `ProjectionMask::roots` then selects no leaves.
`InMemoryRowGroup::fetch_ranges` only requests selected leaf chunks. The
decoder enters `NeedsData` only when the list is nonempty. With no
selected reader, `ArrayReaderBuilder::build_array_reader` uses
`make_empty_array_reader(row_count)`. Its `read_records` advances the
row count by at most the batch size and `consume_batch` makes an empty
struct with that length. `ParquetRecordBatchReader::next_inner` converts
that struct to a batch. `Projector::project_batch` uses an explicit row
count when the column vector is empty. DF datasource-parquet
`decoder_projection.rs:81–133,148–159`,
`projection_read_plan.rs:474–493,797–813` and PQ `arrow/mod.rs:309–328,380–386`,
`arrow/in_memory_row_group.rs:58–130`,
`arrow/push_decoder/reader_builder/mod.rs:748–807`,
`arrow/array_reader/builder.rs:180–203,445–455,582–607`,
`arrow/array_reader/empty_array.rs:26–73`,
`arrow/arrow_reader/mod.rs:1565–1642` and DF physical-expr `projection.rs:952–970`.

**Inferred.** S opens a real Parquet scan and drives the row-group reader
and Single COUNT. For this empty mask, it issues no column-chunk or
page reads and invokes no column decode. The logical rows
come from metadata and are emitted as zero-column batches. M skips even
that loop. The largest saved group can create many batches over time.
The group count does not make them simultaneously resident. No value
page-processing bound follows from either path. PQ
`arrow/push_decoder/reader_builder/mod.rs:696–747,748–807` and
DF datasource-parquet `push_decoder.rs:301–321,393–423` and DF physical-plan
`aggregates/aggregate_stream.rs:336–390`.

### 2. Scan and registration containers and lifetimes

The holders below are source structures. Their reachability describes
lifetime and overlap. Byte caps are identified in section 3.
No container in this table submits a pool reservation on these paths.

| Path and container | Read from source | Inferred lifetime and pool boundary |
| --- | --- | --- |
| M, S. File URL, store, file descriptors, file list and groups | `ListingTableUrl::list_all_files` resolves a single file through the object store. `list_files_for_scan` holds listing streams, a dedup set, statistics futures and the collected file group. `FileScanConfig` owns the resulting file-group descriptors. DF datasource `url.rs:247–323`, catalog-listing `table.rs:804–849,651–668`. | Listing temporaries drop on return. The registered table, a list cache if enabled, or the plan can keep descriptors. This is path and file state with no pool request. |
| M, S. Metadata future, local range worker and file handle | `ParquetFormat::infer_schema` awaits per-file schema work. `DFParquetMetadata::fetch_metadata_from_store` awaits each suffix or decoder request. `LocalFileSystem::get_ranges` copies ranges, opens a single file inside a job and collects `read_range` results. The Tokio path awaits `spawn_blocking`. DF datasource-parquet `file_format.rs:349–380`, `metadata.rs:289–343` and OS `local.rs:447–459,976–1029`, `util.rs:79–87`. | The local job owns each read's Vec, descriptors and handle until it returns. Its returned `Bytes` move into the decoder. Each call closes its file descriptor when the job returns. Dropping the outer future cannot prove a started blocking job stopped. Tokio 1.54.1 `task/blocking.rs:106–119`, `runtime/task/join.rs:17–31,189–195`. |
| M, S. Raw footer ranges and metadata parser | The metadata push decoder holds range and buffer Vecs and parser state. `PushBuffers::get_bytes` returns slices of saved `Bytes`. The footer body is parsed with the compact-Thrift reader. Page-index load depends on policy and recorded offsets. PQ `file/metadata/push_decoder.rs:222–254,368–456`, `util/push_buffers.rs:96–123,215–226`, `file/metadata/parser.rs:229–234`, `file/metadata/thrift/mod.rs:745–849`. | The suffix and full-body buffers can overlap in one decoder. The parser sees a view of one of them. Range buffers drop with the metadata fetch. The parsed graph and temporary decode allocations coexist before that drop. No column data-page buffers are created for the saved file. |
| M, S. Parsed metadata, schema, cache and per-column statistics | `fetch_metadata` returns an Arc on a valid cache hit or installs one on a cacheable miss. `infer_schema` builds and merges Arrow schemas. ListingTable can cache file statistics independently. DF datasource-parquet `metadata.rs:188–241,245–285,370–402,442–491`, `file_format.rs:349–411` and DF catalog-listing `table.rs:1004–1046` and DF execution `cache/cache_manager.rs:253–294,373–408`. | The reader, planning future or schema converter releases its own reference. The runtime can keep the underlying metadata or statistics alive beyond the query. A cache entry limit covers its accounting units. It does not cover cold construction, all live references or the allocator. |
| S. File work source, planner queues and metrics | `FileScanConfig::open_with_args` builds one cooperative FileStream per opened partition. `ScanState` has the unopened work source, a ready-planner deque, a morsel deque, one pending I/O planner and one active stream. DF datasource `file_scan_config/mod.rs:700–730`, `file_stream/builder.rs:97–142`, `file_stream/scan_state.rs:72–105,125–290`. | The single file moves from unopened work to planner to reader. A reader yields one current batch. The queues store work and streams. They are dropped with the FileStream or drained on completion. |
| S. Per-file opener, cached reader and group preparation | `ParquetMorselPlanner` transitions through file preparation, metadata load, schema/filter preparation, row-group access and build. `ParquetFileReader` owns file/metric/store/cache references. `PreparedParquetOpen` holds schemas, projection, optional pruners/predicates and reader. DF datasource-parquet `reader.rs:138–162,179–209,269–301`, `opener/mod.rs:505–595,641–718,824–861,903–936,1084–1148`. | Ready states replace the prior state. The live group access plan derives from footer group metadata. Metadata can be warm from registration, or load on a miss before the decoder is built. No separate allocation admission occurs. |
| S. Page-index, bloom and filter structures | Initial metadata options request `Skip` for page indexes. `should_load_page_index` returns false without a predicate. `load_bloom_filters` still constructs a Vec of empty entries, one per group. Filter, page/bloom I/O and runtime pruning need a predicate. DF datasource-parquet `opener/mod.rs:903–928,1164–1194,1214–1232,1302–1329,1438–1498,1508–1542`. | This case has no masks for a row predicate, no bloom/index data reads at scan time, and no active predicate cache. The transient bloom Vec, group selection and projection mask still exist. They are distinct from column pages. |
| S. Decoder, group plan and current Arrow reader | `build_stream` builds a decoder and a pending `VecDeque<RgPlanEntry>`. `PushDecoderStreamState` stores both, the file reader, projector, metrics and one optional active record-batch reader. The Parquet group builder creates an `InMemoryRowGroup` and column-chunk slots even if none will be filled. DF datasource-parquet `opener/mod.rs:1424–1498,1548–1561`, `push_decoder.rs:249–275,301–321,393–423` and PQ `arrow/push_decoder/reader_builder/data.rs:79–110,181–220`, `arrow/push_decoder/reader_builder/mod.rs:748–807`. | There is one live group reader and pending work for later groups. Requested ranges, if any, would be pushed to the decoder and moved to row-group chunks. They are empty here. Group reader state drops before advancing to the next reader, with plan metadata held until stream drop or by the cache. |
| S. Zero-column batch and handoff | `EmptyArrayReader::consume_batch` creates empty struct metadata. `ParquetRecordBatchReader::next_inner` and `DecoderProjection::map` yield a zero-column RecordBatch with the row count. The stream yields it to AggregateStream. PQ `arrow/array_reader/empty_array.rs:59–73`, `arrow/arrow_reader/mod.rs:1565–1642` and DF datasource-parquet `decoder_projection.rs:148–159`, `push_decoder.rs:301–312` and DF physical-plan `aggregates/aggregate_stream.rs:336–369,372–390`. | Raw/projected headers can overlap during projection. COUNT consumes one current batch and drops the scan stream before finalizing at EOF. The batch header and temporary COUNT literal are present even with zero column backing. Only COUNT has a pool consumer, declared after its startup allocations and updated after each batch. |
| M. Execution placeholder, projection and result | `PlaceholderRowExec` creates one row and a memory stream. `ProjectionStream` maps it to the count literal. Physical-plan `common::collect` collects into a Vec. DF physical-plan `placeholder_row.rs:73–93,167–187`, `projection.rs:679–706`, `common.rs:42–45`. | No scan execution holders exist. Headers, projection array, collector and shared schema are still live as described in the ledger. None declares a pool reservation. |

### 3. Quantities available for a possible bound

**A** is fixed by the selected settings or plan. **B** is available from
validated footer/trailer information before row data. Trailer length is
known after acquiring the trailer. The footer must itself be acquired and
decoded before its contents can justify work that uses them. **C** is
known only during a read or decode. **D** has no established ceiling
from the chosen settings and the information available at the admission
point. A class says when an input can be known. It does not grant
permission to depend on that class.

| Class | Quantity and source | Consequence for q0 |
| --- | --- | --- |
| A | Target partitions 1, batch rows 8,192, metadata hint 524,288, one local file in scope. DF common `config.rs:818,847,949,1227`, datasource `file_scan_config/mod.rs:700–730`, PQ `arrow/array_reader/empty_array.rs:59–73`. | One active group reader on S, no execution reader on M. The hint caps the initial suffix request at `min(file_len, hint)`. It places no cap on a later footer-body request. |
| A | Configured metadata-fetch concurrency defaults to 32. The cache's default metadata-entry budget is 50 MiB by its own size accounting. DF common `config.rs:949`, execution `cache/cache_manager.rs:38,253–294,445–451` and DF datasource-parquet `file_format.rs:352–380`. | One object supplies work here. The cache budget measures resident entries under a size estimator and leaves allocation before insertion and live external references uncovered. |
| A | Number of selected data leaves zero on S, no scan at execution on M. PQ `arrow/mod.rs:309–328`, `arrow/in_memory_row_group.rs:58–130`. | Column page, dictionary, decoded-array and codec bytes are zero for these execution paths. Temporary metadata and row-count batch storage remain. |
| B | File length from the store, and footer byte length and magic from the last eight bytes. `try_decode` asks for the whole body if missing. DF datasource-parquet `metadata.rs:289–341` and PQ `file/metadata/push_decoder.rs:368–434`. | For the saved miss and no page indexes, the named raw buffers total at most 2,963,604 initialized bytes. Before decoding, an external precondition could cap allowed footer bytes. The ordinary path does not request that capacity from a pool. |
| B | Group count, max group rows, column count, group sizes, selected column chunk offsets and compressed/uncompressed sizes, and page-index offsets when present. PQ `file/metadata/mod.rs:649–687,1032–1070`, `arrow/in_memory_row_group.rs:58–130`. | 226 groups, max 819,200 rows and 105 leaf slots describe cardinalities of named containers. A selected unindexed chunk's logical compressed read length would be available. Neither the largest group row count nor the chunk totals are an allocation bound. |
| B / C | With an offset index, individual compressed range lengths can be available after fetching that index. The footer only lists the index's location/length. Without one, page compressed/uncompressed sizes and dictionary entry counts come from page headers. PQ `file/page_index/offset_index.rs:26–43`, `file/metadata/mod.rs:1032–1070`, `file/metadata/thrift/mod.rs:977–993,1182–1240`, `file/serialized_reader.rs:394–462,923–970`. | The saved file has no index. Exact largest page sizes and decoded dictionary footprint cannot be substituted from the footer. For a relevant nonempty projection, chunk sizes are a coarse valid-file bound on fetched encoded bytes, and per-page headers become available only after reading at least those headers. Neither is used by q0 to read data pages. |
| C | Actual decode/parse allocation sizes, temporary collection growth, active task owner and retention at observed instants. PQ `file/metadata/thrift/mod.rs:745–849`, DF datasource-parquet `push_decoder.rs:301–423`. | A source formula can refer to runtime dimensions of identifiable containers. Measurements of those dimensions after they are allocated cannot fund those allocations retroactively. A later checked step would need a bound and a grant before its growth. |
| D | Full metadata parser peak, schema/statistics conversion, container/allocator slack, blocked-worker lifetime after cancellation, runtime and cache overlap, OS read-ahead, file cache and physical charge. OS `local.rs:447–459,976–1029`, `util.rs:79–87` and PQ `file/metadata/mod.rs:272–298`, `file/metadata/thrift/mod.rs:745–849`. See the [ledger](q0-ledger.md#a-holders-accounting-and-bounds). | The store has no independent user-space row read-ahead queue on the local `get_ranges` path. The kernel's cache or read-ahead is outside it. A metadata size estimate after decode cannot bound earlier peak or cgroup charge. These terms keep both paths without a complete source-derived byte bound. |

### 4. Concurrency and visibility

**Read.** Registration can buffer metadata work for several objects,
and scan planning can pipeline multiple files. For the one local file
and partition, the opener emits one final morsel. `ScanState::poll_scan`
admits a single pending planner I/O future and polls one active stream.
The per-file decoder drains one active row-group reader before requesting
another. The local store's per-call ranges are read serially inside a
single job, and the metadata loop awaits each request. DF
datasource-parquet `file_format.rs:352–380`, `metadata.rs:305–341`,
`opener/mod.rs:665–714`, `push_decoder.rs:301–321,393–423` and DF datasource
`file_stream/scan_state.rs:125–162,192–279` and OS `local.rs:447–459`.

**Inferred.** One partition does not mean one live allocation, one
thread, or zero background charge. Within the successful scoped q0,
the decoder and its current group reader coexist with plan/cache state
and the current batch or literal. No separate next-group reader or
data-page read-ahead buffer is created on S. M has no execution reader
and still needs cold planning. Cancellation can leave a started local
worker alive after the awaiting future is dropped. Its charge must
retain its owner until completion for the lease premise to hold.
The source above and Tokio `task/blocking.rs:106–119` establish the
lifetime issue. They do not prove a drain condition in this benchmark.

| Channel | Visible | Outside that channel's evidence |
| --- | --- | --- |
| MemoryPool and the existing diagnostic | S creates one Scalar COUNT reservation after constructing the accumulator and calls fallible growth with 0 for each successful fixed-size update, then unregisters on destruction. M has no AggregateStream. The pool exposes registration, growth/refusal, shrink and unregistration. DF physical-plan `aggregates/aggregate_stream.rs:282–304,336–369,437–477` and DF execution `memory_pool/mod.rs:188–228,384–399,425–450` and Savu `crates/savu/examples/support/pool_effect_readings.rs:184–250`. | Neither case declares Parquet scan/metadata, I/O, batch handoff or result bytes. Pool zero does not establish zero holdings. A zero-byte free is invisible and a shrink does not label the caller or final ownership. |
| Scan/plan metrics and boundary observations | Parquet reader calls can count requested data-range bytes and the opener records metadata-load work. Batch yields expose row count and output schema. The collector can inspect result value, buffer identity and capacity. DF datasource-parquet `reader.rs:238–301`, `opener/mod.rs:921–930`, `push_decoder.rs:301–321,478–500`, AA `record_batch.rs:616–638` and AB `buffer/immutable.rs:251–310`. | A scan byte metric is no allocation or peak witness. The metadata store path bypasses the reader's data-range byte counter. Cached metadata, parser scratch, I/O buffers and their final owners are invisible to the emitted row-count batches. M has no execution scan node to expose S's metrics. |
| Allocator and cgroup observations | Aggregate process requested-live bytes with settlement uncertainty, and sampled cgroup charge. Savu `crates/savu/src/allocator.rs:196–255,281–292` and `crates/savu/src/cgroup.rs:580–590`. [Accounting](../README.md#three-views) | The channels cannot isolate a particular scan holder, establish an all-times maximum, or certify destruction or page return. A whole-process shortfall needs the November 30 witness and baseline conditions before it can contradict. [Procedure](contract-procedure.md#whole-process-counter-comparisons) |

### 5. What would exercise column pages

**Inferred from the saved evidence.** The metadata-only M path exercises
no row read path. S exercises the Parquet opener, group scheduling and
COUNT handoff, with an empty projection and no column decode. Saved q1
retains a predicate on fixed-width `AdvEngineID` (Int16). q20 retains a
`URL LIKE '%google%'` predicate. A data-dependent surviving predicate
requires the corresponding column data for candidate rows whose outcome
cannot be decided from metadata. q1 is the simpler saved candidate for
a future column-page study. It still needs S050 and S523 and bounds for
projected input, selected chunks/pages or pruning, predicate mask,
filter/COUNT overlap, backing ownership and background. q20 has the
same needs plus variable-width URL backing and LIKE work. The saved
leaves are schema-only. They establish the predicate requirements, with
no guarantee which pages a real provider could prune.
[Saved q1 plan](coverage-map-plans/clickbench-q01.json) ·
[Saved schema](coverage-map-plans/schemas.json) ·
[Saved q20 plan](coverage-map-plans/clickbench-q20.json) ·
[PR #14 candidate comparison](first-query-candidates.md#c-candidates-not-a-choice) ·
DF datasource-parquet `opener/mod.rs:1084–1148,1424–1498`.
q0 remains the target.

## Unknown

The cold metadata acquisition and decode path remains an unbounded
edge in this audit. Cold service/session ownership, a usable ceiling
for the parser and metadata/cache overlap, and background coverage
are open in M and S. The number of scan workers and group readers
under the selected settings supplies a concurrency count, without a
bound on these remaining bytes. The file-backed plan and event path
remain unverified by execution. The [ledger](q0-ledger.md) counts
23 named holders or quantities, with 7 derived and 16 missing.

## Blocked

The next step is the human gate. Both paths remain in scope as options.
The saved S tree lacks the explicit `CooperativeExec` node of the
schema-only plan. `FileScanConfig::open_with_args` wraps its stream with
`cooperative(stream)` internally (DF datasource
`file_scan_config/mod.rs:700–730`). That explains a possible leaf-boundary
equivalence but does not prove a literal node match. The gate must decide
how to compare these if S is selected. M has a different execution tree
because the optimizer removes Single COUNT and the scan. No data choice,
run configuration, equivalence exception, or ownership approval is taken
as given.
