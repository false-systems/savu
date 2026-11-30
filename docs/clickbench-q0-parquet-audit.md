# ClickBench q0: the real footer removes the scan

**Plan verdict:** DataFusion 55.2.0 replaces `SELECT COUNT(*) FROM hits`
with the literal **99,997,497** over `PlaceholderRowExec`. This held at
one target partition and at the host default of 12. Turning off statistics
collection restored a scalar aggregate and a `DataSourceExec` using Parquet.
These are [physical plans](clickbench-q0-plan.json), not query results.

**Admission verdict:** no whole-life byte bound. The selected execution plan
has no row-page reads or decode path, but the cold planning path must read
and decode metadata before it knows it can eliminate the scan. The previous
[schema-only plan](first-query-candidates.md#b-clickbench-q0-from-the-saved-plan-and-index)
had unknown row count and could not establish this distinction. The frozen
coverage map is unchanged; q0 is not admitted with a memory promise.

## Subject and plan check

- Source: DataFusion 55.2.0 ([upstream commit `500744d5`](https://github.com/apache/datafusion/tree/500744d5c25499055e3b2ca46b022bc425989203)),
  Parquet 59.3.2 and `object_store` 0.13.2, resolved by the coverage tool lock.
- Object: `https://datasets.clickhouse.com/hits_compatible/hits.parquet`,
  14,779,976,446 bytes, ETag `"6b028bb94eecf0ff4e6cde62a0f8fa48-829"`.
  Separate byte-capped requests returned HTTP 206 for 14,777,537,122–14,779,976,437
  and 14,779,976,438–14,779,976,445, respectively. The 2,439,316-byte footer
  matched the earlier study's SHA-256
  `d09066b254b8314eff29929fc373416e62992f11bcfd2f1ee6763bf43d0e23b5`.
  The trailer was `94 38 25 00 50 41 52 31`. No row pages were downloaded.
- Footer: 226 row groups, 105 leaf columns, no column or offset indexes. Row
  group row counts sum to the file count; individual groups have 151,669 to
  819,200 rows. This verifies metadata consistency, not the count against rows.
- The [recorder](../tools/coverage-map/q0-parquet.rs) gives the normal
  `register_parquet` provider a sparse local mirror with the original file
  length and offsets, but only the exact footer and trailer populated. Each
  plan uses a fresh session, default 8,192 batch rows and 512 KiB metadata hint,
  the benchmark's `binary_as_string` and `EventDate` view, and the same SQL.
  The recorder never executes q0 or the statistics-off scan. This checks the
  local-file planning path for this single object, not the partitioned corpus,
  an HTTP object-store implementation, or I/O timing on a production host.

## What the pinned source accounts for

| Stage | Ownership and known quantity | What still prevents a bound |
|---|---|---|
| Cold registration / metadata read | `ParquetFormat::infer_schema` in `datafusion-datasource-parquet/src/file_format.rs:331–411` creates `DFParquetMetadata`. Its `fetch_metadata_from_store` (`metadata.rs:289–341`) asks for a suffix and follows the decoder's range requests. For this file, the configured suffix is 524,288 bytes, covers the trailer, and is too short to cover the whole footer. `ParquetMetaDataPushDecoder::try_decode` (`parquet/src/file/metadata/push_decoder.rs:368–436`) then asks for the complete 2,439,316-byte footer and finds no index range. **2,963,604 bytes** is the sum of those two request lengths on this cache-miss path, including overlap, not a memory peak. | The object store allocates the range buffers; the decoder retains pushed ranges while parsing its own metadata. The sum does not account for capacities, temporary parser allocations, decoded structures, the blocking I/O task, or physical/page-cache charge. `object_store/src/local.rs:447–458` handles the local range reads; no remote buffering contract was audited. |
| Statistics and plan construction | `DFParquetMetadata::fetch_metadata` (`metadata.rs:188–230`) can share cached parsed metadata by `Arc`. `ListingTable` (`datafusion-catalog-listing/src/table.rs:834–849,1004–1046`) obtains file statistics when enabled and can retain them separately. `statistics_from_parquet_metadata` (`metadata.rs:442–464`) sums row group lengths as `Precision::Exact`; `Count::value_from_stats` (`datafusion-functions-aggregate/src/count.rs:386–418`) turns that into an `Int64` for the COUNT-star literal. `AggregateStatistics::optimize` (`datafusion-physical-optimizer/src/aggregate_statistics.rs:46–91`) replaces the aggregate and its input with a literal projection and one placeholder row. | Exact row count tells nothing about parser, schema, column-statistics, optimizer, or plan-construction peak. `ParquetMetaData::memory_size` (`parquet/src/file/metadata/mod.rs:272–298`) reported **9,886,275 bytes** for the separately decoded metadata in this recorder. It is a structure estimate, excludes allocator overhead, can double-count shared pointers, and is neither a peak nor a contractual upper bound. |
| Execution and handoff | There is no `DataSourceExec` or `AggregateExec` in the selected plan. `PlaceholderRowExec::data` and `execute` (`datafusion-physical-plan/src/placeholder_row.rs:73–91,167–188`) create a one-row Null placeholder; `ProjectionExec` (`projection.rs:679–706`) projects a scalar into the output batch. The result has one Int64 value, **8 logical value bytes** by source, independently of file length. | No execution was observed. Stream, schema, Arrow buffer capacity and collector/host overhead are not included in the 8 bytes. No result-owner lifetime or allocator settlement was measured. |
| Teardown and reuse | The decoder's temporary range buffers are not the parsed-metadata cache entry. `DFParquetMetadata::cache_metadata` (`metadata.rs:274–285`) installs an `Arc` in the runtime cache; it can survive the plan that used it. The default 50 MiB metadata cache is configured in `datafusion-execution/src/cache/cache_manager.rs:38,351–362,445–451`. File statistics have their own cache. | The metadata cache limit applies to its entry-size accounting, not cold decode allocations, cache internals, other live owners, or Linux charge. Dropping the plan is not evidence of cache eviction or physical memory return. |

The earliest remaining boundary for this branch is **cold metadata acquisition
and decode**, before an admission decision based on the optimized plan. Treat
that phase as separately covered work, or explicitly own verified metadata in
the host background budget before admitting q0. Neither condition is established
here. The statistics-off path and other queries still need a scan audit; the
metadata-only result does not provide a backing-byte envelope for them.

## Reproduce the planning check

From the repository root, use a new scratch directory. Verify the two HTTP
206 ranges and the ETag before trusting the result. The tool refuses to replace
an existing mirror, rejects inconsistent counts or an unexpected trailer, and
rejects a footer with page indexes because the mirror has none of their bytes.

```sh
scratch=$(mktemp -d)
url=https://datasets.clickhouse.com/hits_compatible/hits.parquet
curl -fsS --max-filesize 2439316 --range 14777537122-14779976437 \
  --dump-header "$scratch/footer.headers" --output "$scratch/footer" "$url"
curl -fsS --max-filesize 8 --range 14779976438-14779976445 \
  --dump-header "$scratch/trailer.headers" --output "$scratch/trailer" "$url"
shasum -a 256 "$scratch/footer"
cargo run --locked --offline --manifest-path tools/coverage-map/Cargo.toml \
  --bin q0-parquet-plan -- "$scratch/footer" "$scratch/trailer" "$scratch/hits.parquet"
```

An aarch64 macOS replay reproduced the three recorded plans byte-for-byte.
A malformed trailer was rejected before creating a mirror. The statistics-off
control changes the physical plan without executing it. No prediction was frozen,
no allocator or cgroup samples were taken, and no closed round was rerun.
