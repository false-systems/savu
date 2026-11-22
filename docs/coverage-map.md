# Public workload coverage map

The four existing datasheets cover **none of these 130 complete physical
plans** under the frozen rules. Group A: 0. Group B: 0. Group C: 44.
Group D: 86. These are schema-only plans, not observations of execution.
The classifications are source-backed inferences from the recorded nodes.
Group D means a needed pre-run bound is missing, not that prediction is
impossible. Repository validation is recorded separately from these counts.

## Provenance and scope

Draft PR #12, branch `docs/public-workload-coverage`, starts at
`2f403d11eaa4c4da7e256621190c7d8f91ed9512` from PR #11. Earlier experiments
and frozen evidence remain inherited and unchanged.

Savu pins DataFusion **55.2.0**. Its upstream tag resolves to
[`500744d5c25499055e3b2ca46b022bc425989203`](https://github.com/apache/datafusion/tree/500744d5c25499055e3b2ca46b022bc425989203).
Query SQL, source path and revision are embedded in each plan file.

| Corpus | Source directory at that revision | Queries | Recorded EXPLAIN plans |
|---|---|---:|---:|
| ClickBench | `benchmarks/queries/clickbench/queries/` | 43, q0–q42 | 86 |
| Derived from TPC-H | `benchmarks/queries/` | 22, q1–q22 | 44 |

The ClickBench README distinguishes the standard queries from its extended
queries (`benchmarks/queries/clickbench/README.md:5–17`). Only the standard
43 are included. No performance results are produced for either corpus.

The [sorting rules](coverage-map-rules.md) were committed and pushed before
any workload plan was read or generated. Freeze commit:
`931cf7767e4a447064dc0fc4c846c8289a1828c3`. SHA-256:
`be06fe5d075d512dce670f35e40f68f2a2944263a881a33d35ac36d718edea0f`.
That file has not been edited.

## Planning conditions

Each query has one [JSON file](coverage-map-plans/) containing both settings:
`target_partitions=1` and the planner default, **12** on this aarch64 Mac.
Every effective SQL configuration entry is recorded in each setting. Config
starts from `SessionConfig::new()`, not environment overrides. Batch size is
the default 8,192. Runtime defaults use an unbounded memory pool and enabled
temporary files. These are planning settings, not measured resource limits.
No workload query or spill path was executed. No workload allocator or cgroup
was sampled. Existing gate tests are separately authorized, as described below.

Data files were not supplied. Tables are schema-only, with **unknown statistics**,
one unordered scan partition, no filter pushdown and execution disabled.
Unknown statistics are not a claim of zero rows. The helper uses a provider
whose execution method returns an error. DataFusion's ordinary empty table
would instead report empty statistics.

The eight derived-from-TPC-H schemas and primary-key constraints come from
`benchmarks/src/tpch/mod.rs:46–175`. They match the benchmark's default CSV
schema, not a Parquet view-type conversion (`benchmarks/src/tpch/run.rs:78–81,
325–348`). Query 11 retains the source's default scale-1 fraction. Query 15's
view is registered and removed as a logical definition. No DDL is executed.

ClickBench's schema comes from the footer of the dataset named by
`benchmarks/bench.sh:909–923`:
`https://datasets.clickhouse.com/hits_compatible/hits.parquet`.
Only metadata was fetched, not row pages. Object size: 14,779,976,446 bytes.
ETag: `6b028bb94eecf0ff4e6cde62a0f8fa48-829`.
The metadata range is bytes 14,777,537,122–14,779,976,437, length 2,439,316.
Its SHA-256 is
`d09066b254b8314eff29929fc373416e62992f11bcfd2f1ee6763bf43d0e23b5`.
The final eight bytes of the object supplied its footer length and magic.
Footer statistics were not supplied to the planner.

The helper applies the pinned Parquet binary-to-string and view-schema
transformations, in the same order as
`datafusion/datasource-parquet/src/file_format.rs:397–410`.
The benchmark enables `binary_as_string`
(`benchmarks/src/clickbench.rs:190–198`). The resulting string columns use
Utf8View where the default transformation applies; they are not silently
treated as the existing plain-Utf8 datasheets. The EventDate cast matches
`HITS_VIEW_DDL` at `benchmarks/src/clickbench.rs:33–40`.
All registered column types and nullability are in
[`schemas.json`](coverage-map-plans/schemas.json).

With real files, statistics, ordering and file partitions, join order/build
side, join mode, repartitioning, sorting and aggregate strategy could differ.
This is an inference about missing inputs, not an observation of alternative
plans. These plans describe the recorded schema-only providers.

## Recorder and validation so far

The unpublished Rust helper is in `tools/coverage-map`. It constructs
`EXPLAIN VERBOSE` plans and reads `ExplainExec`'s strings. A final no-op
optimizer observer supplies typed node metadata. Its rendered tree must match
the final EXPLAIN text. It never collects or executes the workload plan.
Every file includes operators, output partitions, grouping types/nullability,
aggregate arguments and filters, and join/sort keys where applicable.
The separate [coverage index](coverage-map-plans/coverage-index.json) annotates
each node by query, setting, statement and path. It includes retained-state
status, input/output partitions, source reference, spill capability, group,
reason and all missing conditions. The original 65 plan files are unchanged.

The first recording pass stopped before writing ClickBench q27. A semicolon
inside its SQL comment exposed the recorder's naive statement splitter.
DataFusion's SQL parser replaced that splitter. A regression test passes, and
restoring the splitter makes it fail. The first 27 query files were preserved
byte-for-byte. Recording then continued with q27–q42 and all 22 remaining
queries. No query, setting or frozen rule changed to resolve this bug.
Raw source SQL is retained. Later statement text is parser-normalized.

Three pure tests passed: execution is refused, statistics remain unknown,
and SQL comments/literals do not split statements. Each check was deliberately
broken and observed to fail before restoration. The build passed. Clippy passed
before the parser fix; a final full gate pass is **not** claimed.
Validation logs are in [validation](coverage-map-plans/validation/).

## Gate decision and validation

The initial session stopped because the repository gate lacked cached evidence
and would execute its tiny fixtures. On **2026-11-22**, the user authorized
the existing gate unchanged. The execution ban still applies to all 65 workload
queries. No gate test may be added, removed, changed or skipped. A failure
stops the stage without a fix or retry. No gate memory figure is recorded or
used by this study. The decision is recorded in `program-log.md`.

The offline reporter is `tools/coverage-map/report.rs`. It reads only saved
JSON. Its binary has no test harness. Existing test functions and gate commands
are unchanged; only the new source file is added to the helper task's input
declaration. It does not call DataFusion or a memory sampler.

Reproduce the classification, without regenerating plans:

```sh
cargo run --locked --offline --manifest-path tools/coverage-map/Cargo.toml \
  --bin coverage-report -- "$PWD"
```

The full gate runs after this report is committed. Its exact-commit outcome
and receipt are recorded in [PR #12](https://github.com/false-systems/savu/pull/12)
and the working-copy handover. No result from that gate contributes a memory
figure or changes a classification here.

The offline reporter rejected an empty corpus with exit 1 (`expected65 query
files, found0`) and a copied plan with a deliberately invalid engine version
with exit 1 (`unexpected provenance`). Running it again on the untouched saved
corpus reproduced the report tables, candidate list and coverage index exactly.
These were manual reporter checks, not additions or changes to gate tests.

## How the frozen rules apply

**Inferred from plans and the source below.** A grouping node alone does not
make a query covered. Non-grouped aggregation uses `AggregateStream`, not the
four sheets' `SingleHashAggregateStream`. Sorting, TopK, buffered filters,
joins, queues, merges and stored scalar-subquery results need other sheets.
Every query has at least one such blocker or a D condition. Therefore no whole
query is B, even though many individual hash aggregates are B.

The single/partial/final grouped paths differ. The plans contain no displayed
aggregate limit or ordering-mode override. With migration enabled, the pinned
dispatch selects the corresponding hash streams. Temporary files are enabled,
unlike all four sheets. Even without an actual spill, the single stream's
reservation calculation includes a spill-sort allowance when that context
exists. An apparent Int64/COUNT match is not silently credited as A.

A filter's buffered payload is its **projected output**, not every input
column. The hash-join retained payload in this map is its left/build side.
The current probe batch and expression temporaries stay in the frozen rule's
excluded current-batch category; this is not whole-process coverage.
Scalar-subquery nodes are classified by their stored scalar results, not by
the entire main-query output schema. Their child plans are counted too.

**Width judgments.** An unrestricted Utf8/Utf8View schema supplies no value-byte
bound. No maximum is imported from a benchmark generator or sampled data.
Three constraints are visible in these plans and are propagated through
columns and aliases: the FRANCE/GERMANY filters in derived query 7 bound the
retained nation values to seven bytes; the MAIL/SHIP filter in query 12 bounds
ship-mode values to four; `substr(c_phone,1,2)` in query 22 returns at most
two Unicode scalar values, hence at most eight UTF-8 bytes. These are value
widths, not buffer-capacity or memory bounds. Before a filter applies, an
upstream queue may still retain unconstrained strings. Query 22 still has
unbounded full phone strings in its filter/build state. Query 7 and query 12
are C at one partition, not automatically D because their keys are Utf8.

An exact COUNT DISTINCT accumulator retains a set of distinct values. A
rewrite into a separate fixed-width grouped aggregate is classified by that
actual plan instead. Unknown fixed-width group count alone is not D. This
distinction matters for ClickBench q4 versus q9. LIMIT and TopK bound result
rows, not string bytes or input aggregation state.

## Source inventory and spill capability

**Read from source**, DataFusion 55.2.0 at the revision above. Links name the
file and starting line; functions and relevant lines are listed explicitly.
Capabilities are conditional paths, not evidence that spilling occurred.
`coverage-index.json` attaches these reference IDs to every physical node.
No unrecognized operator was silently treated as covered.

| Reference / node | Retention and spill behavior | Pinned source, function and lines |
|---|---|---|
| SCAN / SchemaOnlyScan | Synthetic leaf; execution refused; unknown statistics. No retained execution state is invented. Real scan/decode memory is outside this map. | `tools/coverage-map/src/main.rs`, `SchemaOnlyScan::execute` and `statistics_from_inputs` |
| PROJECTION / ProjectionExec | Projects one incoming batch; no cross-batch payload store or own spill path in this stream. | [projection.rs](https://github.com/apache/datafusion/blob/500744d5c25499055e3b2ca46b022bc425989203/datafusion/physical-plan/src/projection.rs#L696), `ProjectionStream::poll_next`, 696–706 |
| LIMIT / GlobalLimitExec | Counters and current-batch slicing; no retained history or own spill path. | [limit.rs](https://github.com/apache/datafusion/blob/500744d5c25499055e3b2ca46b022bc425989203/datafusion/physical-plan/src/limit.rs#L660), `stream_limit` / `LimitStream::poll_next`, 660–703 |
| COOP / CooperativeExec | Poll/yield wrapper; no own retained row collection or disk spill. | [coop.rs](https://github.com/apache/datafusion/blob/500744d5c25499055e3b2ca46b022bc425989203/datafusion/physical-plan/src/coop.rs#L144), `CooperativeStream::poll_next`, 144–164 |
| FILTER / FilterExec | LimitedBatchCoalescer retains filtered, projected batches; no own disk spill. | [filter.rs](https://github.com/apache/datafusion/blob/500744d5c25499055e3b2ca46b022bc425989203/datafusion/physical-plan/src/filter.rs#L597), `execute`, 597–621; `FilterExecStream::poll_next`, 1264–1333 |
| GLOBAL_AGG / ungrouped AggregateExec | Accumulator state across batches; updates then requests memory; error propagates, no disk-spill branch here. | [aggregate_stream.rs](https://github.com/apache/datafusion/blob/500744d5c25499055e3b2ca46b022bc425989203/datafusion/physical-plan/src/aggregates/aggregate_stream.rs#L344), `AggregateStream` polling, 344–376 |
| PARTIAL_AGG / grouped Partial | Hash table/accumulator state; emits intermediate state on exhaustion, rather than writing its own disk spill. | [hash_stream.rs](https://github.com/apache/datafusion/blob/500744d5c25499055e3b2ca46b022bc425989203/datafusion/physical-plan/src/aggregates/hash_stream.rs#L640), `PartialHashAggregateStream` reading handler, 640–674 |
| FINAL_AGG / grouped Final or FinalPartitioned | Hash table/accumulator state; disk spill and sorted replay when temporary files are enabled. | [hash_stream.rs](https://github.com/apache/datafusion/blob/500744d5c25499055e3b2ca46b022bc425989203/datafusion/physical-plan/src/aggregates/hash_stream.rs#L1036), `FinalHashAggregateStream::new`, 1036–1052; reading/spilling handlers, 1177–1206 and 1257–1295 |
| SINGLE_AGG / grouped Single or SinglePartitioned | Hash table/accumulator state; spill context, spill-sort allowance and sorted replay. | [single_stream.rs](https://github.com/apache/datafusion/blob/500744d5c25499055e3b2ca46b022bc425989203/datafusion/physical-plan/src/aggregates/single_stream.rs#L345), `new`, 345–361; `reservation_size_for_table`, 393–407; `SingleSpillContext`, 104–131 |
| JOIN / HashJoinExec | Retains build batches and table. Audited build path propagates reservation refusal; its comment mentioning spill is not an implemented disk-spill branch. | [joins/hash_join/exec.rs](https://github.com/apache/datafusion/blob/500744d5c25499055e3b2ca46b022bc425989203/datafusion/physical-plan/src/joins/hash_join/exec.rs#L2256), `collect_left_input` fold, 2256–2285 |
| SORT / SortExec | Retains batches; external sort can write spill runs and retry the reservation. | [sorts/sort.rs](https://github.com/apache/datafusion/blob/500744d5c25499055e3b2ca46b022bc425989203/datafusion/physical-plan/src/sorts/sort.rs#L799), `reserve_memory_for_batch_and_maybe_spill`, 799–820; `sort_and_spill_in_mem_batches`, 469 onward |
| TOPK / SortExec(TopK) | Heap, row keys and retained batch entries; compact then resize reservation; error propagates without own disk spill. | [topk/mod.rs](https://github.com/apache/datafusion/blob/500744d5c25499055e3b2ca46b022bc425989203/datafusion/physical-plan/src/topk/mod.rs#L450), `TopK::insert_batch`, 450–470 |
| REPARTITION / RepartitionExec | Queued batches; reservation refusal can write a spill and enqueue a marker. | [repartition/mod.rs](https://github.com/apache/datafusion/blob/500744d5c25499055e3b2ca46b022bc425989203/datafusion/physical-plan/src/repartition/mod.rs#L224), `OutputChannel::send`, 224–243 |
| COALESCE / CoalescePartitionsExec | Multi-partition channel buffers batches; no own disk spill. The one-input bypass is not the retained multi-input path. | [coalesce_partitions.rs](https://github.com/apache/datafusion/blob/500744d5c25499055e3b2ca46b022bc425989203/datafusion/physical-plan/src/coalesce_partitions.rs#L199), `execute`, 199–260 |
| MERGE / SortPreservingMergeExec | Buffered input streams and merge state; no own spill writer. Child operators may spill. | [sorts/sort_preserving_merge.rs](https://github.com/apache/datafusion/blob/500744d5c25499055e3b2ca46b022bc425989203/datafusion/physical-plan/src/sorts/sort_preserving_merge.rs#L337), `execute`, 337–407 |
| SCALAR / ScalarSubqueryExec | Retains scalar results after subquery execution. No own disk spill. | [scalar_subquery.rs](https://github.com/apache/datafusion/blob/500744d5c25499055e3b2ca46b022bc425989203/datafusion/physical-plan/src/scalar_subquery.rs#L350), `execute_subqueries` and `execute_scalar_subquery`, 350–403 |

Supporting source: aggregate dispatch is
[`aggregates/mod.rs`, `execute_typed` and path predicates, 1150–1282](https://github.com/apache/datafusion/blob/500744d5c25499055e3b2ca46b022bc425989203/datafusion/physical-plan/src/aggregates/mod.rs#L1150).
Distinct grouped COUNT inserts `(group,value)` into its set in
[`aggregate/count_distinct/groups.rs`, `update_batch`, 67–82](https://github.com/apache/datafusion/blob/500744d5c25499055e3b2ca46b022bc425989203/datafusion/functions-aggregate-common/src/aggregate/count_distinct/groups.rs#L67).
The bounded substring uses character boundaries and collects a new Utf8 array:
[`unicode/substr.rs`, `get_true_start_end` and `generic_string_substr`, 155–219, 322–353](https://github.com/apache/datafusion/blob/500744d5c25499055e3b2ca46b022bc425989203/datafusion/functions/src/unicode/substr.rs#L155).
Default temporary files are selected in
[`disk_manager.rs`, `DiskManagerBuilder::default`, 57–65](https://github.com/apache/datafusion/blob/500744d5c25499055e3b2ca46b022bc425989203/datafusion/execution/src/disk_manager.rs#L57).

## Immediate-gain summary

The complete ordered list below has **680 narrowly specified candidates**.
It keeps payload types, nullability, input/output partitions, aggregate mode,
typed arguments, sort limit/order and partition expressions separate. These
are candidate sheet conditions, not 680 proposed implementation projects.
Original expressions remain in the plan files. Argument roles distinguish
literal 1, group-key arguments and other inputs/expressions; scalar-expression
temporary storage remains outside the retained-state map.

| Candidate | Shape, one partition | Whole queries moved to A | Query | Still needed for that query |
|---|---|---:|---|---|
| S553 | Buffered filter, one non-null Int64 output column | 1 | ClickBench q19 | No other retained-state sheet; excluded runtime conditions still apply |
| S050 | Non-grouped Single COUNT(*) | 1 | ClickBench q0 | Same |
| S029 | Non-grouped Single COUNT(*), SUM(Int64), AVG(Float64) | 1 | ClickBench q2 | Same |
| S089 | Non-grouped Single MIN(Date32), MAX(Date32) | 1 | ClickBench q6 | Same |
| S147 | Non-grouped Single AVG(Float64) | 1 | ClickBench q3 | Same |
| S150 | Non-grouped Single SUM(Int64), COUNT(non-null Int64) | 1 | ClickBench q29 | Same |

All other single candidates have immediate gain zero. No single candidate
moves a default-partition plan or a derived-from-TPC-H query to A. For example,
S050 also appears in ClickBench q1 and q20 at one partition, but both still
need the empty-output buffered-filter sheet S523. The bundle S050+S523 covers
those two as well as q0; that is not credited as a gain of three for S050.
These are counts under frozen conditions, not recommendations to build.

## What is still unknown

- Plans with actual data statistics, file layout and ordering.
- Runtime key-width bounds, ownership, memory consumption and physical safety.
- Whether any proposed sheet can establish its conditions or a useful bound.
- Dynamic spill behavior, data-dependent state sizes and missing background coverage.
<!-- generated coverage tables -->

## Coverage counts

Query counts, not node counts. Default target partitions = 12.

| Workload | Setting | A | B | C | D | Total |
|---|---|---:|---:|---:|---:|---:|
| clickbench | one | 0 | 0 | 19 | 24 | 43 |
| clickbench | default | 0 | 0 | 16 | 27 | 43 |
| derived-from-tpch | one | 0 | 0 | 8 | 14 | 22 |
| derived-from-tpch | default | 0 | 0 | 1 | 21 | 22 |

## Per-query decisions

One reason is selected lexically within the worst group. Full typed shapes and all blockers are in [coverage-index.json](coverage-map-plans/coverage-index.json).

| Query | Setting | Group | Repartition | Main reason |
|---|---|---|---|---|
| [clickbench-q00](coverage-map-plans/clickbench-q00.json) | one | C | false | AggregateExec: retained operator class has no datasheet |
| [clickbench-q00](coverage-map-plans/clickbench-q00.json) | default | C | true | AggregateExec: retained operator class has no datasheet |
| [clickbench-q01](coverage-map-plans/clickbench-q01.json) | one | C | false | AggregateExec: retained operator class has no datasheet |
| [clickbench-q01](coverage-map-plans/clickbench-q01.json) | default | C | true | AggregateExec: retained operator class has no datasheet |
| [clickbench-q02](coverage-map-plans/clickbench-q02.json) | one | C | false | AggregateExec: retained operator class has no datasheet |
| [clickbench-q02](coverage-map-plans/clickbench-q02.json) | default | C | true | AggregateExec: retained operator class has no datasheet |
| [clickbench-q03](coverage-map-plans/clickbench-q03.json) | one | C | false | AggregateExec: retained operator class has no datasheet |
| [clickbench-q03](coverage-map-plans/clickbench-q03.json) | default | C | true | AggregateExec: retained operator class has no datasheet |
| [clickbench-q04](coverage-map-plans/clickbench-q04.json) | one | C | false | AggregateExec: retained operator class has no datasheet |
| [clickbench-q04](coverage-map-plans/clickbench-q04.json) | default | C | true | AggregateExec: retained operator class has no datasheet |
| [clickbench-q05](coverage-map-plans/clickbench-q05.json) | one | D | false | AggregateExec: no pre-run bound on key bytes for SearchPhrase@0 |
| [clickbench-q05](coverage-map-plans/clickbench-q05.json) | default | D | true | AggregateExec: no pre-run bound on key bytes for alias1@0 |
| [clickbench-q06](coverage-map-plans/clickbench-q06.json) | one | C | false | AggregateExec: retained operator class has no datasheet |
| [clickbench-q06](coverage-map-plans/clickbench-q06.json) | default | C | true | AggregateExec: retained operator class has no datasheet |
| [clickbench-q07](coverage-map-plans/clickbench-q07.json) | one | C | false | FilterExec: retained operator class has no datasheet |
| [clickbench-q07](coverage-map-plans/clickbench-q07.json) | default | C | true | FilterExec: retained operator class has no datasheet |
| [clickbench-q08](coverage-map-plans/clickbench-q08.json) | one | C | false | SortExec(TopK): retained operator class has no datasheet |
| [clickbench-q08](coverage-map-plans/clickbench-q08.json) | default | C | true | RepartitionExec: \"RegionID\", index: 0 }, Column { name: \"alias1\", index: 1 }], 12)","partitioning":"Hash","partitions":12,"payload":[{"nullable":false,"type":"Int32","value_byte_bound":0},{"nullable":false,"type":"Int64","value_byte_bound":0}]}: retained operator class has no datasheet |
| [clickbench-q09](coverage-map-plans/clickbench-q09.json) | one | D | false | AggregateExec: no pre-run bound on distinct values per group in count(DISTINCT hits.UserID) |
| [clickbench-q09](coverage-map-plans/clickbench-q09.json) | default | D | true | AggregateExec: no pre-run bound on distinct values per group in count(DISTINCT hits.UserID) |
| [clickbench-q10](coverage-map-plans/clickbench-q10.json) | one | D | false | AggregateExec: no pre-run bound on key bytes for MobilePhoneModel@1 |
| [clickbench-q10](coverage-map-plans/clickbench-q10.json) | default | D | true | AggregateExec: no pre-run bound on key bytes for MobilePhoneModel@0 |
| [clickbench-q11](coverage-map-plans/clickbench-q11.json) | one | D | false | AggregateExec: no pre-run bound on key bytes for MobilePhoneModel@2 |
| [clickbench-q11](coverage-map-plans/clickbench-q11.json) | default | D | true | AggregateExec: no pre-run bound on key bytes for MobilePhoneModel@1 |
| [clickbench-q12](coverage-map-plans/clickbench-q12.json) | one | D | false | AggregateExec: no pre-run bound on key bytes for SearchPhrase@0 |
| [clickbench-q12](coverage-map-plans/clickbench-q12.json) | default | D | true | AggregateExec: no pre-run bound on key bytes for SearchPhrase@0 |
| [clickbench-q13](coverage-map-plans/clickbench-q13.json) | one | D | false | AggregateExec: no pre-run bound on key bytes for SearchPhrase@1 |
| [clickbench-q13](coverage-map-plans/clickbench-q13.json) | default | D | true | AggregateExec: no pre-run bound on key bytes for SearchPhrase@0 |
| [clickbench-q14](coverage-map-plans/clickbench-q14.json) | one | D | false | AggregateExec: no pre-run bound on key bytes for SearchPhrase@1 |
| [clickbench-q14](coverage-map-plans/clickbench-q14.json) | default | D | true | AggregateExec: no pre-run bound on key bytes for SearchPhrase@1 |
| [clickbench-q15](coverage-map-plans/clickbench-q15.json) | one | C | false | SortExec(TopK): retained operator class has no datasheet |
| [clickbench-q15](coverage-map-plans/clickbench-q15.json) | default | C | true | RepartitionExec: \"UserID\", index: 0 }], 12)","partitioning":"Hash","partitions":12,"payload":[{"nullable":false,"type":"Int64","value_byte_bound":0},{"nullable":false,"type":"Int64","value_byte_bound":0}]}: retained operator class has no datasheet |
| [clickbench-q16](coverage-map-plans/clickbench-q16.json) | one | D | false | AggregateExec: no pre-run bound on key bytes for SearchPhrase@1 |
| [clickbench-q16](coverage-map-plans/clickbench-q16.json) | default | D | true | AggregateExec: no pre-run bound on key bytes for SearchPhrase@1 |
| [clickbench-q17](coverage-map-plans/clickbench-q17.json) | one | D | false | AggregateExec: no pre-run bound on key bytes for SearchPhrase@1 |
| [clickbench-q17](coverage-map-plans/clickbench-q17.json) | default | D | true | AggregateExec: no pre-run bound on key bytes for SearchPhrase@1 |
| [clickbench-q18](coverage-map-plans/clickbench-q18.json) | one | D | false | AggregateExec: no pre-run bound on key bytes for SearchPhrase@2 |
| [clickbench-q18](coverage-map-plans/clickbench-q18.json) | default | D | true | AggregateExec: no pre-run bound on key bytes for SearchPhrase@2 |
| [clickbench-q19](coverage-map-plans/clickbench-q19.json) | one | C | false | FilterExec: retained operator class has no datasheet |
| [clickbench-q19](coverage-map-plans/clickbench-q19.json) | default | C | true | FilterExec: retained operator class has no datasheet |
| [clickbench-q20](coverage-map-plans/clickbench-q20.json) | one | C | false | AggregateExec: retained operator class has no datasheet |
| [clickbench-q20](coverage-map-plans/clickbench-q20.json) | default | D | true | RepartitionExec: no pre-run bound on URL:Utf8View |
| [clickbench-q21](coverage-map-plans/clickbench-q21.json) | one | D | false | AggregateExec: no pre-run bound on key bytes for SearchPhrase@1; retained extremum bytes in min(hits.URL) |
| [clickbench-q21](coverage-map-plans/clickbench-q21.json) | default | D | true | AggregateExec: no pre-run bound on key bytes for SearchPhrase@0; retained extremum bytes in min(hits.URL) |
| [clickbench-q22](coverage-map-plans/clickbench-q22.json) | one | D | false | AggregateExec: no pre-run bound on key bytes for SearchPhrase@3; retained extremum bytes in min(hits.URL); retained extremum bytes in min(hits.Title); distinct values per group in count(DISTINCT hits.UserID) |
| [clickbench-q22](coverage-map-plans/clickbench-q22.json) | default | D | true | AggregateExec: no pre-run bound on key bytes for SearchPhrase@0; retained extremum bytes in min(hits.URL); retained extremum bytes in min(hits.Title); distinct values per group in count(DISTINCT hits.UserID) |
| [clickbench-q23](coverage-map-plans/clickbench-q23.json) | one | D | false | FilterExec: no pre-run bound on Title:Utf8View; URL:Utf8View; Referer:Utf8View; FlashMinor2:Utf8View; UserAgentMinor:Utf8View; MobilePhoneModel:Utf8View; Params:Utf8View; SearchPhrase:Utf8View; PageCharset:Utf8View; OriginalURL:Utf8View; HitColor:Utf8View; BrowserLanguage:Utf8View; BrowserCountry:Utf8View; SocialNetwork:Utf8View; SocialAction:Utf8View; SocialSourcePage:Utf8View; ParamOrderID:Utf8View; ParamCurrency:Utf8View; OpenstatServiceName:Utf8View; OpenstatCampaignID:Utf8View; OpenstatAdID:Utf8View; OpenstatSourceID:Utf8View; UTMSource:Utf8View; UTMMedium:Utf8View; UTMCampaign:Utf8View; UTMContent:Utf8View; UTMTerm:Utf8View; FromTag:Utf8View |
| [clickbench-q23](coverage-map-plans/clickbench-q23.json) | default | D | true | FilterExec: no pre-run bound on Title:Utf8View; URL:Utf8View; Referer:Utf8View; FlashMinor2:Utf8View; UserAgentMinor:Utf8View; MobilePhoneModel:Utf8View; Params:Utf8View; SearchPhrase:Utf8View; PageCharset:Utf8View; OriginalURL:Utf8View; HitColor:Utf8View; BrowserLanguage:Utf8View; BrowserCountry:Utf8View; SocialNetwork:Utf8View; SocialAction:Utf8View; SocialSourcePage:Utf8View; ParamOrderID:Utf8View; ParamCurrency:Utf8View; OpenstatServiceName:Utf8View; OpenstatCampaignID:Utf8View; OpenstatAdID:Utf8View; OpenstatSourceID:Utf8View; UTMSource:Utf8View; UTMMedium:Utf8View; UTMCampaign:Utf8View; UTMContent:Utf8View; UTMTerm:Utf8View; FromTag:Utf8View |
| [clickbench-q24](coverage-map-plans/clickbench-q24.json) | one | D | false | FilterExec: no pre-run bound on SearchPhrase:Utf8View |
| [clickbench-q24](coverage-map-plans/clickbench-q24.json) | default | D | true | FilterExec: no pre-run bound on SearchPhrase:Utf8View |
| [clickbench-q25](coverage-map-plans/clickbench-q25.json) | one | D | false | FilterExec: no pre-run bound on SearchPhrase:Utf8View |
| [clickbench-q25](coverage-map-plans/clickbench-q25.json) | default | D | true | FilterExec: no pre-run bound on SearchPhrase:Utf8View |
| [clickbench-q26](coverage-map-plans/clickbench-q26.json) | one | D | false | FilterExec: no pre-run bound on SearchPhrase:Utf8View |
| [clickbench-q26](coverage-map-plans/clickbench-q26.json) | default | D | true | FilterExec: no pre-run bound on SearchPhrase:Utf8View |
| [clickbench-q27](coverage-map-plans/clickbench-q27.json) | one | D | false | FilterExec: no pre-run bound on URL:Utf8View |
| [clickbench-q27](coverage-map-plans/clickbench-q27.json) | default | D | true | FilterExec: no pre-run bound on URL:Utf8View |
| [clickbench-q28](coverage-map-plans/clickbench-q28.json) | one | D | false | AggregateExec: no pre-run bound on key bytes for regexp_replace(Referer@0, ^https?://(?:www\.)?([^/]+)/.*$, \1); retained extremum bytes in min(hits.Referer) |
| [clickbench-q28](coverage-map-plans/clickbench-q28.json) | default | D | true | AggregateExec: no pre-run bound on key bytes for regexp_replace(hits.Referer,Utf8("^https?://(?:www\.)?([^/]+)/.*$"),Utf8("\1"))@0; retained extremum bytes in min(hits.Referer) |
| [clickbench-q29](coverage-map-plans/clickbench-q29.json) | one | C | false | AggregateExec: retained operator class has no datasheet |
| [clickbench-q29](coverage-map-plans/clickbench-q29.json) | default | C | true | AggregateExec: retained operator class has no datasheet |
| [clickbench-q30](coverage-map-plans/clickbench-q30.json) | one | C | false | FilterExec: retained operator class has no datasheet |
| [clickbench-q30](coverage-map-plans/clickbench-q30.json) | default | D | true | RepartitionExec: no pre-run bound on SearchPhrase:Utf8View |
| [clickbench-q31](coverage-map-plans/clickbench-q31.json) | one | C | false | FilterExec: retained operator class has no datasheet |
| [clickbench-q31](coverage-map-plans/clickbench-q31.json) | default | D | true | RepartitionExec: no pre-run bound on SearchPhrase:Utf8View |
| [clickbench-q32](coverage-map-plans/clickbench-q32.json) | one | C | false | SortExec(TopK): retained operator class has no datasheet |
| [clickbench-q32](coverage-map-plans/clickbench-q32.json) | default | C | true | RepartitionExec: \"WatchID\", index: 0 }, Column { name: \"ClientIP\", index: 1 }], 12)","partitioning":"Hash","partitions":12,"payload":[{"nullable":false,"type":"Int64","value_byte_bound":0},{"nullable":false,"type":"Int32","value_byte_bound":0},{"nullable":false,"type":"Int64","value_byte_bound":0},{"nullable":true,"type":"Int64","value_byte_bound":0},{"nullable":true,"type":"UInt64","value_byte_bound":0},{"nullable":true,"type":"Float64","value_byte_bound":0}]}: retained operator class has no datasheet |
| [clickbench-q33](coverage-map-plans/clickbench-q33.json) | one | D | false | AggregateExec: no pre-run bound on key bytes for URL@0 |
| [clickbench-q33](coverage-map-plans/clickbench-q33.json) | default | D | true | AggregateExec: no pre-run bound on key bytes for URL@0 |
| [clickbench-q34](coverage-map-plans/clickbench-q34.json) | one | D | false | AggregateExec: no pre-run bound on key bytes for URL@0 |
| [clickbench-q34](coverage-map-plans/clickbench-q34.json) | default | D | true | AggregateExec: no pre-run bound on key bytes for URL@0 |
| [clickbench-q35](coverage-map-plans/clickbench-q35.json) | one | C | false | SortExec(TopK): retained operator class has no datasheet |
| [clickbench-q35](coverage-map-plans/clickbench-q35.json) | default | C | true | RepartitionExec: \"ClientIP\", index: 0 }], 12)","partitioning":"Hash","partitions":12,"payload":[{"nullable":false,"type":"Int32","value_byte_bound":0},{"nullable":false,"type":"Int64","value_byte_bound":0}]}: retained operator class has no datasheet |
| [clickbench-q36](coverage-map-plans/clickbench-q36.json) | one | D | false | AggregateExec: no pre-run bound on key bytes for URL@0 |
| [clickbench-q36](coverage-map-plans/clickbench-q36.json) | default | D | true | AggregateExec: no pre-run bound on key bytes for URL@0 |
| [clickbench-q37](coverage-map-plans/clickbench-q37.json) | one | D | false | AggregateExec: no pre-run bound on key bytes for Title@0 |
| [clickbench-q37](coverage-map-plans/clickbench-q37.json) | default | D | true | AggregateExec: no pre-run bound on key bytes for Title@0 |
| [clickbench-q38](coverage-map-plans/clickbench-q38.json) | one | D | false | AggregateExec: no pre-run bound on key bytes for URL@0 |
| [clickbench-q38](coverage-map-plans/clickbench-q38.json) | default | D | true | AggregateExec: no pre-run bound on key bytes for URL@0 |
| [clickbench-q39](coverage-map-plans/clickbench-q39.json) | one | D | false | AggregateExec: no pre-run bound on key bytes for CASE WHEN SearchEngineID@3 = 0 AND AdvEngineID@4 = 0 THEN Referer@1 ELSE  END; key bytes for URL@0 |
| [clickbench-q39](coverage-map-plans/clickbench-q39.json) | default | D | true | AggregateExec: no pre-run bound on key bytes for CASE WHEN hits.SearchEngineID = Int64(0) AND hits.AdvEngineID = Int64(0) THEN hits.Referer ELSE Utf8("") END@3; key bytes for URL@4 |
| [clickbench-q40](coverage-map-plans/clickbench-q40.json) | one | C | false | FilterExec: retained operator class has no datasheet |
| [clickbench-q40](coverage-map-plans/clickbench-q40.json) | default | C | true | FilterExec: retained operator class has no datasheet |
| [clickbench-q41](coverage-map-plans/clickbench-q41.json) | one | C | false | FilterExec: retained operator class has no datasheet |
| [clickbench-q41](coverage-map-plans/clickbench-q41.json) | default | C | true | FilterExec: retained operator class has no datasheet |
| [clickbench-q42](coverage-map-plans/clickbench-q42.json) | one | C | false | FilterExec: retained operator class has no datasheet |
| [clickbench-q42](coverage-map-plans/clickbench-q42.json) | default | C | true | FilterExec: retained operator class has no datasheet |
| [derived-from-tpch-q01](coverage-map-plans/derived-from-tpch-q01.json) | one | D | false | AggregateExec: no pre-run bound on key bytes for l_returnflag@5; key bytes for l_linestatus@6 |
| [derived-from-tpch-q01](coverage-map-plans/derived-from-tpch-q01.json) | default | D | true | AggregateExec: no pre-run bound on key bytes for l_returnflag@0; key bytes for l_linestatus@1 |
| [derived-from-tpch-q02](coverage-map-plans/derived-from-tpch-q02.json) | one | D | false | FilterExec: no pre-run bound on p_mfgr:Utf8 |
| [derived-from-tpch-q02](coverage-map-plans/derived-from-tpch-q02.json) | default | D | true | FilterExec: no pre-run bound on p_mfgr:Utf8 |
| [derived-from-tpch-q03](coverage-map-plans/derived-from-tpch-q03.json) | one | C | false | FilterExec: retained operator class has no datasheet |
| [derived-from-tpch-q03](coverage-map-plans/derived-from-tpch-q03.json) | default | D | true | RepartitionExec: no pre-run bound on c_mktsegment:Utf8 |
| [derived-from-tpch-q04](coverage-map-plans/derived-from-tpch-q04.json) | one | D | false | AggregateExec: no pre-run bound on key bytes for o_orderpriority@0 |
| [derived-from-tpch-q04](coverage-map-plans/derived-from-tpch-q04.json) | default | D | true | AggregateExec: no pre-run bound on key bytes for o_orderpriority@0 |
| [derived-from-tpch-q05](coverage-map-plans/derived-from-tpch-q05.json) | one | D | false | AggregateExec: no pre-run bound on key bytes for n_name@2 |
| [derived-from-tpch-q05](coverage-map-plans/derived-from-tpch-q05.json) | default | D | true | AggregateExec: no pre-run bound on key bytes for n_name@0 |
| [derived-from-tpch-q06](coverage-map-plans/derived-from-tpch-q06.json) | one | C | false | AggregateExec: retained operator class has no datasheet |
| [derived-from-tpch-q06](coverage-map-plans/derived-from-tpch-q06.json) | default | C | true | AggregateExec: retained operator class has no datasheet |
| [derived-from-tpch-q07](coverage-map-plans/derived-from-tpch-q07.json) | one | C | false | FilterExec: retained operator class has no datasheet |
| [derived-from-tpch-q07](coverage-map-plans/derived-from-tpch-q07.json) | default | D | true | RepartitionExec: no pre-run bound on n_name:Utf8 |
| [derived-from-tpch-q08](coverage-map-plans/derived-from-tpch-q08.json) | one | D | false | HashJoinExec: no pre-run bound on n_name:Utf8 |
| [derived-from-tpch-q08](coverage-map-plans/derived-from-tpch-q08.json) | default | D | true | HashJoinExec: no pre-run bound on n_name:Utf8 |
| [derived-from-tpch-q09](coverage-map-plans/derived-from-tpch-q09.json) | one | D | false | AggregateExec: no pre-run bound on key bytes for nation@0 |
| [derived-from-tpch-q09](coverage-map-plans/derived-from-tpch-q09.json) | default | D | true | AggregateExec: no pre-run bound on key bytes for nation@0 |
| [derived-from-tpch-q10](coverage-map-plans/derived-from-tpch-q10.json) | one | D | false | AggregateExec: no pre-run bound on key bytes for c_name@1; key bytes for c_phone@3; key bytes for n_name@8; key bytes for c_address@2; key bytes for c_comment@5 |
| [derived-from-tpch-q10](coverage-map-plans/derived-from-tpch-q10.json) | default | D | true | AggregateExec: no pre-run bound on key bytes for c_name@1; key bytes for c_phone@3; key bytes for n_name@4; key bytes for c_address@5; key bytes for c_comment@6 |
| [derived-from-tpch-q11](coverage-map-plans/derived-from-tpch-q11.json) | one | C | false | AggregateExec: retained operator class has no datasheet |
| [derived-from-tpch-q11](coverage-map-plans/derived-from-tpch-q11.json) | default | D | true | RepartitionExec: no pre-run bound on n_name:Utf8 |
| [derived-from-tpch-q12](coverage-map-plans/derived-from-tpch-q12.json) | one | C | false | FilterExec: retained operator class has no datasheet |
| [derived-from-tpch-q12](coverage-map-plans/derived-from-tpch-q12.json) | default | D | true | RepartitionExec: \"o_orderkey\", index: 0 }], 12)","partitioning":"Hash","partitions":12,"payload":[{"nullable":false,"type":"Int64","value_byte_bound":0},{"nullable":false,"type":"Utf8","value_byte_bound":null}]}: no pre-run bound on o_orderpriority:Utf8 |
| [derived-from-tpch-q13](coverage-map-plans/derived-from-tpch-q13.json) | one | C | false | FilterExec: retained operator class has no datasheet |
| [derived-from-tpch-q13](coverage-map-plans/derived-from-tpch-q13.json) | default | D | true | RepartitionExec: no pre-run bound on o_comment:Utf8 |
| [derived-from-tpch-q14](coverage-map-plans/derived-from-tpch-q14.json) | one | C | false | AggregateExec: retained operator class has no datasheet |
| [derived-from-tpch-q14](coverage-map-plans/derived-from-tpch-q14.json) | default | D | true | RepartitionExec: \"p_partkey\", index: 0 }], 12)","partitioning":"Hash","partitions":12,"payload":[{"nullable":false,"type":"Int64","value_byte_bound":0},{"nullable":false,"type":"Utf8","value_byte_bound":null}]}: no pre-run bound on p_type:Utf8 |
| [derived-from-tpch-q15](coverage-map-plans/derived-from-tpch-q15.json) | one | D | false | HashJoinExec: no pre-run bound on s_name:Utf8; s_address:Utf8; s_phone:Utf8 |
| [derived-from-tpch-q15](coverage-map-plans/derived-from-tpch-q15.json) | default | D | true | HashJoinExec: no pre-run bound on s_name:Utf8; s_address:Utf8; s_phone:Utf8 |
| [derived-from-tpch-q16](coverage-map-plans/derived-from-tpch-q16.json) | one | D | false | AggregateExec: no pre-run bound on key bytes for p_brand@1; key bytes for p_type@2 |
| [derived-from-tpch-q16](coverage-map-plans/derived-from-tpch-q16.json) | default | D | true | AggregateExec: no pre-run bound on key bytes for p_brand@1; key bytes for p_type@2 |
| [derived-from-tpch-q17](coverage-map-plans/derived-from-tpch-q17.json) | one | C | false | AggregateExec: retained operator class has no datasheet |
| [derived-from-tpch-q17](coverage-map-plans/derived-from-tpch-q17.json) | default | D | true | RepartitionExec: no pre-run bound on p_brand:Utf8; p_container:Utf8 |
| [derived-from-tpch-q18](coverage-map-plans/derived-from-tpch-q18.json) | one | D | false | AggregateExec: no pre-run bound on key bytes for c_name@1 |
| [derived-from-tpch-q18](coverage-map-plans/derived-from-tpch-q18.json) | default | D | true | AggregateExec: no pre-run bound on key bytes for c_name@1 |
| [derived-from-tpch-q19](coverage-map-plans/derived-from-tpch-q19.json) | one | D | false | FilterExec: no pre-run bound on p_brand:Utf8; p_container:Utf8 |
| [derived-from-tpch-q19](coverage-map-plans/derived-from-tpch-q19.json) | default | D | true | FilterExec: no pre-run bound on p_brand:Utf8; p_container:Utf8 |
| [derived-from-tpch-q20](coverage-map-plans/derived-from-tpch-q20.json) | one | D | false | HashJoinExec: no pre-run bound on s_name:Utf8; s_address:Utf8 |
| [derived-from-tpch-q20](coverage-map-plans/derived-from-tpch-q20.json) | default | D | true | HashJoinExec: no pre-run bound on s_name:Utf8; s_address:Utf8 |
| [derived-from-tpch-q21](coverage-map-plans/derived-from-tpch-q21.json) | one | D | false | AggregateExec: no pre-run bound on key bytes for s_name@0 |
| [derived-from-tpch-q21](coverage-map-plans/derived-from-tpch-q21.json) | default | D | true | AggregateExec: no pre-run bound on key bytes for s_name@0 |
| [derived-from-tpch-q22](coverage-map-plans/derived-from-tpch-q22.json) | one | D | false | FilterExec: no pre-run bound on c_phone:Utf8 |
| [derived-from-tpch-q22](coverage-map-plans/derived-from-tpch-q22.json) | default | D | true | FilterExec: no pre-run bound on c_phone:Utf8 |

## Operator occurrences

Every physical node is counted, including subqueries. Queries count each operator at most once per query/setting.

| Workload | Setting | Operator | Nodes | Queries |
|---|---|---|---:|---:|
| clickbench | default | AggregateExec | 88 | 38 |
| clickbench | default | CoalescePartitionsExec | 10 | 10 |
| clickbench | default | FilterExec | 28 | 26 |
| clickbench | default | GlobalLimitExec | 5 | 5 |
| clickbench | default | ProjectionExec | 45 | 40 |
| clickbench | default | RepartitionExec | 78 | 43 |
| clickbench | default | SchemaOnlyScan | 43 | 43 |
| clickbench | default | SortExec | 1 | 1 |
| clickbench | default | SortExec(TopK) | 31 | 31 |
| clickbench | default | SortPreservingMergeExec | 32 | 32 |
| clickbench | one | AggregateExec | 44 | 38 |
| clickbench | one | CooperativeExec | 43 | 43 |
| clickbench | one | FilterExec | 28 | 26 |
| clickbench | one | GlobalLimitExec | 6 | 6 |
| clickbench | one | ProjectionExec | 43 | 40 |
| clickbench | one | SchemaOnlyScan | 43 | 43 |
| clickbench | one | SortExec | 1 | 1 |
| clickbench | one | SortExec(TopK) | 31 | 31 |
| derived-from-tpch | default | AggregateExec | 56 | 22 |
| derived-from-tpch | default | CoalescePartitionsExec | 7 | 7 |
| derived-from-tpch | default | FilterExec | 45 | 22 |
| derived-from-tpch | default | HashJoinExec | 62 | 20 |
| derived-from-tpch | default | ProjectionExec | 31 | 21 |
| derived-from-tpch | default | RepartitionExec | 180 | 22 |
| derived-from-tpch | default | ScalarSubqueryExec | 3 | 3 |
| derived-from-tpch | default | SchemaOnlyScan | 87 | 22 |
| derived-from-tpch | default | SortExec | 13 | 13 |
| derived-from-tpch | default | SortExec(TopK) | 5 | 5 |
| derived-from-tpch | default | SortPreservingMergeExec | 18 | 18 |
| derived-from-tpch | one | AggregateExec | 30 | 22 |
| derived-from-tpch | one | CooperativeExec | 87 | 22 |
| derived-from-tpch | one | FilterExec | 45 | 22 |
| derived-from-tpch | one | HashJoinExec | 62 | 20 |
| derived-from-tpch | one | ProjectionExec | 31 | 21 |
| derived-from-tpch | one | ScalarSubqueryExec | 3 | 3 |
| derived-from-tpch | one | SchemaOnlyScan | 87 | 22 |
| derived-from-tpch | one | SortExec | 13 | 13 |
| derived-from-tpch | one | SortExec(TopK) | 5 | 5 |

## Candidate datasheets, ordered by immediate coverage gain

Each candidate is one exact typed shape, mode and partition setting. Immediate gain means the candidate alone moves the whole query to A under the frozen rules. Affected units are query/setting pairs; they are not added coverage. A width bound is an additional requirement, not supplied by inventing a datasheet. Full shapes, individual query lists and every remaining sheet/bound are in [candidate details](coverage-map-plans/candidates.md) and coverage-index.json.

| Rank | Candidate | Operator | Partitions | Immediate gain | Affected query/settings |
|---:|---|---|---:|---:|---:|
| 1 | [S553](coverage-map-plans/candidates.md#s553) | FilterExec | 1 | 1 | 14 |
| 2 | [S050](coverage-map-plans/candidates.md#s050) | AggregateExec | 1 | 1 | 3 |
| 3 | [S029](coverage-map-plans/candidates.md#s029) | AggregateExec | 1 | 1 | 1 |
| 4 | [S089](coverage-map-plans/candidates.md#s089) | AggregateExec | 1 | 1 | 1 |
| 5 | [S147](coverage-map-plans/candidates.md#s147) | AggregateExec | 1 | 1 | 1 |
| 6 | [S150](coverage-map-plans/candidates.md#s150) | AggregateExec | 1 | 1 | 1 |
| 7 | [S325](coverage-map-plans/candidates.md#s325) | FilterExec | 12 | 0 | 14 |
| 8 | [S625](coverage-map-plans/candidates.md#s625) | RepartitionExec | 12 | 0 | 10 |
| 9 | [S638](coverage-map-plans/candidates.md#s638) | RepartitionExec | 12 | 0 | 7 |
| 10 | [S081](coverage-map-plans/candidates.md#s081) | AggregateExec | 12 | 0 | 6 |
| 11 | [S082](coverage-map-plans/candidates.md#s082) | AggregateExec | 12 | 0 | 6 |
| 12 | [S083](coverage-map-plans/candidates.md#s083) | AggregateExec | 1 | 0 | 6 |
| 13 | [S329](coverage-map-plans/candidates.md#s329) | FilterExec | 12 | 0 | 6 |
| 14 | [S474](coverage-map-plans/candidates.md#s474) | SortExec(TopK) | 12 | 0 | 6 |
| 15 | [S515](coverage-map-plans/candidates.md#s515) | SortPreservingMergeExec | 1 | 0 | 6 |
| 16 | [S557](coverage-map-plans/candidates.md#s557) | FilterExec | 1 | 0 | 6 |
| 17 | [S626](coverage-map-plans/candidates.md#s626) | RepartitionExec | 12 | 0 | 6 |
| 18 | [S674](coverage-map-plans/candidates.md#s674) | SortExec(TopK) | 1 | 0 | 6 |
| 19 | [S285](coverage-map-plans/candidates.md#s285) | CoalescePartitionsExec | 1 | 0 | 5 |
| 20 | [S587](coverage-map-plans/candidates.md#s587) | RepartitionExec | 12 | 0 | 5 |
| 21 | [S306](coverage-map-plans/candidates.md#s306) | FilterExec | 12 | 0 | 4 |
| 22 | [S314](coverage-map-plans/candidates.md#s314) | FilterExec | 12 | 0 | 4 |
| 23 | [S322](coverage-map-plans/candidates.md#s322) | FilterExec | 12 | 0 | 4 |
| 24 | [S350](coverage-map-plans/candidates.md#s350) | RepartitionExec | 12 | 0 | 4 |
| 25 | [S416](coverage-map-plans/candidates.md#s416) | RepartitionExec | 12 | 0 | 4 |
| 26 | [S534](coverage-map-plans/candidates.md#s534) | FilterExec | 1 | 0 | 4 |
| 27 | [S542](coverage-map-plans/candidates.md#s542) | FilterExec | 1 | 0 | 4 |
| 28 | [S550](coverage-map-plans/candidates.md#s550) | FilterExec | 1 | 0 | 4 |
| 29 | [S627](coverage-map-plans/candidates.md#s627) | RepartitionExec | 12 | 0 | 4 |
| 30 | [S048](coverage-map-plans/candidates.md#s048) | AggregateExec | 1 | 0 | 3 |
| 31 | [S049](coverage-map-plans/candidates.md#s049) | AggregateExec | 12 | 0 | 3 |
| 32 | [S233](coverage-map-plans/candidates.md#s233) | HashJoinExec | 1 | 0 | 3 |
| 33 | [S234](coverage-map-plans/candidates.md#s234) | HashJoinExec | 12 | 0 | 3 |
| 34 | [S272](coverage-map-plans/candidates.md#s272) | HashJoinExec | 1 | 0 | 3 |
| 35 | [S274](coverage-map-plans/candidates.md#s274) | HashJoinExec | 12 | 0 | 3 |
| 36 | [S290](coverage-map-plans/candidates.md#s290) | CoalescePartitionsExec | 1 | 0 | 3 |
| 37 | [S392](coverage-map-plans/candidates.md#s392) | RepartitionExec | 12 | 0 | 3 |
| 38 | [S399](coverage-map-plans/candidates.md#s399) | RepartitionExec | 12 | 0 | 3 |
| 39 | [S424](coverage-map-plans/candidates.md#s424) | RepartitionExec | 12 | 0 | 3 |
| 40 | [S559](coverage-map-plans/candidates.md#s559) | RepartitionExec | 12 | 0 | 3 |
| 41 | [S571](coverage-map-plans/candidates.md#s571) | RepartitionExec | 12 | 0 | 3 |
| 42 | [S596](coverage-map-plans/candidates.md#s596) | RepartitionExec | 12 | 0 | 3 |
| 43 | [S605](coverage-map-plans/candidates.md#s605) | RepartitionExec | 12 | 0 | 3 |
| 44 | [S615](coverage-map-plans/candidates.md#s615) | RepartitionExec | 12 | 0 | 3 |
| 45 | [S012](coverage-map-plans/candidates.md#s012) | AggregateExec | 12 | 0 | 2 |
| 46 | [S013](coverage-map-plans/candidates.md#s013) | AggregateExec | 12 | 0 | 2 |
| 47 | [S014](coverage-map-plans/candidates.md#s014) | AggregateExec | 1 | 0 | 2 |
| 48 | [S033](coverage-map-plans/candidates.md#s033) | AggregateExec | 12 | 0 | 2 |
| 49 | [S034](coverage-map-plans/candidates.md#s034) | AggregateExec | 12 | 0 | 2 |
| 50 | [S035](coverage-map-plans/candidates.md#s035) | AggregateExec | 1 | 0 | 2 |
| 51 | [S069](coverage-map-plans/candidates.md#s069) | AggregateExec | 12 | 0 | 2 |
| 52 | [S070](coverage-map-plans/candidates.md#s070) | AggregateExec | 12 | 0 | 2 |
| 53 | [S071](coverage-map-plans/candidates.md#s071) | AggregateExec | 1 | 0 | 2 |
| 54 | [S075](coverage-map-plans/candidates.md#s075) | AggregateExec | 12 | 0 | 2 |
| 55 | [S076](coverage-map-plans/candidates.md#s076) | AggregateExec | 12 | 0 | 2 |
| 56 | [S077](coverage-map-plans/candidates.md#s077) | AggregateExec | 1 | 0 | 2 |
| 57 | [S078](coverage-map-plans/candidates.md#s078) | AggregateExec | 12 | 0 | 2 |
| 58 | [S079](coverage-map-plans/candidates.md#s079) | AggregateExec | 12 | 0 | 2 |
| 59 | [S080](coverage-map-plans/candidates.md#s080) | AggregateExec | 1 | 0 | 2 |
| 60 | [S163](coverage-map-plans/candidates.md#s163) | AggregateExec | 12 | 0 | 2 |
| 61 | [S164](coverage-map-plans/candidates.md#s164) | AggregateExec | 12 | 0 | 2 |
| 62 | [S165](coverage-map-plans/candidates.md#s165) | AggregateExec | 1 | 0 | 2 |
| 63 | [S205](coverage-map-plans/candidates.md#s205) | HashJoinExec | 1 | 0 | 2 |
| 64 | [S206](coverage-map-plans/candidates.md#s206) | HashJoinExec | 12 | 0 | 2 |
| 65 | [S267](coverage-map-plans/candidates.md#s267) | HashJoinExec | 1 | 0 | 2 |
| 66 | [S269](coverage-map-plans/candidates.md#s269) | HashJoinExec | 12 | 0 | 2 |
| 67 | [S281](coverage-map-plans/candidates.md#s281) | ScalarSubqueryExec | 1 | 0 | 2 |
| 68 | [S282](coverage-map-plans/candidates.md#s282) | ScalarSubqueryExec | 1 | 0 | 2 |
| 69 | [S283](coverage-map-plans/candidates.md#s283) | ScalarSubqueryExec | 1 | 0 | 2 |
| 70 | [S295](coverage-map-plans/candidates.md#s295) | FilterExec | 12 | 0 | 2 |
| 71 | [S321](coverage-map-plans/candidates.md#s321) | FilterExec | 12 | 0 | 2 |
| 72 | [S344](coverage-map-plans/candidates.md#s344) | RepartitionExec | 12 | 0 | 2 |
| 73 | [S351](coverage-map-plans/candidates.md#s351) | RepartitionExec | 12 | 0 | 2 |
| 74 | [S354](coverage-map-plans/candidates.md#s354) | RepartitionExec | 12 | 0 | 2 |
| 75 | [S369](coverage-map-plans/candidates.md#s369) | RepartitionExec | 12 | 0 | 2 |
| 76 | [S457](coverage-map-plans/candidates.md#s457) | SortExec(TopK) | 12 | 0 | 2 |
| 77 | [S465](coverage-map-plans/candidates.md#s465) | SortExec(TopK) | 12 | 0 | 2 |
| 78 | [S468](coverage-map-plans/candidates.md#s468) | SortExec(TopK) | 12 | 0 | 2 |
| 79 | [S486](coverage-map-plans/candidates.md#s486) | SortPreservingMergeExec | 1 | 0 | 2 |
| 80 | [S494](coverage-map-plans/candidates.md#s494) | SortPreservingMergeExec | 1 | 0 | 2 |
| 81 | [S499](coverage-map-plans/candidates.md#s499) | SortPreservingMergeExec | 1 | 0 | 2 |
| 82 | [S523](coverage-map-plans/candidates.md#s523) | FilterExec | 1 | 0 | 2 |
| 83 | [S549](coverage-map-plans/candidates.md#s549) | FilterExec | 1 | 0 | 2 |
| 84 | [S569](coverage-map-plans/candidates.md#s569) | RepartitionExec | 12 | 0 | 2 |
| 85 | [S570](coverage-map-plans/candidates.md#s570) | RepartitionExec | 12 | 0 | 2 |
| 86 | [S608](coverage-map-plans/candidates.md#s608) | RepartitionExec | 12 | 0 | 2 |
| 87 | [S623](coverage-map-plans/candidates.md#s623) | RepartitionExec | 12 | 0 | 2 |
| 88 | [S657](coverage-map-plans/candidates.md#s657) | SortExec(TopK) | 1 | 0 | 2 |
| 89 | [S665](coverage-map-plans/candidates.md#s665) | SortExec(TopK) | 1 | 0 | 2 |
| 90 | [S668](coverage-map-plans/candidates.md#s668) | SortExec(TopK) | 1 | 0 | 2 |
| 91 | [S001](coverage-map-plans/candidates.md#s001) | AggregateExec | 12 | 0 | 1 |
| 92 | [S002](coverage-map-plans/candidates.md#s002) | AggregateExec | 12 | 0 | 1 |
| 93 | [S003](coverage-map-plans/candidates.md#s003) | AggregateExec | 1 | 0 | 1 |
| 94 | [S004](coverage-map-plans/candidates.md#s004) | AggregateExec | 12 | 0 | 1 |
| 95 | [S005](coverage-map-plans/candidates.md#s005) | AggregateExec | 12 | 0 | 1 |
| 96 | [S006](coverage-map-plans/candidates.md#s006) | AggregateExec | 1 | 0 | 1 |
| 97 | [S007](coverage-map-plans/candidates.md#s007) | AggregateExec | 12 | 0 | 1 |
| 98 | [S008](coverage-map-plans/candidates.md#s008) | AggregateExec | 12 | 0 | 1 |
| 99 | [S009](coverage-map-plans/candidates.md#s009) | AggregateExec | 1 | 0 | 1 |
| 100 | [S010](coverage-map-plans/candidates.md#s010) | AggregateExec | 1 | 0 | 1 |
| 101 | [S011](coverage-map-plans/candidates.md#s011) | AggregateExec | 12 | 0 | 1 |
| 102 | [S015](coverage-map-plans/candidates.md#s015) | AggregateExec | 12 | 0 | 1 |
| 103 | [S016](coverage-map-plans/candidates.md#s016) | AggregateExec | 12 | 0 | 1 |
| 104 | [S017](coverage-map-plans/candidates.md#s017) | AggregateExec | 1 | 0 | 1 |
| 105 | [S018](coverage-map-plans/candidates.md#s018) | AggregateExec | 12 | 0 | 1 |
| 106 | [S019](coverage-map-plans/candidates.md#s019) | AggregateExec | 12 | 0 | 1 |
| 107 | [S020](coverage-map-plans/candidates.md#s020) | AggregateExec | 1 | 0 | 1 |
| 108 | [S021](coverage-map-plans/candidates.md#s021) | AggregateExec | 12 | 0 | 1 |
| 109 | [S022](coverage-map-plans/candidates.md#s022) | AggregateExec | 12 | 0 | 1 |
| 110 | [S023](coverage-map-plans/candidates.md#s023) | AggregateExec | 1 | 0 | 1 |
| 111 | [S024](coverage-map-plans/candidates.md#s024) | AggregateExec | 12 | 0 | 1 |
| 112 | [S025](coverage-map-plans/candidates.md#s025) | AggregateExec | 12 | 0 | 1 |
| 113 | [S026](coverage-map-plans/candidates.md#s026) | AggregateExec | 1 | 0 | 1 |
| 114 | [S027](coverage-map-plans/candidates.md#s027) | AggregateExec | 1 | 0 | 1 |
| 115 | [S028](coverage-map-plans/candidates.md#s028) | AggregateExec | 12 | 0 | 1 |
| 116 | [S030](coverage-map-plans/candidates.md#s030) | AggregateExec | 12 | 0 | 1 |
| 117 | [S031](coverage-map-plans/candidates.md#s031) | AggregateExec | 12 | 0 | 1 |
| 118 | [S032](coverage-map-plans/candidates.md#s032) | AggregateExec | 1 | 0 | 1 |
| 119 | [S036](coverage-map-plans/candidates.md#s036) | AggregateExec | 12 | 0 | 1 |
| 120 | [S037](coverage-map-plans/candidates.md#s037) | AggregateExec | 12 | 0 | 1 |
| 121 | [S038](coverage-map-plans/candidates.md#s038) | AggregateExec | 1 | 0 | 1 |
| 122 | [S039](coverage-map-plans/candidates.md#s039) | AggregateExec | 12 | 0 | 1 |
| 123 | [S040](coverage-map-plans/candidates.md#s040) | AggregateExec | 12 | 0 | 1 |
| 124 | [S041](coverage-map-plans/candidates.md#s041) | AggregateExec | 1 | 0 | 1 |
| 125 | [S042](coverage-map-plans/candidates.md#s042) | AggregateExec | 12 | 0 | 1 |
| 126 | [S043](coverage-map-plans/candidates.md#s043) | AggregateExec | 12 | 0 | 1 |
| 127 | [S044](coverage-map-plans/candidates.md#s044) | AggregateExec | 1 | 0 | 1 |
| 128 | [S045](coverage-map-plans/candidates.md#s045) | AggregateExec | 12 | 0 | 1 |
| 129 | [S046](coverage-map-plans/candidates.md#s046) | AggregateExec | 12 | 0 | 1 |
| 130 | [S047](coverage-map-plans/candidates.md#s047) | AggregateExec | 1 | 0 | 1 |
| 131 | [S051](coverage-map-plans/candidates.md#s051) | AggregateExec | 12 | 0 | 1 |
| 132 | [S052](coverage-map-plans/candidates.md#s052) | AggregateExec | 12 | 0 | 1 |
| 133 | [S053](coverage-map-plans/candidates.md#s053) | AggregateExec | 1 | 0 | 1 |
| 134 | [S054](coverage-map-plans/candidates.md#s054) | AggregateExec | 12 | 0 | 1 |
| 135 | [S055](coverage-map-plans/candidates.md#s055) | AggregateExec | 12 | 0 | 1 |
| 136 | [S056](coverage-map-plans/candidates.md#s056) | AggregateExec | 1 | 0 | 1 |
| 137 | [S057](coverage-map-plans/candidates.md#s057) | AggregateExec | 12 | 0 | 1 |
| 138 | [S058](coverage-map-plans/candidates.md#s058) | AggregateExec | 12 | 0 | 1 |
| 139 | [S059](coverage-map-plans/candidates.md#s059) | AggregateExec | 1 | 0 | 1 |
| 140 | [S060](coverage-map-plans/candidates.md#s060) | AggregateExec | 12 | 0 | 1 |
| 141 | [S061](coverage-map-plans/candidates.md#s061) | AggregateExec | 12 | 0 | 1 |
| 142 | [S062](coverage-map-plans/candidates.md#s062) | AggregateExec | 1 | 0 | 1 |
| 143 | [S063](coverage-map-plans/candidates.md#s063) | AggregateExec | 12 | 0 | 1 |
| 144 | [S064](coverage-map-plans/candidates.md#s064) | AggregateExec | 12 | 0 | 1 |
| 145 | [S065](coverage-map-plans/candidates.md#s065) | AggregateExec | 1 | 0 | 1 |
| 146 | [S066](coverage-map-plans/candidates.md#s066) | AggregateExec | 12 | 0 | 1 |
| 147 | [S067](coverage-map-plans/candidates.md#s067) | AggregateExec | 12 | 0 | 1 |
| 148 | [S068](coverage-map-plans/candidates.md#s068) | AggregateExec | 1 | 0 | 1 |
| 149 | [S072](coverage-map-plans/candidates.md#s072) | AggregateExec | 12 | 0 | 1 |
| 150 | [S073](coverage-map-plans/candidates.md#s073) | AggregateExec | 12 | 0 | 1 |
| 151 | [S074](coverage-map-plans/candidates.md#s074) | AggregateExec | 1 | 0 | 1 |
| 152 | [S084](coverage-map-plans/candidates.md#s084) | AggregateExec | 12 | 0 | 1 |
| 153 | [S085](coverage-map-plans/candidates.md#s085) | AggregateExec | 12 | 0 | 1 |
| 154 | [S086](coverage-map-plans/candidates.md#s086) | AggregateExec | 1 | 0 | 1 |
| 155 | [S087](coverage-map-plans/candidates.md#s087) | AggregateExec | 1 | 0 | 1 |
| 156 | [S088](coverage-map-plans/candidates.md#s088) | AggregateExec | 12 | 0 | 1 |
| 157 | [S090](coverage-map-plans/candidates.md#s090) | AggregateExec | 1 | 0 | 1 |
| 158 | [S091](coverage-map-plans/candidates.md#s091) | AggregateExec | 12 | 0 | 1 |
| 159 | [S092](coverage-map-plans/candidates.md#s092) | AggregateExec | 1 | 0 | 1 |
| 160 | [S093](coverage-map-plans/candidates.md#s093) | AggregateExec | 12 | 0 | 1 |
| 161 | [S094](coverage-map-plans/candidates.md#s094) | AggregateExec | 12 | 0 | 1 |
| 162 | [S095](coverage-map-plans/candidates.md#s095) | AggregateExec | 1 | 0 | 1 |
| 163 | [S096](coverage-map-plans/candidates.md#s096) | AggregateExec | 12 | 0 | 1 |
| 164 | [S097](coverage-map-plans/candidates.md#s097) | AggregateExec | 12 | 0 | 1 |
| 165 | [S098](coverage-map-plans/candidates.md#s098) | AggregateExec | 1 | 0 | 1 |
| 166 | [S099](coverage-map-plans/candidates.md#s099) | AggregateExec | 1 | 0 | 1 |
| 167 | [S100](coverage-map-plans/candidates.md#s100) | AggregateExec | 12 | 0 | 1 |
| 168 | [S101](coverage-map-plans/candidates.md#s101) | AggregateExec | 1 | 0 | 1 |
| 169 | [S102](coverage-map-plans/candidates.md#s102) | AggregateExec | 12 | 0 | 1 |
| 170 | [S103](coverage-map-plans/candidates.md#s103) | AggregateExec | 12 | 0 | 1 |
| 171 | [S104](coverage-map-plans/candidates.md#s104) | AggregateExec | 1 | 0 | 1 |
| 172 | [S105](coverage-map-plans/candidates.md#s105) | AggregateExec | 12 | 0 | 1 |
| 173 | [S106](coverage-map-plans/candidates.md#s106) | AggregateExec | 12 | 0 | 1 |
| 174 | [S107](coverage-map-plans/candidates.md#s107) | AggregateExec | 1 | 0 | 1 |
| 175 | [S108](coverage-map-plans/candidates.md#s108) | AggregateExec | 1 | 0 | 1 |
| 176 | [S109](coverage-map-plans/candidates.md#s109) | AggregateExec | 12 | 0 | 1 |
| 177 | [S110](coverage-map-plans/candidates.md#s110) | AggregateExec | 1 | 0 | 1 |
| 178 | [S111](coverage-map-plans/candidates.md#s111) | AggregateExec | 12 | 0 | 1 |
| 179 | [S112](coverage-map-plans/candidates.md#s112) | AggregateExec | 1 | 0 | 1 |
| 180 | [S113](coverage-map-plans/candidates.md#s113) | AggregateExec | 12 | 0 | 1 |
| 181 | [S114](coverage-map-plans/candidates.md#s114) | AggregateExec | 12 | 0 | 1 |
| 182 | [S115](coverage-map-plans/candidates.md#s115) | AggregateExec | 1 | 0 | 1 |
| 183 | [S116](coverage-map-plans/candidates.md#s116) | AggregateExec | 1 | 0 | 1 |
| 184 | [S117](coverage-map-plans/candidates.md#s117) | AggregateExec | 12 | 0 | 1 |
| 185 | [S118](coverage-map-plans/candidates.md#s118) | AggregateExec | 1 | 0 | 1 |
| 186 | [S119](coverage-map-plans/candidates.md#s119) | AggregateExec | 1 | 0 | 1 |
| 187 | [S120](coverage-map-plans/candidates.md#s120) | AggregateExec | 12 | 0 | 1 |
| 188 | [S121](coverage-map-plans/candidates.md#s121) | AggregateExec | 1 | 0 | 1 |
| 189 | [S122](coverage-map-plans/candidates.md#s122) | AggregateExec | 12 | 0 | 1 |
| 190 | [S123](coverage-map-plans/candidates.md#s123) | AggregateExec | 12 | 0 | 1 |
| 191 | [S124](coverage-map-plans/candidates.md#s124) | AggregateExec | 1 | 0 | 1 |
| 192 | [S125](coverage-map-plans/candidates.md#s125) | AggregateExec | 1 | 0 | 1 |
| 193 | [S126](coverage-map-plans/candidates.md#s126) | AggregateExec | 12 | 0 | 1 |
| 194 | [S127](coverage-map-plans/candidates.md#s127) | AggregateExec | 1 | 0 | 1 |
| 195 | [S128](coverage-map-plans/candidates.md#s128) | AggregateExec | 1 | 0 | 1 |
| 196 | [S129](coverage-map-plans/candidates.md#s129) | AggregateExec | 12 | 0 | 1 |
| 197 | [S130](coverage-map-plans/candidates.md#s130) | AggregateExec | 12 | 0 | 1 |
| 198 | [S131](coverage-map-plans/candidates.md#s131) | AggregateExec | 12 | 0 | 1 |
| 199 | [S132](coverage-map-plans/candidates.md#s132) | AggregateExec | 1 | 0 | 1 |
| 200 | [S133](coverage-map-plans/candidates.md#s133) | AggregateExec | 12 | 0 | 1 |
| 201 | [S134](coverage-map-plans/candidates.md#s134) | AggregateExec | 12 | 0 | 1 |
| 202 | [S135](coverage-map-plans/candidates.md#s135) | AggregateExec | 1 | 0 | 1 |
| 203 | [S136](coverage-map-plans/candidates.md#s136) | AggregateExec | 12 | 0 | 1 |
| 204 | [S137](coverage-map-plans/candidates.md#s137) | AggregateExec | 12 | 0 | 1 |
| 205 | [S138](coverage-map-plans/candidates.md#s138) | AggregateExec | 1 | 0 | 1 |
| 206 | [S139](coverage-map-plans/candidates.md#s139) | AggregateExec | 12 | 0 | 1 |
| 207 | [S140](coverage-map-plans/candidates.md#s140) | AggregateExec | 12 | 0 | 1 |
| 208 | [S141](coverage-map-plans/candidates.md#s141) | AggregateExec | 1 | 0 | 1 |
| 209 | [S142](coverage-map-plans/candidates.md#s142) | AggregateExec | 12 | 0 | 1 |
| 210 | [S143](coverage-map-plans/candidates.md#s143) | AggregateExec | 12 | 0 | 1 |
| 211 | [S144](coverage-map-plans/candidates.md#s144) | AggregateExec | 1 | 0 | 1 |
| 212 | [S145](coverage-map-plans/candidates.md#s145) | AggregateExec | 1 | 0 | 1 |
| 213 | [S146](coverage-map-plans/candidates.md#s146) | AggregateExec | 12 | 0 | 1 |
| 214 | [S148](coverage-map-plans/candidates.md#s148) | AggregateExec | 1 | 0 | 1 |
| 215 | [S149](coverage-map-plans/candidates.md#s149) | AggregateExec | 12 | 0 | 1 |
| 216 | [S151](coverage-map-plans/candidates.md#s151) | AggregateExec | 1 | 0 | 1 |
| 217 | [S152](coverage-map-plans/candidates.md#s152) | AggregateExec | 12 | 0 | 1 |
| 218 | [S153](coverage-map-plans/candidates.md#s153) | AggregateExec | 1 | 0 | 1 |
| 219 | [S154](coverage-map-plans/candidates.md#s154) | AggregateExec | 12 | 0 | 1 |
| 220 | [S155](coverage-map-plans/candidates.md#s155) | AggregateExec | 12 | 0 | 1 |
| 221 | [S156](coverage-map-plans/candidates.md#s156) | AggregateExec | 1 | 0 | 1 |
| 222 | [S157](coverage-map-plans/candidates.md#s157) | AggregateExec | 12 | 0 | 1 |
| 223 | [S158](coverage-map-plans/candidates.md#s158) | AggregateExec | 12 | 0 | 1 |
| 224 | [S159](coverage-map-plans/candidates.md#s159) | AggregateExec | 1 | 0 | 1 |
| 225 | [S160](coverage-map-plans/candidates.md#s160) | AggregateExec | 12 | 0 | 1 |
| 226 | [S161](coverage-map-plans/candidates.md#s161) | AggregateExec | 12 | 0 | 1 |
| 227 | [S162](coverage-map-plans/candidates.md#s162) | AggregateExec | 1 | 0 | 1 |
| 228 | [S166](coverage-map-plans/candidates.md#s166) | AggregateExec | 12 | 0 | 1 |
| 229 | [S167](coverage-map-plans/candidates.md#s167) | AggregateExec | 12 | 0 | 1 |
| 230 | [S168](coverage-map-plans/candidates.md#s168) | AggregateExec | 1 | 0 | 1 |
| 231 | [S169](coverage-map-plans/candidates.md#s169) | AggregateExec | 1 | 0 | 1 |
| 232 | [S170](coverage-map-plans/candidates.md#s170) | AggregateExec | 12 | 0 | 1 |
| 233 | [S171](coverage-map-plans/candidates.md#s171) | AggregateExec | 1 | 0 | 1 |
| 234 | [S172](coverage-map-plans/candidates.md#s172) | AggregateExec | 1 | 0 | 1 |
| 235 | [S173](coverage-map-plans/candidates.md#s173) | AggregateExec | 12 | 0 | 1 |
| 236 | [S174](coverage-map-plans/candidates.md#s174) | AggregateExec | 1 | 0 | 1 |
| 237 | [S175](coverage-map-plans/candidates.md#s175) | AggregateExec | 1 | 0 | 1 |
| 238 | [S176](coverage-map-plans/candidates.md#s176) | AggregateExec | 12 | 0 | 1 |
| 239 | [S177](coverage-map-plans/candidates.md#s177) | HashJoinExec | 1 | 0 | 1 |
| 240 | [S178](coverage-map-plans/candidates.md#s178) | HashJoinExec | 12 | 0 | 1 |
| 241 | [S179](coverage-map-plans/candidates.md#s179) | HashJoinExec | 1 | 0 | 1 |
| 242 | [S180](coverage-map-plans/candidates.md#s180) | HashJoinExec | 12 | 0 | 1 |
| 243 | [S181](coverage-map-plans/candidates.md#s181) | HashJoinExec | 1 | 0 | 1 |
| 244 | [S182](coverage-map-plans/candidates.md#s182) | HashJoinExec | 12 | 0 | 1 |
| 245 | [S183](coverage-map-plans/candidates.md#s183) | HashJoinExec | 1 | 0 | 1 |
| 246 | [S184](coverage-map-plans/candidates.md#s184) | HashJoinExec | 12 | 0 | 1 |
| 247 | [S185](coverage-map-plans/candidates.md#s185) | HashJoinExec | 1 | 0 | 1 |
| 248 | [S186](coverage-map-plans/candidates.md#s186) | HashJoinExec | 12 | 0 | 1 |
| 249 | [S187](coverage-map-plans/candidates.md#s187) | HashJoinExec | 1 | 0 | 1 |
| 250 | [S188](coverage-map-plans/candidates.md#s188) | HashJoinExec | 1 | 0 | 1 |
| 251 | [S189](coverage-map-plans/candidates.md#s189) | HashJoinExec | 12 | 0 | 1 |
| 252 | [S190](coverage-map-plans/candidates.md#s190) | HashJoinExec | 12 | 0 | 1 |
| 253 | [S191](coverage-map-plans/candidates.md#s191) | HashJoinExec | 1 | 0 | 1 |
| 254 | [S192](coverage-map-plans/candidates.md#s192) | HashJoinExec | 12 | 0 | 1 |
| 255 | [S193](coverage-map-plans/candidates.md#s193) | HashJoinExec | 1 | 0 | 1 |
| 256 | [S194](coverage-map-plans/candidates.md#s194) | HashJoinExec | 12 | 0 | 1 |
| 257 | [S195](coverage-map-plans/candidates.md#s195) | HashJoinExec | 1 | 0 | 1 |
| 258 | [S196](coverage-map-plans/candidates.md#s196) | HashJoinExec | 12 | 0 | 1 |
| 259 | [S197](coverage-map-plans/candidates.md#s197) | HashJoinExec | 1 | 0 | 1 |
| 260 | [S198](coverage-map-plans/candidates.md#s198) | HashJoinExec | 12 | 0 | 1 |
| 261 | [S199](coverage-map-plans/candidates.md#s199) | HashJoinExec | 1 | 0 | 1 |
| 262 | [S200](coverage-map-plans/candidates.md#s200) | HashJoinExec | 12 | 0 | 1 |
| 263 | [S201](coverage-map-plans/candidates.md#s201) | HashJoinExec | 1 | 0 | 1 |
| 264 | [S202](coverage-map-plans/candidates.md#s202) | HashJoinExec | 12 | 0 | 1 |
| 265 | [S203](coverage-map-plans/candidates.md#s203) | HashJoinExec | 1 | 0 | 1 |
| 266 | [S204](coverage-map-plans/candidates.md#s204) | HashJoinExec | 12 | 0 | 1 |
| 267 | [S207](coverage-map-plans/candidates.md#s207) | HashJoinExec | 1 | 0 | 1 |
| 268 | [S208](coverage-map-plans/candidates.md#s208) | HashJoinExec | 1 | 0 | 1 |
| 269 | [S209](coverage-map-plans/candidates.md#s209) | HashJoinExec | 12 | 0 | 1 |
| 270 | [S210](coverage-map-plans/candidates.md#s210) | HashJoinExec | 12 | 0 | 1 |
| 271 | [S211](coverage-map-plans/candidates.md#s211) | HashJoinExec | 1 | 0 | 1 |
| 272 | [S212](coverage-map-plans/candidates.md#s212) | HashJoinExec | 12 | 0 | 1 |
| 273 | [S213](coverage-map-plans/candidates.md#s213) | HashJoinExec | 1 | 0 | 1 |
| 274 | [S214](coverage-map-plans/candidates.md#s214) | HashJoinExec | 12 | 0 | 1 |
| 275 | [S215](coverage-map-plans/candidates.md#s215) | HashJoinExec | 1 | 0 | 1 |
| 276 | [S216](coverage-map-plans/candidates.md#s216) | HashJoinExec | 12 | 0 | 1 |
| 277 | [S217](coverage-map-plans/candidates.md#s217) | HashJoinExec | 1 | 0 | 1 |
| 278 | [S218](coverage-map-plans/candidates.md#s218) | HashJoinExec | 1 | 0 | 1 |
| 279 | [S219](coverage-map-plans/candidates.md#s219) | HashJoinExec | 12 | 0 | 1 |
| 280 | [S220](coverage-map-plans/candidates.md#s220) | HashJoinExec | 12 | 0 | 1 |
| 281 | [S221](coverage-map-plans/candidates.md#s221) | HashJoinExec | 1 | 0 | 1 |
| 282 | [S222](coverage-map-plans/candidates.md#s222) | HashJoinExec | 12 | 0 | 1 |
| 283 | [S223](coverage-map-plans/candidates.md#s223) | HashJoinExec | 1 | 0 | 1 |
| 284 | [S224](coverage-map-plans/candidates.md#s224) | HashJoinExec | 12 | 0 | 1 |
| 285 | [S225](coverage-map-plans/candidates.md#s225) | HashJoinExec | 1 | 0 | 1 |
| 286 | [S226](coverage-map-plans/candidates.md#s226) | HashJoinExec | 1 | 0 | 1 |
| 287 | [S227](coverage-map-plans/candidates.md#s227) | HashJoinExec | 12 | 0 | 1 |
| 288 | [S228](coverage-map-plans/candidates.md#s228) | HashJoinExec | 12 | 0 | 1 |
| 289 | [S229](coverage-map-plans/candidates.md#s229) | HashJoinExec | 1 | 0 | 1 |
| 290 | [S230](coverage-map-plans/candidates.md#s230) | HashJoinExec | 12 | 0 | 1 |
| 291 | [S231](coverage-map-plans/candidates.md#s231) | HashJoinExec | 1 | 0 | 1 |
| 292 | [S232](coverage-map-plans/candidates.md#s232) | HashJoinExec | 12 | 0 | 1 |
| 293 | [S235](coverage-map-plans/candidates.md#s235) | HashJoinExec | 1 | 0 | 1 |
| 294 | [S236](coverage-map-plans/candidates.md#s236) | HashJoinExec | 12 | 0 | 1 |
| 295 | [S237](coverage-map-plans/candidates.md#s237) | HashJoinExec | 1 | 0 | 1 |
| 296 | [S238](coverage-map-plans/candidates.md#s238) | HashJoinExec | 12 | 0 | 1 |
| 297 | [S239](coverage-map-plans/candidates.md#s239) | HashJoinExec | 1 | 0 | 1 |
| 298 | [S240](coverage-map-plans/candidates.md#s240) | HashJoinExec | 12 | 0 | 1 |
| 299 | [S241](coverage-map-plans/candidates.md#s241) | HashJoinExec | 1 | 0 | 1 |
| 300 | [S242](coverage-map-plans/candidates.md#s242) | HashJoinExec | 12 | 0 | 1 |
| 301 | [S243](coverage-map-plans/candidates.md#s243) | HashJoinExec | 1 | 0 | 1 |
| 302 | [S244](coverage-map-plans/candidates.md#s244) | HashJoinExec | 12 | 0 | 1 |
| 303 | [S245](coverage-map-plans/candidates.md#s245) | HashJoinExec | 1 | 0 | 1 |
| 304 | [S246](coverage-map-plans/candidates.md#s246) | HashJoinExec | 12 | 0 | 1 |
| 305 | [S247](coverage-map-plans/candidates.md#s247) | HashJoinExec | 1 | 0 | 1 |
| 306 | [S248](coverage-map-plans/candidates.md#s248) | HashJoinExec | 12 | 0 | 1 |
| 307 | [S249](coverage-map-plans/candidates.md#s249) | HashJoinExec | 1 | 0 | 1 |
| 308 | [S250](coverage-map-plans/candidates.md#s250) | HashJoinExec | 12 | 0 | 1 |
| 309 | [S251](coverage-map-plans/candidates.md#s251) | HashJoinExec | 1 | 0 | 1 |
| 310 | [S252](coverage-map-plans/candidates.md#s252) | HashJoinExec | 12 | 0 | 1 |
| 311 | [S253](coverage-map-plans/candidates.md#s253) | HashJoinExec | 1 | 0 | 1 |
| 312 | [S254](coverage-map-plans/candidates.md#s254) | HashJoinExec | 12 | 0 | 1 |
| 313 | [S255](coverage-map-plans/candidates.md#s255) | HashJoinExec | 1 | 0 | 1 |
| 314 | [S256](coverage-map-plans/candidates.md#s256) | HashJoinExec | 12 | 0 | 1 |
| 315 | [S257](coverage-map-plans/candidates.md#s257) | HashJoinExec | 1 | 0 | 1 |
| 316 | [S258](coverage-map-plans/candidates.md#s258) | HashJoinExec | 12 | 0 | 1 |
| 317 | [S259](coverage-map-plans/candidates.md#s259) | HashJoinExec | 1 | 0 | 1 |
| 318 | [S260](coverage-map-plans/candidates.md#s260) | HashJoinExec | 12 | 0 | 1 |
| 319 | [S261](coverage-map-plans/candidates.md#s261) | HashJoinExec | 1 | 0 | 1 |
| 320 | [S262](coverage-map-plans/candidates.md#s262) | HashJoinExec | 12 | 0 | 1 |
| 321 | [S263](coverage-map-plans/candidates.md#s263) | HashJoinExec | 1 | 0 | 1 |
| 322 | [S264](coverage-map-plans/candidates.md#s264) | HashJoinExec | 12 | 0 | 1 |
| 323 | [S265](coverage-map-plans/candidates.md#s265) | HashJoinExec | 1 | 0 | 1 |
| 324 | [S266](coverage-map-plans/candidates.md#s266) | HashJoinExec | 12 | 0 | 1 |
| 325 | [S268](coverage-map-plans/candidates.md#s268) | HashJoinExec | 1 | 0 | 1 |
| 326 | [S270](coverage-map-plans/candidates.md#s270) | HashJoinExec | 12 | 0 | 1 |
| 327 | [S271](coverage-map-plans/candidates.md#s271) | HashJoinExec | 1 | 0 | 1 |
| 328 | [S273](coverage-map-plans/candidates.md#s273) | HashJoinExec | 12 | 0 | 1 |
| 329 | [S275](coverage-map-plans/candidates.md#s275) | HashJoinExec | 1 | 0 | 1 |
| 330 | [S276](coverage-map-plans/candidates.md#s276) | HashJoinExec | 12 | 0 | 1 |
| 331 | [S277](coverage-map-plans/candidates.md#s277) | HashJoinExec | 1 | 0 | 1 |
| 332 | [S278](coverage-map-plans/candidates.md#s278) | HashJoinExec | 1 | 0 | 1 |
| 333 | [S279](coverage-map-plans/candidates.md#s279) | HashJoinExec | 12 | 0 | 1 |
| 334 | [S280](coverage-map-plans/candidates.md#s280) | HashJoinExec | 12 | 0 | 1 |
| 335 | [S284](coverage-map-plans/candidates.md#s284) | CoalescePartitionsExec | 1 | 0 | 1 |
| 336 | [S286](coverage-map-plans/candidates.md#s286) | CoalescePartitionsExec | 1 | 0 | 1 |
| 337 | [S287](coverage-map-plans/candidates.md#s287) | CoalescePartitionsExec | 1 | 0 | 1 |
| 338 | [S288](coverage-map-plans/candidates.md#s288) | CoalescePartitionsExec | 1 | 0 | 1 |
| 339 | [S289](coverage-map-plans/candidates.md#s289) | CoalescePartitionsExec | 1 | 0 | 1 |
| 340 | [S291](coverage-map-plans/candidates.md#s291) | CoalescePartitionsExec | 1 | 0 | 1 |
| 341 | [S292](coverage-map-plans/candidates.md#s292) | CoalescePartitionsExec | 1 | 0 | 1 |
| 342 | [S293](coverage-map-plans/candidates.md#s293) | CoalescePartitionsExec | 1 | 0 | 1 |
| 343 | [S294](coverage-map-plans/candidates.md#s294) | CoalescePartitionsExec | 1 | 0 | 1 |
| 344 | [S296](coverage-map-plans/candidates.md#s296) | FilterExec | 12 | 0 | 1 |
| 345 | [S297](coverage-map-plans/candidates.md#s297) | FilterExec | 12 | 0 | 1 |
| 346 | [S298](coverage-map-plans/candidates.md#s298) | FilterExec | 12 | 0 | 1 |
| 347 | [S299](coverage-map-plans/candidates.md#s299) | FilterExec | 12 | 0 | 1 |
| 348 | [S300](coverage-map-plans/candidates.md#s300) | FilterExec | 12 | 0 | 1 |
| 349 | [S301](coverage-map-plans/candidates.md#s301) | FilterExec | 12 | 0 | 1 |
| 350 | [S302](coverage-map-plans/candidates.md#s302) | FilterExec | 12 | 0 | 1 |
| 351 | [S303](coverage-map-plans/candidates.md#s303) | FilterExec | 12 | 0 | 1 |
| 352 | [S304](coverage-map-plans/candidates.md#s304) | FilterExec | 12 | 0 | 1 |
| 353 | [S305](coverage-map-plans/candidates.md#s305) | FilterExec | 12 | 0 | 1 |
| 354 | [S307](coverage-map-plans/candidates.md#s307) | FilterExec | 12 | 0 | 1 |
| 355 | [S308](coverage-map-plans/candidates.md#s308) | FilterExec | 12 | 0 | 1 |
| 356 | [S309](coverage-map-plans/candidates.md#s309) | FilterExec | 12 | 0 | 1 |
| 357 | [S310](coverage-map-plans/candidates.md#s310) | FilterExec | 12 | 0 | 1 |
| 358 | [S311](coverage-map-plans/candidates.md#s311) | FilterExec | 12 | 0 | 1 |
| 359 | [S312](coverage-map-plans/candidates.md#s312) | FilterExec | 12 | 0 | 1 |
| 360 | [S313](coverage-map-plans/candidates.md#s313) | FilterExec | 12 | 0 | 1 |
| 361 | [S315](coverage-map-plans/candidates.md#s315) | FilterExec | 12 | 0 | 1 |
| 362 | [S316](coverage-map-plans/candidates.md#s316) | FilterExec | 12 | 0 | 1 |
| 363 | [S317](coverage-map-plans/candidates.md#s317) | FilterExec | 12 | 0 | 1 |
| 364 | [S318](coverage-map-plans/candidates.md#s318) | FilterExec | 12 | 0 | 1 |
| 365 | [S319](coverage-map-plans/candidates.md#s319) | FilterExec | 12 | 0 | 1 |
| 366 | [S320](coverage-map-plans/candidates.md#s320) | FilterExec | 12 | 0 | 1 |
| 367 | [S323](coverage-map-plans/candidates.md#s323) | FilterExec | 12 | 0 | 1 |
| 368 | [S324](coverage-map-plans/candidates.md#s324) | FilterExec | 12 | 0 | 1 |
| 369 | [S326](coverage-map-plans/candidates.md#s326) | FilterExec | 12 | 0 | 1 |
| 370 | [S327](coverage-map-plans/candidates.md#s327) | FilterExec | 12 | 0 | 1 |
| 371 | [S328](coverage-map-plans/candidates.md#s328) | FilterExec | 12 | 0 | 1 |
| 372 | [S330](coverage-map-plans/candidates.md#s330) | FilterExec | 12 | 0 | 1 |
| 373 | [S331](coverage-map-plans/candidates.md#s331) | RepartitionExec | 12 | 0 | 1 |
| 374 | [S332](coverage-map-plans/candidates.md#s332) | RepartitionExec | 12 | 0 | 1 |
| 375 | [S333](coverage-map-plans/candidates.md#s333) | RepartitionExec | 12 | 0 | 1 |
| 376 | [S334](coverage-map-plans/candidates.md#s334) | RepartitionExec | 12 | 0 | 1 |
| 377 | [S335](coverage-map-plans/candidates.md#s335) | RepartitionExec | 12 | 0 | 1 |
| 378 | [S336](coverage-map-plans/candidates.md#s336) | RepartitionExec | 12 | 0 | 1 |
| 379 | [S337](coverage-map-plans/candidates.md#s337) | RepartitionExec | 12 | 0 | 1 |
| 380 | [S338](coverage-map-plans/candidates.md#s338) | RepartitionExec | 12 | 0 | 1 |
| 381 | [S339](coverage-map-plans/candidates.md#s339) | RepartitionExec | 12 | 0 | 1 |
| 382 | [S340](coverage-map-plans/candidates.md#s340) | RepartitionExec | 12 | 0 | 1 |
| 383 | [S341](coverage-map-plans/candidates.md#s341) | RepartitionExec | 12 | 0 | 1 |
| 384 | [S342](coverage-map-plans/candidates.md#s342) | RepartitionExec | 12 | 0 | 1 |
| 385 | [S343](coverage-map-plans/candidates.md#s343) | RepartitionExec | 12 | 0 | 1 |
| 386 | [S345](coverage-map-plans/candidates.md#s345) | RepartitionExec | 12 | 0 | 1 |
| 387 | [S346](coverage-map-plans/candidates.md#s346) | RepartitionExec | 12 | 0 | 1 |
| 388 | [S347](coverage-map-plans/candidates.md#s347) | RepartitionExec | 12 | 0 | 1 |
| 389 | [S348](coverage-map-plans/candidates.md#s348) | RepartitionExec | 12 | 0 | 1 |
| 390 | [S349](coverage-map-plans/candidates.md#s349) | RepartitionExec | 12 | 0 | 1 |
| 391 | [S352](coverage-map-plans/candidates.md#s352) | RepartitionExec | 12 | 0 | 1 |
| 392 | [S353](coverage-map-plans/candidates.md#s353) | RepartitionExec | 12 | 0 | 1 |
| 393 | [S355](coverage-map-plans/candidates.md#s355) | RepartitionExec | 12 | 0 | 1 |
| 394 | [S356](coverage-map-plans/candidates.md#s356) | RepartitionExec | 12 | 0 | 1 |
| 395 | [S357](coverage-map-plans/candidates.md#s357) | RepartitionExec | 12 | 0 | 1 |
| 396 | [S358](coverage-map-plans/candidates.md#s358) | RepartitionExec | 12 | 0 | 1 |
| 397 | [S359](coverage-map-plans/candidates.md#s359) | RepartitionExec | 12 | 0 | 1 |
| 398 | [S360](coverage-map-plans/candidates.md#s360) | RepartitionExec | 12 | 0 | 1 |
| 399 | [S361](coverage-map-plans/candidates.md#s361) | RepartitionExec | 12 | 0 | 1 |
| 400 | [S362](coverage-map-plans/candidates.md#s362) | RepartitionExec | 12 | 0 | 1 |
| 401 | [S363](coverage-map-plans/candidates.md#s363) | RepartitionExec | 12 | 0 | 1 |
| 402 | [S364](coverage-map-plans/candidates.md#s364) | RepartitionExec | 12 | 0 | 1 |
| 403 | [S365](coverage-map-plans/candidates.md#s365) | RepartitionExec | 12 | 0 | 1 |
| 404 | [S366](coverage-map-plans/candidates.md#s366) | RepartitionExec | 12 | 0 | 1 |
| 405 | [S367](coverage-map-plans/candidates.md#s367) | RepartitionExec | 12 | 0 | 1 |
| 406 | [S368](coverage-map-plans/candidates.md#s368) | RepartitionExec | 12 | 0 | 1 |
| 407 | [S370](coverage-map-plans/candidates.md#s370) | RepartitionExec | 12 | 0 | 1 |
| 408 | [S371](coverage-map-plans/candidates.md#s371) | RepartitionExec | 12 | 0 | 1 |
| 409 | [S372](coverage-map-plans/candidates.md#s372) | RepartitionExec | 12 | 0 | 1 |
| 410 | [S373](coverage-map-plans/candidates.md#s373) | RepartitionExec | 12 | 0 | 1 |
| 411 | [S374](coverage-map-plans/candidates.md#s374) | RepartitionExec | 12 | 0 | 1 |
| 412 | [S375](coverage-map-plans/candidates.md#s375) | RepartitionExec | 12 | 0 | 1 |
| 413 | [S376](coverage-map-plans/candidates.md#s376) | RepartitionExec | 12 | 0 | 1 |
| 414 | [S377](coverage-map-plans/candidates.md#s377) | RepartitionExec | 12 | 0 | 1 |
| 415 | [S378](coverage-map-plans/candidates.md#s378) | RepartitionExec | 12 | 0 | 1 |
| 416 | [S379](coverage-map-plans/candidates.md#s379) | RepartitionExec | 12 | 0 | 1 |
| 417 | [S380](coverage-map-plans/candidates.md#s380) | RepartitionExec | 12 | 0 | 1 |
| 418 | [S381](coverage-map-plans/candidates.md#s381) | RepartitionExec | 12 | 0 | 1 |
| 419 | [S382](coverage-map-plans/candidates.md#s382) | RepartitionExec | 12 | 0 | 1 |
| 420 | [S383](coverage-map-plans/candidates.md#s383) | RepartitionExec | 12 | 0 | 1 |
| 421 | [S384](coverage-map-plans/candidates.md#s384) | RepartitionExec | 12 | 0 | 1 |
| 422 | [S385](coverage-map-plans/candidates.md#s385) | RepartitionExec | 12 | 0 | 1 |
| 423 | [S386](coverage-map-plans/candidates.md#s386) | RepartitionExec | 12 | 0 | 1 |
| 424 | [S387](coverage-map-plans/candidates.md#s387) | RepartitionExec | 12 | 0 | 1 |
| 425 | [S388](coverage-map-plans/candidates.md#s388) | RepartitionExec | 12 | 0 | 1 |
| 426 | [S389](coverage-map-plans/candidates.md#s389) | RepartitionExec | 12 | 0 | 1 |
| 427 | [S390](coverage-map-plans/candidates.md#s390) | RepartitionExec | 12 | 0 | 1 |
| 428 | [S391](coverage-map-plans/candidates.md#s391) | RepartitionExec | 12 | 0 | 1 |
| 429 | [S393](coverage-map-plans/candidates.md#s393) | RepartitionExec | 12 | 0 | 1 |
| 430 | [S394](coverage-map-plans/candidates.md#s394) | RepartitionExec | 12 | 0 | 1 |
| 431 | [S395](coverage-map-plans/candidates.md#s395) | RepartitionExec | 12 | 0 | 1 |
| 432 | [S396](coverage-map-plans/candidates.md#s396) | RepartitionExec | 12 | 0 | 1 |
| 433 | [S397](coverage-map-plans/candidates.md#s397) | RepartitionExec | 12 | 0 | 1 |
| 434 | [S398](coverage-map-plans/candidates.md#s398) | RepartitionExec | 12 | 0 | 1 |
| 435 | [S400](coverage-map-plans/candidates.md#s400) | RepartitionExec | 12 | 0 | 1 |
| 436 | [S401](coverage-map-plans/candidates.md#s401) | RepartitionExec | 12 | 0 | 1 |
| 437 | [S402](coverage-map-plans/candidates.md#s402) | RepartitionExec | 12 | 0 | 1 |
| 438 | [S403](coverage-map-plans/candidates.md#s403) | RepartitionExec | 12 | 0 | 1 |
| 439 | [S404](coverage-map-plans/candidates.md#s404) | RepartitionExec | 12 | 0 | 1 |
| 440 | [S405](coverage-map-plans/candidates.md#s405) | RepartitionExec | 12 | 0 | 1 |
| 441 | [S406](coverage-map-plans/candidates.md#s406) | RepartitionExec | 12 | 0 | 1 |
| 442 | [S407](coverage-map-plans/candidates.md#s407) | RepartitionExec | 12 | 0 | 1 |
| 443 | [S408](coverage-map-plans/candidates.md#s408) | RepartitionExec | 12 | 0 | 1 |
| 444 | [S409](coverage-map-plans/candidates.md#s409) | RepartitionExec | 12 | 0 | 1 |
| 445 | [S410](coverage-map-plans/candidates.md#s410) | RepartitionExec | 12 | 0 | 1 |
| 446 | [S411](coverage-map-plans/candidates.md#s411) | RepartitionExec | 12 | 0 | 1 |
| 447 | [S412](coverage-map-plans/candidates.md#s412) | RepartitionExec | 12 | 0 | 1 |
| 448 | [S413](coverage-map-plans/candidates.md#s413) | RepartitionExec | 12 | 0 | 1 |
| 449 | [S414](coverage-map-plans/candidates.md#s414) | RepartitionExec | 12 | 0 | 1 |
| 450 | [S415](coverage-map-plans/candidates.md#s415) | RepartitionExec | 12 | 0 | 1 |
| 451 | [S417](coverage-map-plans/candidates.md#s417) | RepartitionExec | 12 | 0 | 1 |
| 452 | [S418](coverage-map-plans/candidates.md#s418) | RepartitionExec | 12 | 0 | 1 |
| 453 | [S419](coverage-map-plans/candidates.md#s419) | RepartitionExec | 12 | 0 | 1 |
| 454 | [S420](coverage-map-plans/candidates.md#s420) | RepartitionExec | 12 | 0 | 1 |
| 455 | [S421](coverage-map-plans/candidates.md#s421) | RepartitionExec | 12 | 0 | 1 |
| 456 | [S422](coverage-map-plans/candidates.md#s422) | RepartitionExec | 12 | 0 | 1 |
| 457 | [S423](coverage-map-plans/candidates.md#s423) | RepartitionExec | 12 | 0 | 1 |
| 458 | [S425](coverage-map-plans/candidates.md#s425) | RepartitionExec | 12 | 0 | 1 |
| 459 | [S426](coverage-map-plans/candidates.md#s426) | RepartitionExec | 12 | 0 | 1 |
| 460 | [S427](coverage-map-plans/candidates.md#s427) | RepartitionExec | 12 | 0 | 1 |
| 461 | [S428](coverage-map-plans/candidates.md#s428) | RepartitionExec | 12 | 0 | 1 |
| 462 | [S429](coverage-map-plans/candidates.md#s429) | RepartitionExec | 12 | 0 | 1 |
| 463 | [S430](coverage-map-plans/candidates.md#s430) | RepartitionExec | 12 | 0 | 1 |
| 464 | [S431](coverage-map-plans/candidates.md#s431) | RepartitionExec | 12 | 0 | 1 |
| 465 | [S432](coverage-map-plans/candidates.md#s432) | RepartitionExec | 12 | 0 | 1 |
| 466 | [S433](coverage-map-plans/candidates.md#s433) | RepartitionExec | 12 | 0 | 1 |
| 467 | [S434](coverage-map-plans/candidates.md#s434) | RepartitionExec | 12 | 0 | 1 |
| 468 | [S435](coverage-map-plans/candidates.md#s435) | RepartitionExec | 12 | 0 | 1 |
| 469 | [S436](coverage-map-plans/candidates.md#s436) | RepartitionExec | 12 | 0 | 1 |
| 470 | [S437](coverage-map-plans/candidates.md#s437) | RepartitionExec | 12 | 0 | 1 |
| 471 | [S438](coverage-map-plans/candidates.md#s438) | RepartitionExec | 12 | 0 | 1 |
| 472 | [S439](coverage-map-plans/candidates.md#s439) | SortExec | 12 | 0 | 1 |
| 473 | [S440](coverage-map-plans/candidates.md#s440) | SortExec | 12 | 0 | 1 |
| 474 | [S441](coverage-map-plans/candidates.md#s441) | SortExec | 12 | 0 | 1 |
| 475 | [S442](coverage-map-plans/candidates.md#s442) | SortExec | 12 | 0 | 1 |
| 476 | [S443](coverage-map-plans/candidates.md#s443) | SortExec | 12 | 0 | 1 |
| 477 | [S444](coverage-map-plans/candidates.md#s444) | SortExec | 12 | 0 | 1 |
| 478 | [S445](coverage-map-plans/candidates.md#s445) | SortExec | 12 | 0 | 1 |
| 479 | [S446](coverage-map-plans/candidates.md#s446) | SortExec | 12 | 0 | 1 |
| 480 | [S447](coverage-map-plans/candidates.md#s447) | SortExec | 12 | 0 | 1 |
| 481 | [S448](coverage-map-plans/candidates.md#s448) | SortExec | 12 | 0 | 1 |
| 482 | [S449](coverage-map-plans/candidates.md#s449) | SortExec | 12 | 0 | 1 |
| 483 | [S450](coverage-map-plans/candidates.md#s450) | SortExec | 12 | 0 | 1 |
| 484 | [S451](coverage-map-plans/candidates.md#s451) | SortExec | 12 | 0 | 1 |
| 485 | [S452](coverage-map-plans/candidates.md#s452) | SortExec | 12 | 0 | 1 |
| 486 | [S453](coverage-map-plans/candidates.md#s453) | SortExec(TopK) | 12 | 0 | 1 |
| 487 | [S454](coverage-map-plans/candidates.md#s454) | SortExec(TopK) | 12 | 0 | 1 |
| 488 | [S455](coverage-map-plans/candidates.md#s455) | SortExec(TopK) | 12 | 0 | 1 |
| 489 | [S456](coverage-map-plans/candidates.md#s456) | SortExec(TopK) | 12 | 0 | 1 |
| 490 | [S458](coverage-map-plans/candidates.md#s458) | SortExec(TopK) | 12 | 0 | 1 |
| 491 | [S459](coverage-map-plans/candidates.md#s459) | SortExec(TopK) | 12 | 0 | 1 |
| 492 | [S460](coverage-map-plans/candidates.md#s460) | SortExec(TopK) | 12 | 0 | 1 |
| 493 | [S461](coverage-map-plans/candidates.md#s461) | SortExec(TopK) | 12 | 0 | 1 |
| 494 | [S462](coverage-map-plans/candidates.md#s462) | SortExec(TopK) | 12 | 0 | 1 |
| 495 | [S463](coverage-map-plans/candidates.md#s463) | SortExec(TopK) | 12 | 0 | 1 |
| 496 | [S464](coverage-map-plans/candidates.md#s464) | SortExec(TopK) | 12 | 0 | 1 |
| 497 | [S466](coverage-map-plans/candidates.md#s466) | SortExec(TopK) | 12 | 0 | 1 |
| 498 | [S467](coverage-map-plans/candidates.md#s467) | SortExec(TopK) | 12 | 0 | 1 |
| 499 | [S469](coverage-map-plans/candidates.md#s469) | SortExec(TopK) | 12 | 0 | 1 |
| 500 | [S470](coverage-map-plans/candidates.md#s470) | SortExec(TopK) | 12 | 0 | 1 |
| 501 | [S471](coverage-map-plans/candidates.md#s471) | SortExec(TopK) | 12 | 0 | 1 |
| 502 | [S472](coverage-map-plans/candidates.md#s472) | SortExec(TopK) | 12 | 0 | 1 |
| 503 | [S473](coverage-map-plans/candidates.md#s473) | SortExec(TopK) | 12 | 0 | 1 |
| 504 | [S475](coverage-map-plans/candidates.md#s475) | SortExec(TopK) | 12 | 0 | 1 |
| 505 | [S476](coverage-map-plans/candidates.md#s476) | SortExec(TopK) | 12 | 0 | 1 |
| 506 | [S477](coverage-map-plans/candidates.md#s477) | SortExec(TopK) | 12 | 0 | 1 |
| 507 | [S478](coverage-map-plans/candidates.md#s478) | SortExec(TopK) | 12 | 0 | 1 |
| 508 | [S479](coverage-map-plans/candidates.md#s479) | SortExec(TopK) | 12 | 0 | 1 |
| 509 | [S480](coverage-map-plans/candidates.md#s480) | SortExec(TopK) | 12 | 0 | 1 |
| 510 | [S481](coverage-map-plans/candidates.md#s481) | SortPreservingMergeExec | 1 | 0 | 1 |
| 511 | [S482](coverage-map-plans/candidates.md#s482) | SortPreservingMergeExec | 1 | 0 | 1 |
| 512 | [S483](coverage-map-plans/candidates.md#s483) | SortPreservingMergeExec | 1 | 0 | 1 |
| 513 | [S484](coverage-map-plans/candidates.md#s484) | SortPreservingMergeExec | 1 | 0 | 1 |
| 514 | [S485](coverage-map-plans/candidates.md#s485) | SortPreservingMergeExec | 1 | 0 | 1 |
| 515 | [S487](coverage-map-plans/candidates.md#s487) | SortPreservingMergeExec | 1 | 0 | 1 |
| 516 | [S488](coverage-map-plans/candidates.md#s488) | SortPreservingMergeExec | 1 | 0 | 1 |
| 517 | [S489](coverage-map-plans/candidates.md#s489) | SortPreservingMergeExec | 1 | 0 | 1 |
| 518 | [S490](coverage-map-plans/candidates.md#s490) | SortPreservingMergeExec | 1 | 0 | 1 |
| 519 | [S491](coverage-map-plans/candidates.md#s491) | SortPreservingMergeExec | 1 | 0 | 1 |
| 520 | [S492](coverage-map-plans/candidates.md#s492) | SortPreservingMergeExec | 1 | 0 | 1 |
| 521 | [S493](coverage-map-plans/candidates.md#s493) | SortPreservingMergeExec | 1 | 0 | 1 |
| 522 | [S495](coverage-map-plans/candidates.md#s495) | SortPreservingMergeExec | 1 | 0 | 1 |
| 523 | [S496](coverage-map-plans/candidates.md#s496) | SortPreservingMergeExec | 1 | 0 | 1 |
| 524 | [S497](coverage-map-plans/candidates.md#s497) | SortPreservingMergeExec | 1 | 0 | 1 |
| 525 | [S498](coverage-map-plans/candidates.md#s498) | SortPreservingMergeExec | 1 | 0 | 1 |
| 526 | [S500](coverage-map-plans/candidates.md#s500) | SortPreservingMergeExec | 1 | 0 | 1 |
| 527 | [S501](coverage-map-plans/candidates.md#s501) | SortPreservingMergeExec | 1 | 0 | 1 |
| 528 | [S502](coverage-map-plans/candidates.md#s502) | SortPreservingMergeExec | 1 | 0 | 1 |
| 529 | [S503](coverage-map-plans/candidates.md#s503) | SortPreservingMergeExec | 1 | 0 | 1 |
| 530 | [S504](coverage-map-plans/candidates.md#s504) | SortPreservingMergeExec | 1 | 0 | 1 |
| 531 | [S505](coverage-map-plans/candidates.md#s505) | SortPreservingMergeExec | 1 | 0 | 1 |
| 532 | [S506](coverage-map-plans/candidates.md#s506) | SortPreservingMergeExec | 1 | 0 | 1 |
| 533 | [S507](coverage-map-plans/candidates.md#s507) | SortPreservingMergeExec | 1 | 0 | 1 |
| 534 | [S508](coverage-map-plans/candidates.md#s508) | SortPreservingMergeExec | 1 | 0 | 1 |
| 535 | [S509](coverage-map-plans/candidates.md#s509) | SortPreservingMergeExec | 1 | 0 | 1 |
| 536 | [S510](coverage-map-plans/candidates.md#s510) | SortPreservingMergeExec | 1 | 0 | 1 |
| 537 | [S511](coverage-map-plans/candidates.md#s511) | SortPreservingMergeExec | 1 | 0 | 1 |
| 538 | [S512](coverage-map-plans/candidates.md#s512) | SortPreservingMergeExec | 1 | 0 | 1 |
| 539 | [S513](coverage-map-plans/candidates.md#s513) | SortPreservingMergeExec | 1 | 0 | 1 |
| 540 | [S514](coverage-map-plans/candidates.md#s514) | SortPreservingMergeExec | 1 | 0 | 1 |
| 541 | [S516](coverage-map-plans/candidates.md#s516) | SortPreservingMergeExec | 1 | 0 | 1 |
| 542 | [S517](coverage-map-plans/candidates.md#s517) | SortPreservingMergeExec | 1 | 0 | 1 |
| 543 | [S518](coverage-map-plans/candidates.md#s518) | SortPreservingMergeExec | 1 | 0 | 1 |
| 544 | [S519](coverage-map-plans/candidates.md#s519) | SortPreservingMergeExec | 1 | 0 | 1 |
| 545 | [S520](coverage-map-plans/candidates.md#s520) | SortPreservingMergeExec | 1 | 0 | 1 |
| 546 | [S521](coverage-map-plans/candidates.md#s521) | SortPreservingMergeExec | 1 | 0 | 1 |
| 547 | [S522](coverage-map-plans/candidates.md#s522) | SortPreservingMergeExec | 1 | 0 | 1 |
| 548 | [S524](coverage-map-plans/candidates.md#s524) | FilterExec | 1 | 0 | 1 |
| 549 | [S525](coverage-map-plans/candidates.md#s525) | FilterExec | 1 | 0 | 1 |
| 550 | [S526](coverage-map-plans/candidates.md#s526) | FilterExec | 1 | 0 | 1 |
| 551 | [S527](coverage-map-plans/candidates.md#s527) | FilterExec | 1 | 0 | 1 |
| 552 | [S528](coverage-map-plans/candidates.md#s528) | FilterExec | 1 | 0 | 1 |
| 553 | [S529](coverage-map-plans/candidates.md#s529) | FilterExec | 1 | 0 | 1 |
| 554 | [S530](coverage-map-plans/candidates.md#s530) | FilterExec | 1 | 0 | 1 |
| 555 | [S531](coverage-map-plans/candidates.md#s531) | FilterExec | 1 | 0 | 1 |
| 556 | [S532](coverage-map-plans/candidates.md#s532) | FilterExec | 1 | 0 | 1 |
| 557 | [S533](coverage-map-plans/candidates.md#s533) | FilterExec | 1 | 0 | 1 |
| 558 | [S535](coverage-map-plans/candidates.md#s535) | FilterExec | 1 | 0 | 1 |
| 559 | [S536](coverage-map-plans/candidates.md#s536) | FilterExec | 1 | 0 | 1 |
| 560 | [S537](coverage-map-plans/candidates.md#s537) | FilterExec | 1 | 0 | 1 |
| 561 | [S538](coverage-map-plans/candidates.md#s538) | FilterExec | 1 | 0 | 1 |
| 562 | [S539](coverage-map-plans/candidates.md#s539) | FilterExec | 1 | 0 | 1 |
| 563 | [S540](coverage-map-plans/candidates.md#s540) | FilterExec | 1 | 0 | 1 |
| 564 | [S541](coverage-map-plans/candidates.md#s541) | FilterExec | 1 | 0 | 1 |
| 565 | [S543](coverage-map-plans/candidates.md#s543) | FilterExec | 1 | 0 | 1 |
| 566 | [S544](coverage-map-plans/candidates.md#s544) | FilterExec | 1 | 0 | 1 |
| 567 | [S545](coverage-map-plans/candidates.md#s545) | FilterExec | 1 | 0 | 1 |
| 568 | [S546](coverage-map-plans/candidates.md#s546) | FilterExec | 1 | 0 | 1 |
| 569 | [S547](coverage-map-plans/candidates.md#s547) | FilterExec | 1 | 0 | 1 |
| 570 | [S548](coverage-map-plans/candidates.md#s548) | FilterExec | 1 | 0 | 1 |
| 571 | [S551](coverage-map-plans/candidates.md#s551) | FilterExec | 1 | 0 | 1 |
| 572 | [S552](coverage-map-plans/candidates.md#s552) | FilterExec | 1 | 0 | 1 |
| 573 | [S554](coverage-map-plans/candidates.md#s554) | FilterExec | 1 | 0 | 1 |
| 574 | [S555](coverage-map-plans/candidates.md#s555) | FilterExec | 1 | 0 | 1 |
| 575 | [S556](coverage-map-plans/candidates.md#s556) | FilterExec | 1 | 0 | 1 |
| 576 | [S558](coverage-map-plans/candidates.md#s558) | FilterExec | 1 | 0 | 1 |
| 577 | [S560](coverage-map-plans/candidates.md#s560) | RepartitionExec | 12 | 0 | 1 |
| 578 | [S561](coverage-map-plans/candidates.md#s561) | RepartitionExec | 12 | 0 | 1 |
| 579 | [S562](coverage-map-plans/candidates.md#s562) | RepartitionExec | 12 | 0 | 1 |
| 580 | [S563](coverage-map-plans/candidates.md#s563) | RepartitionExec | 12 | 0 | 1 |
| 581 | [S564](coverage-map-plans/candidates.md#s564) | RepartitionExec | 12 | 0 | 1 |
| 582 | [S565](coverage-map-plans/candidates.md#s565) | RepartitionExec | 12 | 0 | 1 |
| 583 | [S566](coverage-map-plans/candidates.md#s566) | RepartitionExec | 12 | 0 | 1 |
| 584 | [S567](coverage-map-plans/candidates.md#s567) | RepartitionExec | 12 | 0 | 1 |
| 585 | [S568](coverage-map-plans/candidates.md#s568) | RepartitionExec | 12 | 0 | 1 |
| 586 | [S572](coverage-map-plans/candidates.md#s572) | RepartitionExec | 12 | 0 | 1 |
| 587 | [S573](coverage-map-plans/candidates.md#s573) | RepartitionExec | 12 | 0 | 1 |
| 588 | [S574](coverage-map-plans/candidates.md#s574) | RepartitionExec | 12 | 0 | 1 |
| 589 | [S575](coverage-map-plans/candidates.md#s575) | RepartitionExec | 12 | 0 | 1 |
| 590 | [S576](coverage-map-plans/candidates.md#s576) | RepartitionExec | 12 | 0 | 1 |
| 591 | [S577](coverage-map-plans/candidates.md#s577) | RepartitionExec | 12 | 0 | 1 |
| 592 | [S578](coverage-map-plans/candidates.md#s578) | RepartitionExec | 12 | 0 | 1 |
| 593 | [S579](coverage-map-plans/candidates.md#s579) | RepartitionExec | 12 | 0 | 1 |
| 594 | [S580](coverage-map-plans/candidates.md#s580) | RepartitionExec | 12 | 0 | 1 |
| 595 | [S581](coverage-map-plans/candidates.md#s581) | RepartitionExec | 12 | 0 | 1 |
| 596 | [S582](coverage-map-plans/candidates.md#s582) | RepartitionExec | 12 | 0 | 1 |
| 597 | [S583](coverage-map-plans/candidates.md#s583) | RepartitionExec | 12 | 0 | 1 |
| 598 | [S584](coverage-map-plans/candidates.md#s584) | RepartitionExec | 12 | 0 | 1 |
| 599 | [S585](coverage-map-plans/candidates.md#s585) | RepartitionExec | 12 | 0 | 1 |
| 600 | [S586](coverage-map-plans/candidates.md#s586) | RepartitionExec | 12 | 0 | 1 |
| 601 | [S588](coverage-map-plans/candidates.md#s588) | RepartitionExec | 12 | 0 | 1 |
| 602 | [S589](coverage-map-plans/candidates.md#s589) | RepartitionExec | 12 | 0 | 1 |
| 603 | [S590](coverage-map-plans/candidates.md#s590) | RepartitionExec | 12 | 0 | 1 |
| 604 | [S591](coverage-map-plans/candidates.md#s591) | RepartitionExec | 12 | 0 | 1 |
| 605 | [S592](coverage-map-plans/candidates.md#s592) | RepartitionExec | 12 | 0 | 1 |
| 606 | [S593](coverage-map-plans/candidates.md#s593) | RepartitionExec | 12 | 0 | 1 |
| 607 | [S594](coverage-map-plans/candidates.md#s594) | RepartitionExec | 12 | 0 | 1 |
| 608 | [S595](coverage-map-plans/candidates.md#s595) | RepartitionExec | 12 | 0 | 1 |
| 609 | [S597](coverage-map-plans/candidates.md#s597) | RepartitionExec | 12 | 0 | 1 |
| 610 | [S598](coverage-map-plans/candidates.md#s598) | RepartitionExec | 12 | 0 | 1 |
| 611 | [S599](coverage-map-plans/candidates.md#s599) | RepartitionExec | 12 | 0 | 1 |
| 612 | [S600](coverage-map-plans/candidates.md#s600) | RepartitionExec | 12 | 0 | 1 |
| 613 | [S601](coverage-map-plans/candidates.md#s601) | RepartitionExec | 12 | 0 | 1 |
| 614 | [S602](coverage-map-plans/candidates.md#s602) | RepartitionExec | 12 | 0 | 1 |
| 615 | [S603](coverage-map-plans/candidates.md#s603) | RepartitionExec | 12 | 0 | 1 |
| 616 | [S604](coverage-map-plans/candidates.md#s604) | RepartitionExec | 12 | 0 | 1 |
| 617 | [S606](coverage-map-plans/candidates.md#s606) | RepartitionExec | 12 | 0 | 1 |
| 618 | [S607](coverage-map-plans/candidates.md#s607) | RepartitionExec | 12 | 0 | 1 |
| 619 | [S609](coverage-map-plans/candidates.md#s609) | RepartitionExec | 12 | 0 | 1 |
| 620 | [S610](coverage-map-plans/candidates.md#s610) | RepartitionExec | 12 | 0 | 1 |
| 621 | [S611](coverage-map-plans/candidates.md#s611) | RepartitionExec | 12 | 0 | 1 |
| 622 | [S612](coverage-map-plans/candidates.md#s612) | RepartitionExec | 12 | 0 | 1 |
| 623 | [S613](coverage-map-plans/candidates.md#s613) | RepartitionExec | 12 | 0 | 1 |
| 624 | [S614](coverage-map-plans/candidates.md#s614) | RepartitionExec | 12 | 0 | 1 |
| 625 | [S616](coverage-map-plans/candidates.md#s616) | RepartitionExec | 12 | 0 | 1 |
| 626 | [S617](coverage-map-plans/candidates.md#s617) | RepartitionExec | 12 | 0 | 1 |
| 627 | [S618](coverage-map-plans/candidates.md#s618) | RepartitionExec | 12 | 0 | 1 |
| 628 | [S619](coverage-map-plans/candidates.md#s619) | RepartitionExec | 12 | 0 | 1 |
| 629 | [S620](coverage-map-plans/candidates.md#s620) | RepartitionExec | 12 | 0 | 1 |
| 630 | [S621](coverage-map-plans/candidates.md#s621) | RepartitionExec | 12 | 0 | 1 |
| 631 | [S622](coverage-map-plans/candidates.md#s622) | RepartitionExec | 12 | 0 | 1 |
| 632 | [S624](coverage-map-plans/candidates.md#s624) | RepartitionExec | 12 | 0 | 1 |
| 633 | [S628](coverage-map-plans/candidates.md#s628) | RepartitionExec | 12 | 0 | 1 |
| 634 | [S629](coverage-map-plans/candidates.md#s629) | RepartitionExec | 12 | 0 | 1 |
| 635 | [S630](coverage-map-plans/candidates.md#s630) | RepartitionExec | 12 | 0 | 1 |
| 636 | [S631](coverage-map-plans/candidates.md#s631) | RepartitionExec | 12 | 0 | 1 |
| 637 | [S632](coverage-map-plans/candidates.md#s632) | RepartitionExec | 12 | 0 | 1 |
| 638 | [S633](coverage-map-plans/candidates.md#s633) | RepartitionExec | 12 | 0 | 1 |
| 639 | [S634](coverage-map-plans/candidates.md#s634) | RepartitionExec | 12 | 0 | 1 |
| 640 | [S635](coverage-map-plans/candidates.md#s635) | RepartitionExec | 12 | 0 | 1 |
| 641 | [S636](coverage-map-plans/candidates.md#s636) | RepartitionExec | 12 | 0 | 1 |
| 642 | [S637](coverage-map-plans/candidates.md#s637) | RepartitionExec | 12 | 0 | 1 |
| 643 | [S639](coverage-map-plans/candidates.md#s639) | SortExec | 1 | 0 | 1 |
| 644 | [S640](coverage-map-plans/candidates.md#s640) | SortExec | 1 | 0 | 1 |
| 645 | [S641](coverage-map-plans/candidates.md#s641) | SortExec | 1 | 0 | 1 |
| 646 | [S642](coverage-map-plans/candidates.md#s642) | SortExec | 1 | 0 | 1 |
| 647 | [S643](coverage-map-plans/candidates.md#s643) | SortExec | 1 | 0 | 1 |
| 648 | [S644](coverage-map-plans/candidates.md#s644) | SortExec | 1 | 0 | 1 |
| 649 | [S645](coverage-map-plans/candidates.md#s645) | SortExec | 1 | 0 | 1 |
| 650 | [S646](coverage-map-plans/candidates.md#s646) | SortExec | 1 | 0 | 1 |
| 651 | [S647](coverage-map-plans/candidates.md#s647) | SortExec | 1 | 0 | 1 |
| 652 | [S648](coverage-map-plans/candidates.md#s648) | SortExec | 1 | 0 | 1 |
| 653 | [S649](coverage-map-plans/candidates.md#s649) | SortExec | 1 | 0 | 1 |
| 654 | [S650](coverage-map-plans/candidates.md#s650) | SortExec | 1 | 0 | 1 |
| 655 | [S651](coverage-map-plans/candidates.md#s651) | SortExec | 1 | 0 | 1 |
| 656 | [S652](coverage-map-plans/candidates.md#s652) | SortExec | 1 | 0 | 1 |
| 657 | [S653](coverage-map-plans/candidates.md#s653) | SortExec(TopK) | 1 | 0 | 1 |
| 658 | [S654](coverage-map-plans/candidates.md#s654) | SortExec(TopK) | 1 | 0 | 1 |
| 659 | [S655](coverage-map-plans/candidates.md#s655) | SortExec(TopK) | 1 | 0 | 1 |
| 660 | [S656](coverage-map-plans/candidates.md#s656) | SortExec(TopK) | 1 | 0 | 1 |
| 661 | [S658](coverage-map-plans/candidates.md#s658) | SortExec(TopK) | 1 | 0 | 1 |
| 662 | [S659](coverage-map-plans/candidates.md#s659) | SortExec(TopK) | 1 | 0 | 1 |
| 663 | [S660](coverage-map-plans/candidates.md#s660) | SortExec(TopK) | 1 | 0 | 1 |
| 664 | [S661](coverage-map-plans/candidates.md#s661) | SortExec(TopK) | 1 | 0 | 1 |
| 665 | [S662](coverage-map-plans/candidates.md#s662) | SortExec(TopK) | 1 | 0 | 1 |
| 666 | [S663](coverage-map-plans/candidates.md#s663) | SortExec(TopK) | 1 | 0 | 1 |
| 667 | [S664](coverage-map-plans/candidates.md#s664) | SortExec(TopK) | 1 | 0 | 1 |
| 668 | [S666](coverage-map-plans/candidates.md#s666) | SortExec(TopK) | 1 | 0 | 1 |
| 669 | [S667](coverage-map-plans/candidates.md#s667) | SortExec(TopK) | 1 | 0 | 1 |
| 670 | [S669](coverage-map-plans/candidates.md#s669) | SortExec(TopK) | 1 | 0 | 1 |
| 671 | [S670](coverage-map-plans/candidates.md#s670) | SortExec(TopK) | 1 | 0 | 1 |
| 672 | [S671](coverage-map-plans/candidates.md#s671) | SortExec(TopK) | 1 | 0 | 1 |
| 673 | [S672](coverage-map-plans/candidates.md#s672) | SortExec(TopK) | 1 | 0 | 1 |
| 674 | [S673](coverage-map-plans/candidates.md#s673) | SortExec(TopK) | 1 | 0 | 1 |
| 675 | [S675](coverage-map-plans/candidates.md#s675) | SortExec(TopK) | 1 | 0 | 1 |
| 676 | [S676](coverage-map-plans/candidates.md#s676) | SortExec(TopK) | 1 | 0 | 1 |
| 677 | [S677](coverage-map-plans/candidates.md#s677) | SortExec(TopK) | 1 | 0 | 1 |
| 678 | [S678](coverage-map-plans/candidates.md#s678) | SortExec(TopK) | 1 | 0 | 1 |
| 679 | [S679](coverage-map-plans/candidates.md#s679) | SortExec(TopK) | 1 | 0 | 1 |
| 680 | [S680](coverage-map-plans/candidates.md#s680) | SortExec(TopK) | 1 | 0 | 1 |

## Key-type and aggregate combinations

Counts retain physical mode. Aggregate order is canonicalized; duplicates, DISTINCT, filters, typed arguments, nullability and key-argument relationships remain distinct. Original SQL arguments are recorded separately from partial-state fields.

| Workload | Setting | Typed combination | Nodes | Queries |
|---|---|---|---:|---:|
| clickbench | default | `{"aggregates":[],"keys":[{"nullable":false,"type":"Int16"},{"nullable":false,"type":"Utf8View"},{"nullable":false,"type":"Int64"}],"mode":"FinalPartitioned"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[],"keys":[{"nullable":false,"type":"Int16"},{"nullable":false,"type":"Utf8View"},{"nullable":false,"type":"Int64"}],"mode":"Partial"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[],"keys":[{"nullable":false,"type":"Int32"},{"nullable":false,"type":"Int64"}],"mode":"FinalPartitioned"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[],"keys":[{"nullable":false,"type":"Int32"},{"nullable":false,"type":"Int64"}],"mode":"Partial"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[],"keys":[{"nullable":false,"type":"Int64"}],"mode":"FinalPartitioned"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[],"keys":[{"nullable":false,"type":"Int64"}],"mode":"Partial"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[],"keys":[{"nullable":false,"type":"Utf8View"},{"nullable":false,"type":"Int64"}],"mode":"FinalPartitioned"}` | 2 | 2 |
| clickbench | default | `{"aggregates":[],"keys":[{"nullable":false,"type":"Utf8View"},{"nullable":false,"type":"Int64"}],"mode":"Partial"}` | 2 | 2 |
| clickbench | default | `{"aggregates":[],"keys":[{"nullable":false,"type":"Utf8View"}],"mode":"FinalPartitioned"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[],"keys":[{"nullable":false,"type":"Utf8View"}],"mode":"Partial"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Float64"}],"distinct":false,"filter":null,"function":"avg"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":false,"filter":null,"function":"sum"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":true,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Int32"}],"mode":"FinalPartitioned"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Float64"}],"distinct":false,"filter":null,"function":"avg"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":false,"filter":null,"function":"sum"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":true,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Int32"}],"mode":"Partial"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Float64"}],"distinct":false,"filter":null,"function":"avg"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[],"mode":"Final"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Float64"}],"distinct":false,"filter":null,"function":"avg"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[],"mode":"Partial"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Float64"}],"distinct":false,"filter":null,"function":"avg"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Int16"},{"nullable":false,"type":"Int32"}],"mode":"FinalPartitioned"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Float64"}],"distinct":false,"filter":null,"function":"avg"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Int16"},{"nullable":false,"type":"Int32"}],"mode":"Partial"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Float64"}],"distinct":false,"filter":null,"function":"avg"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Int64"},{"nullable":false,"type":"Int32"}],"mode":"FinalPartitioned"}` | 2 | 2 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Float64"}],"distinct":false,"filter":null,"function":"avg"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Int64"},{"nullable":false,"type":"Int32"}],"mode":"Partial"}` | 2 | 2 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":true,"filter":null,"function":"count"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Utf8View"}],"distinct":false,"filter":null,"function":"min"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Utf8View"}],"distinct":false,"filter":null,"function":"min"}],"keys":[{"nullable":false,"type":"Utf8View"}],"mode":"FinalPartitioned"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":true,"filter":null,"function":"count"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Utf8View"}],"distinct":false,"filter":null,"function":"min"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Utf8View"}],"distinct":false,"filter":null,"function":"min"}],"keys":[{"nullable":false,"type":"Utf8View"}],"mode":"Partial"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Utf8View"}],"distinct":false,"filter":null,"function":"min"},{"arguments":[{"nullable":true,"role":"other input/expression","type":"Float64"}],"distinct":false,"filter":null,"function":"avg"}],"keys":[{"nullable":true,"type":"Utf8View"}],"mode":"FinalPartitioned"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Utf8View"}],"distinct":false,"filter":null,"function":"min"},{"arguments":[{"nullable":true,"role":"other input/expression","type":"Float64"}],"distinct":false,"filter":null,"function":"avg"}],"keys":[{"nullable":true,"type":"Utf8View"}],"mode":"Partial"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Utf8View"}],"distinct":false,"filter":null,"function":"min"}],"keys":[{"nullable":false,"type":"Utf8View"}],"mode":"FinalPartitioned"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Utf8View"}],"distinct":false,"filter":null,"function":"min"}],"keys":[{"nullable":false,"type":"Utf8View"}],"mode":"Partial"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"},{"arguments":[{"nullable":true,"role":"other input/expression","type":"Float64"}],"distinct":false,"filter":null,"function":"avg"}],"keys":[{"nullable":false,"type":"Int32"}],"mode":"FinalPartitioned"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"},{"arguments":[{"nullable":true,"role":"other input/expression","type":"Float64"}],"distinct":false,"filter":null,"function":"avg"}],"keys":[{"nullable":false,"type":"Int32"}],"mode":"Partial"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[],"mode":"Final"}` | 3 | 3 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[],"mode":"Partial"}` | 3 | 3 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Int16"},{"nullable":false,"type":"Int16"},{"nullable":false,"type":"Int16"},{"nullable":false,"type":"Utf8View"},{"nullable":false,"type":"Utf8View"}],"mode":"FinalPartitioned"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Int16"},{"nullable":false,"type":"Int16"},{"nullable":false,"type":"Int16"},{"nullable":false,"type":"Utf8View"},{"nullable":false,"type":"Utf8View"}],"mode":"Partial"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Int16"},{"nullable":false,"type":"Int16"}],"mode":"FinalPartitioned"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Int16"},{"nullable":false,"type":"Int16"}],"mode":"Partial"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Int16"},{"nullable":false,"type":"Utf8View"}],"mode":"FinalPartitioned"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Int16"},{"nullable":false,"type":"Utf8View"}],"mode":"Partial"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Int16"}],"mode":"FinalPartitioned"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Int16"}],"mode":"Partial"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Int32"}],"mode":"FinalPartitioned"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Int32"}],"mode":"Partial"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Int64"},{"nullable":false,"type":"Date32"}],"mode":"FinalPartitioned"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Int64"},{"nullable":false,"type":"Date32"}],"mode":"Partial"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Int64"},{"nullable":false,"type":"Utf8View"}],"mode":"FinalPartitioned"}` | 2 | 2 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Int64"},{"nullable":false,"type":"Utf8View"}],"mode":"Partial"}` | 2 | 2 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Int64"},{"nullable":true,"type":"Int32"},{"nullable":false,"type":"Utf8View"}],"mode":"FinalPartitioned"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Int64"},{"nullable":true,"type":"Int32"},{"nullable":false,"type":"Utf8View"}],"mode":"Partial"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Int64"}],"mode":"FinalPartitioned"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Int64"}],"mode":"Partial"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Utf8View"}],"mode":"FinalPartitioned"}` | 6 | 6 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Utf8View"}],"mode":"Partial"}` | 6 | 6 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":true,"type":"Timestamp(Second, None)"}],"mode":"FinalPartitioned"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":true,"type":"Timestamp(Second, None)"}],"mode":"Partial"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Date32"}],"distinct":false,"filter":null,"function":"max"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Date32"}],"distinct":false,"filter":null,"function":"min"}],"keys":[],"mode":"Final"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Date32"}],"distinct":false,"filter":null,"function":"max"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Date32"}],"distinct":false,"filter":null,"function":"min"}],"keys":[],"mode":"Partial"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Float64"}],"distinct":false,"filter":null,"function":"avg"}],"keys":[],"mode":"Final"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Float64"}],"distinct":false,"filter":null,"function":"avg"}],"keys":[],"mode":"Partial"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":false,"filter":null,"function":"count"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[],"mode":"Final"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":false,"filter":null,"function":"count"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[],"mode":"Partial"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[],"mode":"Final"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[],"mode":"Partial"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Int16"},{"nullable":false,"type":"Utf8View"}],"mode":"FinalPartitioned"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Int16"},{"nullable":false,"type":"Utf8View"}],"mode":"Partial"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Int32"}],"mode":"FinalPartitioned"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Int32"}],"mode":"Partial"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Utf8View"}],"mode":"FinalPartitioned"}` | 2 | 2 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Utf8View"}],"mode":"Partial"}` | 2 | 2 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Utf8View"}],"distinct":false,"filter":null,"function":"count"}],"keys":[],"mode":"Final"}` | 1 | 1 |
| clickbench | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Utf8View"}],"distinct":false,"filter":null,"function":"count"}],"keys":[],"mode":"Partial"}` | 1 | 1 |
| clickbench | one | `{"aggregates":[],"keys":[{"nullable":false,"type":"Int16"},{"nullable":false,"type":"Utf8View"},{"nullable":false,"type":"Int64"}],"mode":"Single"}` | 1 | 1 |
| clickbench | one | `{"aggregates":[],"keys":[{"nullable":false,"type":"Int32"},{"nullable":false,"type":"Int64"}],"mode":"Single"}` | 1 | 1 |
| clickbench | one | `{"aggregates":[],"keys":[{"nullable":false,"type":"Int64"}],"mode":"Single"}` | 1 | 1 |
| clickbench | one | `{"aggregates":[],"keys":[{"nullable":false,"type":"Utf8View"},{"nullable":false,"type":"Int64"}],"mode":"Single"}` | 2 | 2 |
| clickbench | one | `{"aggregates":[],"keys":[{"nullable":false,"type":"Utf8View"}],"mode":"Single"}` | 1 | 1 |
| clickbench | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Float64"}],"distinct":false,"filter":null,"function":"avg"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":false,"filter":null,"function":"sum"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":true,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Int32"}],"mode":"Single"}` | 1 | 1 |
| clickbench | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Float64"}],"distinct":false,"filter":null,"function":"avg"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[],"mode":"Single"}` | 1 | 1 |
| clickbench | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Float64"}],"distinct":false,"filter":null,"function":"avg"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Int16"},{"nullable":false,"type":"Int32"}],"mode":"Single"}` | 1 | 1 |
| clickbench | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Float64"}],"distinct":false,"filter":null,"function":"avg"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Int64"},{"nullable":false,"type":"Int32"}],"mode":"Single"}` | 2 | 2 |
| clickbench | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":true,"filter":null,"function":"count"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Utf8View"}],"distinct":false,"filter":null,"function":"min"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Utf8View"}],"distinct":false,"filter":null,"function":"min"}],"keys":[{"nullable":false,"type":"Utf8View"}],"mode":"Single"}` | 1 | 1 |
| clickbench | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Utf8View"}],"distinct":false,"filter":null,"function":"min"},{"arguments":[{"nullable":true,"role":"other input/expression","type":"Float64"}],"distinct":false,"filter":null,"function":"avg"}],"keys":[{"nullable":true,"type":"Utf8View"}],"mode":"Single"}` | 1 | 1 |
| clickbench | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Utf8View"}],"distinct":false,"filter":null,"function":"min"}],"keys":[{"nullable":false,"type":"Utf8View"}],"mode":"Single"}` | 1 | 1 |
| clickbench | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"},{"arguments":[{"nullable":true,"role":"other input/expression","type":"Float64"}],"distinct":false,"filter":null,"function":"avg"}],"keys":[{"nullable":false,"type":"Int32"}],"mode":"Single"}` | 1 | 1 |
| clickbench | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[],"mode":"Single"}` | 3 | 3 |
| clickbench | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Int16"},{"nullable":false,"type":"Int16"},{"nullable":false,"type":"Int16"},{"nullable":false,"type":"Utf8View"},{"nullable":false,"type":"Utf8View"}],"mode":"Single"}` | 1 | 1 |
| clickbench | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Int16"},{"nullable":false,"type":"Int16"}],"mode":"Single"}` | 1 | 1 |
| clickbench | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Int16"},{"nullable":false,"type":"Utf8View"}],"mode":"Single"}` | 1 | 1 |
| clickbench | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Int16"}],"mode":"Single"}` | 1 | 1 |
| clickbench | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Int32"}],"mode":"Single"}` | 1 | 1 |
| clickbench | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Int64"},{"nullable":false,"type":"Date32"}],"mode":"Single"}` | 1 | 1 |
| clickbench | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Int64"},{"nullable":false,"type":"Utf8View"}],"mode":"Single"}` | 2 | 2 |
| clickbench | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Int64"},{"nullable":true,"type":"Int32"},{"nullable":false,"type":"Utf8View"}],"mode":"Single"}` | 1 | 1 |
| clickbench | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Int64"}],"mode":"Single"}` | 1 | 1 |
| clickbench | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Utf8View"}],"mode":"Single"}` | 6 | 6 |
| clickbench | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":true,"type":"Timestamp(Second, None)"}],"mode":"Single"}` | 1 | 1 |
| clickbench | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Date32"}],"distinct":false,"filter":null,"function":"max"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Date32"}],"distinct":false,"filter":null,"function":"min"}],"keys":[],"mode":"Single"}` | 1 | 1 |
| clickbench | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Float64"}],"distinct":false,"filter":null,"function":"avg"}],"keys":[],"mode":"Single"}` | 1 | 1 |
| clickbench | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":false,"filter":null,"function":"count"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[],"mode":"Single"}` | 1 | 1 |
| clickbench | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[],"mode":"Single"}` | 1 | 1 |
| clickbench | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Int16"},{"nullable":false,"type":"Utf8View"}],"mode":"Single"}` | 1 | 1 |
| clickbench | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Int32"}],"mode":"Single"}` | 1 | 1 |
| clickbench | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Utf8View"}],"mode":"Single"}` | 2 | 2 |
| clickbench | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Utf8View"}],"distinct":false,"filter":null,"function":"count"}],"keys":[],"mode":"Single"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[],"keys":[{"nullable":false,"type":"Utf8"},{"nullable":false,"type":"Utf8"},{"nullable":false,"type":"Int32"},{"nullable":false,"type":"Int64"}],"mode":"SinglePartitioned"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(15, 2)"}],"distinct":false,"filter":null,"function":"avg"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(15, 2)"}],"distinct":false,"filter":null,"function":"avg"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(15, 2)"}],"distinct":false,"filter":null,"function":"avg"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(15, 2)"}],"distinct":false,"filter":null,"function":"sum"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(15, 2)"}],"distinct":false,"filter":null,"function":"sum"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(38, 4)"}],"distinct":false,"filter":null,"function":"sum"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(38, 6)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Utf8"},{"nullable":false,"type":"Utf8"}],"mode":"FinalPartitioned"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(15, 2)"}],"distinct":false,"filter":null,"function":"avg"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(15, 2)"}],"distinct":false,"filter":null,"function":"avg"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(15, 2)"}],"distinct":false,"filter":null,"function":"avg"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(15, 2)"}],"distinct":false,"filter":null,"function":"sum"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(15, 2)"}],"distinct":false,"filter":null,"function":"sum"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(38, 4)"}],"distinct":false,"filter":null,"function":"sum"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(38, 6)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Utf8"},{"nullable":false,"type":"Utf8"}],"mode":"Partial"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(15, 2)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":true,"type":"Utf8"}],"mode":"FinalPartitioned"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(15, 2)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":true,"type":"Utf8"}],"mode":"Partial"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Int64"}],"mode":"FinalPartitioned"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Int64"}],"mode":"Partial"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Utf8"}],"mode":"FinalPartitioned"}` | 2 | 2 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Utf8"}],"mode":"Partial"}` | 2 | 2 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(15, 2)"}],"distinct":false,"filter":null,"function":"avg"}],"keys":[],"mode":"Final"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(15, 2)"}],"distinct":false,"filter":null,"function":"avg"}],"keys":[],"mode":"Partial"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(15, 2)"}],"distinct":false,"filter":null,"function":"avg"}],"keys":[{"nullable":false,"type":"Int64"}],"mode":"FinalPartitioned"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(15, 2)"}],"distinct":false,"filter":null,"function":"avg"}],"keys":[{"nullable":false,"type":"Int64"}],"mode":"Partial"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(15, 2)"}],"distinct":false,"filter":null,"function":"min"}],"keys":[{"nullable":false,"type":"Int64"}],"mode":"FinalPartitioned"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(15, 2)"}],"distinct":false,"filter":null,"function":"min"}],"keys":[{"nullable":false,"type":"Int64"}],"mode":"Partial"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(15, 2)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[],"mode":"Final"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(15, 2)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[],"mode":"Partial"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(15, 2)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Int64"},{"nullable":false,"type":"Int64"}],"mode":"FinalPartitioned"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(15, 2)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Int64"},{"nullable":false,"type":"Int64"}],"mode":"Partial"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(15, 2)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Int64"}],"mode":"FinalPartitioned"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(15, 2)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Int64"}],"mode":"Partial"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(15, 2)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Utf8"},{"nullable":false,"type":"Int64"},{"nullable":false,"type":"Int64"},{"nullable":false,"type":"Date32"},{"nullable":false,"type":"Decimal128(15, 2)"}],"mode":"SinglePartitioned"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(26, 2)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[],"mode":"Final"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(26, 2)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[],"mode":"Partial"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(26, 2)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Int64"}],"mode":"FinalPartitioned"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(26, 2)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Int64"}],"mode":"Partial"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(31, 4)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[],"mode":"Final"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(31, 4)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[],"mode":"Partial"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(38, 4)"}],"distinct":false,"filter":null,"function":"sum"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(38, 4)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[],"mode":"Final"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(38, 4)"}],"distinct":false,"filter":null,"function":"sum"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(38, 4)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[],"mode":"Partial"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(38, 4)"}],"distinct":false,"filter":null,"function":"sum"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(38, 4)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Int32"}],"mode":"FinalPartitioned"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(38, 4)"}],"distinct":false,"filter":null,"function":"sum"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(38, 4)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Int32"}],"mode":"Partial"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(38, 4)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[],"mode":"Final"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(38, 4)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[],"mode":"Partial"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(38, 4)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Int64"},{"nullable":false,"type":"Date32"},{"nullable":false,"type":"Int32"}],"mode":"SinglePartitioned"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(38, 4)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Int64"},{"nullable":false,"type":"Utf8"},{"nullable":false,"type":"Decimal128(15, 2)"},{"nullable":false,"type":"Utf8"},{"nullable":false,"type":"Utf8"},{"nullable":false,"type":"Utf8"},{"nullable":false,"type":"Utf8"}],"mode":"FinalPartitioned"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(38, 4)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Int64"},{"nullable":false,"type":"Utf8"},{"nullable":false,"type":"Decimal128(15, 2)"},{"nullable":false,"type":"Utf8"},{"nullable":false,"type":"Utf8"},{"nullable":false,"type":"Utf8"},{"nullable":false,"type":"Utf8"}],"mode":"Partial"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(38, 4)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Int64"}],"mode":"FinalPartitioned"}` | 2 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(38, 4)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Int64"}],"mode":"Partial"}` | 2 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(38, 4)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Utf8"},{"nullable":false,"type":"Int32"}],"mode":"FinalPartitioned"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(38, 4)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Utf8"},{"nullable":false,"type":"Int32"}],"mode":"Partial"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(38, 4)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Utf8"},{"nullable":false,"type":"Utf8"},{"nullable":false,"type":"Int32"}],"mode":"FinalPartitioned"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(38, 4)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Utf8"},{"nullable":false,"type":"Utf8"},{"nullable":false,"type":"Int32"}],"mode":"Partial"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(38, 4)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Utf8"}],"mode":"FinalPartitioned"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(38, 4)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Utf8"}],"mode":"Partial"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Utf8"},{"nullable":false,"type":"Utf8"},{"nullable":false,"type":"Int32"}],"mode":"FinalPartitioned"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Utf8"},{"nullable":false,"type":"Utf8"},{"nullable":false,"type":"Int32"}],"mode":"Partial"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":false,"filter":null,"function":"sum"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Utf8"}],"mode":"FinalPartitioned"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":false,"filter":null,"function":"sum"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Utf8"}],"mode":"Partial"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":true,"role":"other input/expression","type":"Decimal128(38, 4)"}],"distinct":false,"filter":null,"function":"max"}],"keys":[],"mode":"Final"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":true,"role":"other input/expression","type":"Decimal128(38, 4)"}],"distinct":false,"filter":null,"function":"max"}],"keys":[],"mode":"Partial"}` | 1 | 1 |
| derived-from-tpch | default | `{"aggregates":[{"arguments":[{"nullable":true,"role":"other input/expression","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Int64"}],"mode":"SinglePartitioned"}` | 1 | 1 |
| derived-from-tpch | one | `{"aggregates":[],"keys":[{"nullable":false,"type":"Utf8"},{"nullable":false,"type":"Utf8"},{"nullable":false,"type":"Int32"},{"nullable":false,"type":"Int64"}],"mode":"Single"}` | 1 | 1 |
| derived-from-tpch | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(15, 2)"}],"distinct":false,"filter":null,"function":"avg"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(15, 2)"}],"distinct":false,"filter":null,"function":"avg"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(15, 2)"}],"distinct":false,"filter":null,"function":"avg"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(15, 2)"}],"distinct":false,"filter":null,"function":"sum"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(15, 2)"}],"distinct":false,"filter":null,"function":"sum"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(38, 4)"}],"distinct":false,"filter":null,"function":"sum"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(38, 6)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Utf8"},{"nullable":false,"type":"Utf8"}],"mode":"Single"}` | 1 | 1 |
| derived-from-tpch | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(15, 2)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":true,"type":"Utf8"}],"mode":"Single"}` | 1 | 1 |
| derived-from-tpch | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Int64"}],"mode":"Single"}` | 1 | 1 |
| derived-from-tpch | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"literal 1","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Utf8"}],"mode":"Single"}` | 2 | 2 |
| derived-from-tpch | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(15, 2)"}],"distinct":false,"filter":null,"function":"avg"}],"keys":[],"mode":"Single"}` | 1 | 1 |
| derived-from-tpch | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(15, 2)"}],"distinct":false,"filter":null,"function":"avg"}],"keys":[{"nullable":false,"type":"Int64"}],"mode":"Single"}` | 1 | 1 |
| derived-from-tpch | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(15, 2)"}],"distinct":false,"filter":null,"function":"min"}],"keys":[{"nullable":false,"type":"Int64"}],"mode":"Single"}` | 1 | 1 |
| derived-from-tpch | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(15, 2)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[],"mode":"Single"}` | 1 | 1 |
| derived-from-tpch | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(15, 2)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Int64"},{"nullable":false,"type":"Int64"}],"mode":"Single"}` | 1 | 1 |
| derived-from-tpch | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(15, 2)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Int64"}],"mode":"Single"}` | 1 | 1 |
| derived-from-tpch | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(15, 2)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Utf8"},{"nullable":false,"type":"Int64"},{"nullable":false,"type":"Int64"},{"nullable":false,"type":"Date32"},{"nullable":false,"type":"Decimal128(15, 2)"}],"mode":"Single"}` | 1 | 1 |
| derived-from-tpch | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(26, 2)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[],"mode":"Single"}` | 1 | 1 |
| derived-from-tpch | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(26, 2)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Int64"}],"mode":"Single"}` | 1 | 1 |
| derived-from-tpch | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(31, 4)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[],"mode":"Single"}` | 1 | 1 |
| derived-from-tpch | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(38, 4)"}],"distinct":false,"filter":null,"function":"sum"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(38, 4)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[],"mode":"Single"}` | 1 | 1 |
| derived-from-tpch | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(38, 4)"}],"distinct":false,"filter":null,"function":"sum"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(38, 4)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Int32"}],"mode":"Single"}` | 1 | 1 |
| derived-from-tpch | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(38, 4)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[],"mode":"Single"}` | 1 | 1 |
| derived-from-tpch | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(38, 4)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Int64"},{"nullable":false,"type":"Date32"},{"nullable":false,"type":"Int32"}],"mode":"Single"}` | 1 | 1 |
| derived-from-tpch | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(38, 4)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Int64"},{"nullable":false,"type":"Utf8"},{"nullable":false,"type":"Decimal128(15, 2)"},{"nullable":false,"type":"Utf8"},{"nullable":false,"type":"Utf8"},{"nullable":false,"type":"Utf8"},{"nullable":false,"type":"Utf8"}],"mode":"Single"}` | 1 | 1 |
| derived-from-tpch | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(38, 4)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Int64"}],"mode":"Single"}` | 2 | 1 |
| derived-from-tpch | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(38, 4)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Utf8"},{"nullable":false,"type":"Int32"}],"mode":"Single"}` | 1 | 1 |
| derived-from-tpch | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(38, 4)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Utf8"},{"nullable":false,"type":"Utf8"},{"nullable":false,"type":"Int32"}],"mode":"Single"}` | 1 | 1 |
| derived-from-tpch | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Decimal128(38, 4)"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Utf8"}],"mode":"Single"}` | 1 | 1 |
| derived-from-tpch | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Utf8"},{"nullable":false,"type":"Utf8"},{"nullable":false,"type":"Int32"}],"mode":"Single"}` | 1 | 1 |
| derived-from-tpch | one | `{"aggregates":[{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":false,"filter":null,"function":"sum"},{"arguments":[{"nullable":false,"role":"other input/expression","type":"Int64"}],"distinct":false,"filter":null,"function":"sum"}],"keys":[{"nullable":false,"type":"Utf8"}],"mode":"Single"}` | 1 | 1 |
| derived-from-tpch | one | `{"aggregates":[{"arguments":[{"nullable":true,"role":"other input/expression","type":"Decimal128(38, 4)"}],"distinct":false,"filter":null,"function":"max"}],"keys":[],"mode":"Single"}` | 1 | 1 |
| derived-from-tpch | one | `{"aggregates":[{"arguments":[{"nullable":true,"role":"other input/expression","type":"Int64"}],"distinct":false,"filter":null,"function":"count"}],"keys":[{"nullable":false,"type":"Int64"}],"mode":"Single"}` | 1 | 1 |
