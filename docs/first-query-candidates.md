# First whole-query candidates — no selection

## B. ClickBench q0, from the saved plan and index

Records: PR #12 at `6367810b98b9ad1a0ecfaeb49bf06de02e934493`,
[q0 plan](coverage-map-plans/clickbench-q00.json) and
[coverage index](coverage-map-plans/coverage-index.json). The two records
are unchanged on this branch. q0 is `SELECT COUNT(*) FROM hits`. Its
source is a schema-only scan for `hits_raw`, one scan partition, unknown
statistics, execution disabled. The recorded batch target is 8,192 in
both settings; that does not certify executable scan output bounds.
No other saved query plan is needed for this comparison.

### B1. Every node, root to leaf

| Saved setting | Path and recorded node | Held state / scope |
|---|---|---|
| One (`target_partitions=1`) | `0 ProjectionExec: count(Int64(1))@0 as count(*)` | Current one-column aggregate batch and projected batch/column references during aliasing, plus projection metadata. No retained-state sheet; index excludes its current batch and temporaries. |
| One | `0.0 AggregateExec: mode=Single, gby=[], aggr=[count(Int64(1))]` | One scalar count and one current batch; literal expansion, then one-row result. Named terms in [A2](operator-audit-round-2.md#a2-non-grouped-aggregatestream). S050. |
| One | `0.0.0 CooperativeExec` | Child stream and cooperative scheduling state, forwarding the current batch; no retained batch collection in this wrapper. Index excludes it. “Cooperative” in the node name is about scheduling, not a memory contract. |
| One | `0.0.0.0 SchemaOnlyScan: table=hits_raw, statistics=unknown, execution=disabled` | Recorded leaf describes schema/scan shape, not executable scan or decode memory. Index lists empty output payload; no retained sheet. |
| Default (`target_partitions=12`) | `0 ProjectionExec: count(Int64(1))@0 as count(*)` | Same current batch/alias and metadata as above. |
| Default | `0.0 AggregateExec: mode=Final, gby=[], aggr=[count(Int64(1))]` | Merges one current partial-state batch into scalar count, then emits one final row. A2 explains this code path; no composition bound. S048. |
| Default | `0.0.0 CoalescePartitionsExec` | Multiple partial streams and a batch handoff into one stream; S285 retained boundary. Fan-in storage not audited. |
| Default | `0.0.0.0 AggregateExec: mode=Partial, gby=[], aggr=[count(Int64(1))]` | Scalar count plus raw current batch and emitted state per instance; the index records 12 output partitions. A2 accounts for one accumulator, not for concurrent copies. S049. |
| Default | `0.0.0.0.0 RepartitionExec: partitioning=RoundRobinBatch(12), input_partitions=1` | Batch redistribution boundary with one input and 12 outputs; S591 retained. Queue capacity, sharing and lifetime not audited. |
| Default | `0.0.0.0.0.0 SchemaOnlyScan: table=hits_raw, statistics=unknown, execution=disabled` | Same non-executable leaf, no scan-byte evidence. |

The plan record's `plans[].statements[0].physical_plan` establishes the
node names/order and `operators[].partitions` the instance counts. The
index's `units[].operators` establishes retained vs excluded, group
and sheet. Storage summaries are source interpretations, not machine
readings: projection polls then projects a current batch
(physical-plan `projection.rs::ProjectionStream::{batch_project,poll_next}`
679–681, 687–706; physical-expr `expressions/column.rs::evaluate` 121–125);
the scheduler wrapper holds the child and optional budget (physical-plan
`coop.rs::CooperativeStream` 109–116, `poll_next` 144–162,
`CooperativeExec::execute` 316–323). For the default-only fan-in and
repartition nodes the table names the retained boundary, not its internals.

### B2. What the index actually requires

The one-partition entries are quoted below, projected onto `id` and
`blockers`:

```json
{"id":"clickbench-q00/one","blockers":["S050"]}
{"id":"clickbench-q01/one","blockers":["S050","S523"]}
{"id":"clickbench-q20/one","blockers":["S050","S523"]}
```

The S050 candidate's `gained_queries` is `["clickbench-q00/one"]`;
its `other_requirements` entries are:

```json
{"other_sheets":[],"query":"clickbench-q00/one","remaining_bounds":[]}
{"other_sheets":["S523"],"query":"clickbench-q01/one","remaining_bounds":[]}
{"other_sheets":["S523"],"query":"clickbench-q20/one","remaining_bounds":[]}
```

S523 has `gained_queries: []` and lists `other_sheets: ["S050"]` for
q1 and q20. Its `shape.payload: []` means **no output columns**. It does
not mean no surviving rows, no input columns or no predicate allocations.
The report's one-partition statement is confirmed. The default entries
are different:

```json
{"id":"clickbench-q00/default","blockers":["S048","S049","S285","S591"]}
{"id":"clickbench-q01/default","blockers":["S048","S049","S285","S295","S596"]}
{"id":"clickbench-q20/default","blockers":["S048","S049","S285","S295","S638"]}
```

q0/one and its default are group C in the frozen map. q20/default is D
and its repartition entry also lists `unknown: ["URL:Utf8View"]`. An
empty index `remaining_bounds` list concerns the retained-operator
subset only. The original index and all sheets remain unchanged; the
public workload still has zero covered queries under the published map.

### B3. What a whole q0 query must account for

| Live component left outside the retained map | Status after this audit |
|---|---|
| Executable scan, file/footer/page metadata, I/O and read-ahead, compressed and decoded buffers, dictionary/decompression scratch, queued/current batches | **Missing for q0.** The saved leaf has no executable provider. Zero projected columns does not prove that no pages, metadata or I/O buffers will be read or retained. File format, provider, projection strategy, selected partitions/files, maximum page/row-group sizes and concurrency/readahead would be inputs to a source bound. Metadata-only COUNT would be a different execution path. |
| Input ownership: table/scan, a producer's in-flight batch, and any retained backing or original/copy overlap | **Missing for q0.** A bounded producer with explicit max live batches/backing and last owner could furnish a separate input bound; a preloaded table instead owns the full materialization. Neither follows from the saved schema. |
| Expression and alias temporaries, aggregate argument/return metadata, scheduling/runtime objects | **Partial derived bound:** the one-partition plan broadcasts the non-null literal `1`, at most `8N` logical value bytes and a single argument array ref for a batch with guaranteed size `N`; the alias refers to the aggregate column. **Missing** for overall metadata, capacities not fixed by the plan, scheduling and execution setup (A2.2, A2.5; B1). No new measurements. |
| Held COUNT result, projection and any collector/sink | **Derived payload:** one non-null Int64 value, 8 logical bytes in the saved Single/Final shape (A2.1, A2.5). The projected batch can share that data; allocation headers, collection/sink copies and release timing depend on the host. Full handoff and consumer charge **missing**; do not retire charge just because the aggregate is done. |
| Background: process/runtime/allocator metadata, retained pages, file cache and other cgroup holders | **No q0 bound.** Historical residual/margin observations are measured only in other fixtures and are not attributed here. The round-1 anchor residual moved; this audit does not transfer it to background or use it as a constant. |
| Default-only queue overlap and concurrent Partial states | Names only in B1. **Missing** end-to-end bound including simultaneous repartition, fan-in and result ownership; no extrapolation from Single. |

### B4. What data would be needed

**Derived requirements, not a run plan.** An executable q0 requires the
SQL, table binding, an actual provider, a known row-count oracle, schema,
batch/backing and ownership rules, the intended settings and partition
counts. For a real file-backed query, it also requires the dataset/version
or an explicitly characterized substitute, storage layout and read/decode
bounds. The saved plan records one input partition, no statistics, a
non-executable scan and literal COUNT; it has no evidence about any of
those runtime storage terms.

A schema-faithful synthetic table can supply a controlled **operator**
stand-in if it preserves one-partition Single COUNT and the intended
input-batch envelope. q0's result depends on row count, not values,
because the recorded argument is non-null `Int64(1)` (q0 plan and
A2.1). Matching schema alone is not proof of matching the *plan*:
a new provider changes the leaf, known statistics can change the
aggregate strategy, and an in-memory provider omits Parquet decode.
Preserving comparable operator nodes is a later plan-equivalence
condition, not established by this audit. An in-memory stand-in cannot
stand for the full file-backed execution or its background.

## C. Candidates, not a choice

Only the named PR #12 index entries inform q1 and q20. Node lists below
are the index's operator lists, not new plans or claims about their
SQL predicate implementations.

| Candidate | Saved one-partition operators, root to leaf | Derived now | Still missing |
|---|---|---|---|
| ClickBench q0 | Projection → Single COUNT → Cooperative → SchemaOnlyScan | S050's fixed accumulator, literal and one-row result payload (conditional on input batch cap). | Executable provider, input/decode and backing, metadata, background and result ownership. An operator-only synthetic stand-in would not test scan composition. |
| ClickBench q1 | Projection → Single COUNT → Filter → Cooperative → SchemaOnlyScan | S050 plus S523's zero column payload and conditional coalescer row/queue bound. | q0 gaps plus the predicate implementation, its input columns/backing, mask and temporary allocation envelope, and overlap of filter and COUNT. The index does not bound those. |
| ClickBench q20 | Projection → Single COUNT → Filter → Cooperative → SchemaOnlyScan | Same S050/S523 retained terms. | q0 gaps plus its own predicate/input work, which cannot be inferred from the filter's empty output schema. The default setting adds the out-of-scope redistribution/fan-in blockers above. |

No TopK whole-query candidate is established by these records. A later
candidate would require a saved matching plan and a bound for the child
backing as well as every other retained node. No query or synthetic data
is selected, prepared, planned or executed in this round.
