# Adversarial pressure audit — 2026-11-19

## Verdict

**Experimental cooperative admission, not a general DataFusion OOM boundary.**
The existing successful 512 MiB tests are real, but cover a bounded workload.
An adversarial query with the guard enabled was killed before its first query
reservation request. Do not present this crate as production-ready protection
for arbitrary DataFusion queries on the strength of those successful runs.

The audit examined reservation acquisition/rollback/release, DataFusion's actual
`MemoryPool` callers, cgroup hierarchy discovery, shared-vector coverage, the
conditional Lean statement, and the deployment/compiler claims. It changed no
production admission rule, added no release dependency, and did not weaken any
existing check.

## P1: allocation can precede the interception point

DataFusion 55.2.0's `GroupedHashAggregateStream::poll_next` calls
`group_aggregate_batch` before `try_update_memory_reservation`. The latter sizes
already-built accumulators, group values and index buffers, then calls
`MemoryReservation::try_resize`. Relevant upstream source:
`datafusion-physical-plan/src/aggregates/grouped_hash_stream.rs`, around lines
657–710 and 983–1006. The source explicitly describes the reservation as trailing
the latest batch's actual state.

There are similar ordering concerns in `sorts/sort.rs`: coalescing builds
concatenated batches before resizing to the resulting footprint, and
`sort_batch_stream` constructs sorted batches before its reservation adjustment.
This does not mean every sort allocation is unbounded or unreserved; it means
the pool interface is not a universal before-allocation hook.

### Reproduction

The synthetic probe admits and materializes its input through the real guarded
pool, retaining that owner while DataFusion uses the Arrow buffers. Its outer
pool wrapper logs reservation calls and delegates them unchanged to
`PressurePool(GreedyMemoryPool)`. Both cases use:

- 16,000,000 distinct Int64 keys; `SELECT key, COUNT(*) ... GROUP BY key`;
- 512 MiB cgroup, zero swap, 448 MiB logical pool;
- 32 MiB allowance, 250 ms observation-age limit;
- one execution partition and the same input data.

Only input batch boundaries and DataFusion's matching batch-size setting differ.

| Case | Observed result |
|---|---|
| One 16,000,000-row input batch | OOM-killed with Savu enabled, 4.655-second service runtime |
| Input split into 8,192-row batches | Controlled `PressureError::InsufficientHeadroom`, exit 2, 2.817-second runtime |

Large-batch trace:

```text
try-grow call=0 consumer=audit-input bytes=129048576
before-query rows=16000000 batch_rows=16000000 kernel=132182016
pending=129048576 available=242085888
AggregateExec: mode=Single, gby=[key@0 as key], aggr=[count(Int64(1))]
DataSourceExec: partitions=1, partition_sizes=[1]
Finished with result: oom-kill
Main processes terminated with: code=killed/status=KILL
Service runtime: 4.655s
```

No query `try_grow` or infallible `grow` call appeared before death. In the
split-batch case, `SingleHashAggregateStream[0]` reached the pool repeatedly:

```text
try-grow call=1 consumer=SingleHashAggregateStream[0] bytes=458752
after-query growth_calls=265 logical_reserved=129048576
audit outcome: External error: physical growth refused:
requested 32768 bytes, 0 bytes available
```

These are the original audit measurements on feature commit `7e3e89a`. The
preserved [probe](../crates/savu/examples/admission_boundary.rs) adds explicit
dedicated-cgroup/limit checks and is compiled by the normal gate. It is not run
automatically: its large-batch mode intentionally reproduces an OOM.

Build in Linux, outside the constrained cgroup, then set `PROBE_BINARY` to the
absolute Cargo target path `debug/examples/admission_boundary`:

```sh
cargo build --locked --example admission_boundary --features linux
systemd-run --user --unit="savu-boundary-large-$(date +%s)" --wait --pipe \
  -p MemoryMax=512M -p MemorySwapMax=0 -p RuntimeMaxSec=60 \
  "$PROBE_BINARY" large
systemd-run --user --unit="savu-boundary-split-$(date +%s)" --wait --pipe \
  -p MemoryMax=512M -p MemorySwapMax=0 -p RuntimeMaxSec=60 \
  "$PROBE_BINARY" bounded
```

