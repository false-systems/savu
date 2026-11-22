# Public workload coverage map: classification pending

Status: **blocked at repository validation**. The plan corpus is complete.
Retention/spill auditing, classifications, counts and candidate-datasheet
ranking are unfinished. Missing counts are unknown, not zero.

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
No query or spill path was executed. No allocator or cgroup was sampled.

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
Spill capabilities and retained-state classifications are not yet annotated.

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

## Block and resume point

`sykli plan sykli.json --explain --json` was run without executing tasks.
The `retained-query` gate task reports `entry_missing`, not a cached pass.
It runs `all_four_tiny_results_and_clone_retirement` in
`experiments/retained-query/src/lib.rs:687–719`, which executes four tiny queries.
This conflicts with the current instruction not to execute any query.
The full gate was not run. No check was removed or weakened.

The new helper's pure gate task and inputs are declared in `sykli.json` and
re-locked. The stage stops here, pending permission for the existing gate's
query tests. Permission would not authorize public-workload execution or
memory experiments. Next: finish the source-backed retention/spill inventory,
classify all 130 units under the frozen rules, count and rank candidates, then
complete validation. Do not regenerate or replace the existing plan files.

## What is still unknown

- A/B/C/D classifications and counts; no zero-coverage claim is made yet.
- The complete per-node spill-capability audit and candidate-datasheet ranking.
- Plans with actual data statistics, file layout and ordering.
- Runtime key-width bounds, ownership, memory consumption and physical safety.
- A final repository gate result for this work.