The expected current outcomes are OOM-kill and controlled refusal (exit 2),
respectively. Unknown required kernel telemetry returns exit 4, not a fabricated
capacity. Incorrect fixture configuration is refused before input allocation.
The probe uses synthetic numbers only; no production data or host is involved.

The same oversized query is preserved as the explicitly ignored acceptance test
`tests::known_failure_large_batch_ooms_before_query_reservation`. It currently
fails by process OOM-kill, not a catchable Rust panic. Build the test executable
with `cargo test --example admission_boundary --features linux --no-run`, then
run that executable in its dedicated 512 MiB, zero-swap cgroup with
`--ignored --exact tests::known_failure_large_batch_ooms_before_query_reservation
--nocapture --test-threads=1`. An ordinary green gate skips this known failure.
The expected failure does not count as successful OOM protection.

For diagnostic runs, `SAVU_SAMPLE_MEMORY=1` emits baseline, periodic (5 ms target)
and final JSON memory samples. `SAVU_PROBE_ROWS` permits smaller input scales up
to 16,000,000; it does not change the named acceptance test's fixed input.
The process installs `CountingAllocator<System>` for observation only. Its
unsettled-byte bound is emitted alongside the estimate. Readings are sequential,
sampling can miss peaks, and an OOM-truncated trace has incomplete coverage.

The [upstream assessment](upstream-memory.md) classifies the failure under the
existing DataFusion issue #13831; no duplicate issue was filed.

### Consequence and required work

This is a release blocker for a **general OOM-protection claim**, not evidence
that the guard miscomputed an accepted reservation. `admit` still reserves before
calling its application constructor. `PressurePool` can only decide when an
operator reaches the pool.

Setting a row count to 8,192 is **not a general fix**. Variable-width values,
hash-table growth, temporary copies, decoding, collected outputs and concurrent
work can have larger byte requirements. A production integration must establish
and enforce byte bounds for the supported paths, or move admission ahead of
those allocations in the execution engine. Increasing an unexplained allowance
cannot establish that contract. No changes to another repository or to upstream
DataFusion are made by this audit.

The Lean theorem remains valid but conditional: the oversized grouping state
exceeds the fixture's unmanaged-growth allowance. There is no query grant yet
to which the positive-grant theorem can apply. The theorem does not prove that
DataFusion observes reserve-before-allocation discipline or satisfies the later
physical-charge premise.

## Other material boundaries

- **Spilling is not transparent.** Hash aggregation's OOM-recovery branch matches
  `DataFusionError::ResourcesExhausted`; Savu's physical refusal preserves a typed
  error in `External`. A physical refusal can therefore fail a query rather than
  enter that recovery branch. Some sort paths handle arbitrary errors differently.
  Do not assume uniform automatic spilling from this adapter.
- **Deployment coverage remains restricted.** The reader requires the complete
  visible cgroup hierarchy and fails closed for hidden ancestors. A default
  container/private cgroup namespace is not automatically a supported deployment.
- **No production performance conclusion.** The survival fixture was compared
  with an OOM-killed control, not a healthy throughput/latency baseline. Synchronous
  hierarchy reads under the shared lock remain an unquantified production tradeoff.
- **Compiler compatibility improved evidence.** An actual Rust 1.94.0
  `cargo check --locked -p savu --lib --all-features` passed on macOS. This checks
  release-library compilation there, not Linux-only code or the runtime suite
  on that compiler. The regular gate and native tests use Rust 1.97.1.

No additional accounting defect was established in the inspected guard
acquisition, rollback or release paths. This is not a proof of Rust concurrency
or an exhaustive audit of every DataFusion operator. Existing observed successes
and the newly observed guarded failure must both remain visible.

Raw audit evidence is retained in `.sykli/flight-control/audit/`, including the
original probe source under `tree/`, `large.log`, `bounded.log`, `msrv.log`, and
validation logs for the preserved probe. Historical pressure reports are not
overwritten with these different workloads.
