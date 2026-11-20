# Memory accounting gap — 2026-11-20

**Experimental cooperative admission, not an OOM shield.** This session measured
the gap. It did not change admission logic, the adapter or Lean, and it makes no
enforcement-design decision.

## Scope and method

Measured Savu source: `c44c10a503e8452fa6f713a13698400105a4984c`.
The host fixture used an isolated archive of Ahti
`ec0ad7fad4c63ab58882f65c3cb1271c63e73365`, not a deployed server or production
data. The live Ahti checkout was not modified.

Both lock DataFusion **55.2.0**, with Arrow **59.3.2**. The final matrix contains
**78 runs: 26 configurations, three fresh processes each**. Earlier exploratory
example-binary runs are separate and are not pooled into this table.

- Linux 6.8.0-149-generic, aarch64, Lima `linux-dev`, four virtual CPUs,
  approximately 5.77 GiB VM RAM; Rust 1.97.1; debug/test profiles without debug info.
- Host: existing `GreedyMemoryPool`, 256 MiB pool, dedicated 1 GiB cgroup,
  zero swap, jemalloc, four Tokio workers, batch size 8,192. The harness uses
  the real hot store, query engine and response encoder. It does **not** install
  Savu's pressure adapter. Input is synthetic unique JSON payloads; 32/512 below
  is padding length, not the complete record size. The result-row cap is raised
  to input rows + 1, and the query timeout is 60 seconds.
- Probe: real `PressurePool(GreedyMemoryPool)`, 448 MiB pool, dedicated 512 MiB
  cgroup, zero swap, 32 MiB allowance, 250 ms observation-age limit, one execution
  partition. Input is admitted through the same pool and kept alive. `large`
  gives one batch; `bounded` gives 8,192-row batches. Neither name implies safety.
- A background sampler reads reservations, allocator bytes, then
  `memory.current`, targeting five milliseconds between samples. These reads
  are **sequential, not atomic**. Query start and end are also sampled.
- The probe installs `CountingAllocator<System>` in the test binary. It records
  the unsettled-counter error bound with every reading; at the reported
  maximal-gap samples this was 131,072 bytes. Host readings use refreshed jemalloc
  `stats.allocated`; no numerical sampling-error bound is established for them.
- The host physical plan is inspected before the baseline. The probe plans inside
  the sampled window. These are two distinct experiments, not an allocator A/B.
  Query results remain owned through the final sample. Instrumentation is included
  in process totals; its overhead has not been separately measured.

The host queries come from `ahti-server/tests/workhorse.rs` (count and ordered
projection) and `benchmarks/workloads/kubernetes-memory-pressure.json`
(distinct payload count). This is **named query-path coverage**, not the whole
mixed server workload. The store contains hot data; the plan's cold branch is
empty. Network transports, concurrent ingestion and maintenance are not exercised.

## Results: one table, bytes throughout

Each row summarizes **three runs**. Each peak column is the largest sampled value
of that metric across the three runs. Those peaks need not occur together.

`gap(t) = allocator(t) - reserved(t)` is calculated within each sequential
sample. **Overshoot** is the largest observed `gap(t)`, not a subtraction of
independent peaks. Its percentage is `100 × gap / reserved` at that same sample.
Zero reserved bytes makes the percentage undefined. A tiny reservation can produce
an enormous percentage: the count query can hold only a 52-byte result reservation
while the process still owns its hot store. This is not a percentage of its limit.

`Δ gap` is the largest per-run increase above that run's query-start gap.
The raw gap includes host storage, runtime and other intentionally off-pool memory;
it is **not all attributable to a query-accounting bug**. The baseline adjustment
helps describe changes but is not per-query ownership attribution.

Query names encode input rows, host payload padding, and shape. Operator keys,
from recorded plans:

- **C:** count; projection → aggregate → partition coalescing → aggregate →
  union of hot data source and empty cold scan.
- **D:** distinct payload count; projection → multiple aggregation stages,
  partition coalescing and repartition → union scan.
- **S:** ordered projection; sort-preserving merge → projection → union of
  per-source sorts and scans.
- **G:** adversarial Int64 grouping/count; projection → single aggregate →
  in-memory data source.

| Query / configuration | Operators | Sampled peak reserved | Sampled peak allocator | Sampled peak memory.current | Overshoot bytes | Overshoot % | Δ gap bytes | Outcome |
|---|---|---:|---:|---:|---:|---:|---:|---|
| host-10000-32-count | C | 52 | 12,186,592 | 31,207,424 | 12,186,592 | undefined (0 reserved) | 1,018,228 | success ×3 |
| host-10000-32-distinct_payload | D | 543,040 | 18,707,184 | 36,417,536 | 18,707,132 | 35975253.8% | 7,698,924 | success ×3 |
| host-10000-32-ordered_projection | S | 3,158,278 | 17,572,192 | 38,141,952 | 14,466,106 | 687.7% | 3,319,738 | success ×3 |
| host-10000-512-count | C | 52 | 17,904,408 | 43,315,200 | 17,904,356 | 34431453.8% | 1,319,948 | success ×3 |
| host-10000-512-distinct_payload | D | 4,475,200 | 33,490,232 | 67,190,784 | 33,490,232 | undefined (0 reserved) | 16,614,520 | success ×3 |
| host-10000-512-ordered_projection | S | 14,590,214 | 44,383,632 | 75,501,568 | 29,793,418 | 204.2% | 13,023,770 | success ×3 |
| host-50000-32-count | C | 52 | 43,356,200 | 82,403,328 | 43,356,148 | 83377207.7% | 1,074,252 | success ×3 |
| host-50000-32-distinct_payload | D | 6,328,960 | 56,246,464 | 100,421,632 | 53,857,241 | 6577.1% | 11,515,209 | success ×3 |
| host-50000-32-ordered_projection | S | 18,098,558 | 64,598,704 | 123,301,888 | 47,721,164 | 906.8% | 5,391,164 | success ×3 |
| host-50000-512-count | C | 52 | 71,306,936 | 134,402,048 | 71,306,884 | 137128623.1% | 1,084,328 | success ×3 |
| host-50000-512-distinct_payload | D | 35,689,088 | 129,185,832 | 230,215,680 | 114,368,547 | 885.9% | 44,131,819 | success ×3 |
| host-50000-512-ordered_projection | S | 69,098,715 | 144,126,392 | 290,885,632 | 94,328,796 | 189.4% | 24,034,180 | success ×3 |
| host-200000-32-count | C | 52 | 162,920,736 | 313,270,272 | 162,920,684 | 313309007.7% | 939,476 | success ×3 |
| host-200000-32-distinct_payload | D | 39,687,144 | 209,765,040 | 383,434,752 | 179,181,024 | 585.9% | 17,202,416 | success ×3 |
| host-200000-32-ordered_projection | S | 69,674,858 | 270,304,952 | 458,657,792 | 200,884,046 | 289.4% | 38,872,046 | success ×3 |
| host-200000-512-count | C | 52 | 274,887,192 | 513,175,552 | 274,887,140 | 528629115.4% | 947,812 | success ×3 |
| host-200000-512-distinct_payload | D | 247,637,269 | 586,324,512 | 936,615,936 | 414,836,752 | 553.0% | 140,951,936 | success ×3 |
| host-200000-512-ordered_projection | S | 255,508,110 | 548,203,952 | 1,053,458,432 | 381,623,585 | 2327.6% | 107,693,009 | success ×3 |
| probe-250000-large | G | 17,582,912 | 21,710,891 | 27,209,728 | 18,662,315 | 612.2% | 19,591,325 | success ×3 |
| probe-250000-bounded | G | 15,598,720 | 19,869,372 | 25,362,432 | 7,973,436 | 67.0% | 8,901,566 | success ×3 |
| probe-1000000-large | G | 9,048,576 | 86,401,839 | 95,240,192 | 77,353,263 | 854.9% | 78,282,264 | success ×3 |
| probe-1000000-bounded | G | 59,249,152 | 78,586,078 | 88,092,672 | 34,344,670 | 77.6% | 35,272,228 | success ×3 |
| probe-4000000-large | G | 33,048,576 | 345,165,483 | 341,073,920 | 312,116,907 | 944.4% | 313,045,908 | refusal ×3 |
| probe-4000000-bounded | G | 233,663,488 | 313,452,273 | 310,403,072 | 139,828,977 | 80.5% | 140,691,995 | success ×3 |
| probe-16000000-large | G | 129,048,576 | 537,165,476 | 533,856,256 | 408,116,900 | 316.3% | 409,045,892 | OOM; partial ×3 |
| probe-16000000-bounded | G | 263,528,448 | 269,353,306 | 283,848,704 | 69,984,602 | 35.1% | 70,638,624 | refusal ×3 |

The three OOM runs' traces are **partial**: the process could not emit
an end sample. Their values are observations before death, not complete peaks.
All three were reported as `oom-kill`, with no query `try_grow` or infallible
`grow` call logged before death. The observed input reservation remained
129,048,576 bytes. The report program returns **exit 4** for the combined dataset
because these traces are incomplete; it does not convert them into zero or success.

Totals: 69 successful checked completions, six typed physical-pressure refusals,
three process kills. “Success” means the harness checked the returned row count;
host count/distinct-count cases also checked the scalar count. It is not a complete
value-by-value SQL oracle for projections or grouped output.

The extra gap is not constant across this matrix. With 512-byte padding, the
distinct-count runs' Δ gap ranged from 13,506,968–16,614,520 bytes at 10,000 rows,
37,102,512–44,131,819 at 50,000, and 73,644,155–140,951,936 at 200,000. The three
200,000-row ordered-projection runs ranged from 74,047,327 to 107,693,009 bytes.
These are measured ranges, **not fitted growth laws or safe headroom values**.

## Classification of the adversarial failure

The operator is `GroupedHashAggregateStream`, implementing `AggregateExec`.
In the **55.2.0** source:

1. [grouped_hash_stream.rs:661](https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/grouped_hash_stream.rs#L661)
   calls `group_aggregate_batch` before the reservation update at line 710.
2. [grouped_hash_stream.rs:881](https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/grouped_hash_stream.rs#L881)
   calls `group_values.intern`. A single Int64 key selects
   `GroupValuesPrimitive` through
   [group_values/mod.rs:145](https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/group_values/mod.rs#L145).
3. [single_group_by/primitive.rs:156](https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/group_values/single_group_by/primitive.rs#L156)
   enters the hash table; line 168 inserts a new group.
   [Line 169](https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/group_values/single_group_by/primitive.rs#L169)
   pushes its value into a `Vec`, and line 175 pushes the group index into another
   `Vec`. These containers grow as needed during the batch, without a preceding
   operator reservation update.
4. Only later,
   [grouped_hash_stream.rs:1006](https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/grouped_hash_stream.rs#L1006)
   calls `reservation.try_resize(new_size)`.

This identifies allocation-capable sites before reservation. No allocation-stack
trace was captured at the kill, so **which individual allocation triggered it is
unverified**.

The mechanism matches open [#13831](https://github.com/apache/datafusion/issues/13831):
OOM inside `group_aggregate_batch`, with accounting updated after a batch. Our
primitive-key reproduction differs from its original wide-string input.
Open [#25606](https://github.com/apache/datafusion/issues/25606) is related
aggregate-map transient-growth work, not a demonstrated exact allocation match.

The requested comparisons are:
[#22723](https://github.com/apache/datafusion/issues/22723) is closed/completed and
concerns nested-loop join spilling; this plan has no join.
[#22739](https://github.com/apache/datafusion/issues/22739) is open and concerns
group-output decoding in `GroupValuesRows::emit`; this failure precedes that
output path on primitive keys.
[#20714](https://github.com/apache/datafusion/issues/20714) is the broader open
memory-accounting proposal. No duplicate issue was drafted or posted because
#13831 already describes the matching mechanism.

The named test
`tests::known_failure_large_batch_ooms_before_query_reservation` is preserved in
`admission_boundary`. It is explicitly ignored by the ordinary gate with a
reason, not silently skipped or counted as a safety pass. **It was explicitly
executed in this session and OOM-killed after 3.157 seconds.** An arbitrary error
or panic does not satisfy its assertion; it requires a typed physical refusal.

## Upstream status, verified in this session

- [Epic #22758](https://github.com/apache/datafusion/issues/22758): open collection
  of accounting limitations, not a delivered safety guarantee.
- [Issue #22898](https://github.com/apache/datafusion/issues/22898): open proposal
  distinguishing post-construction Arrow `claim()` from proposed fallible builder
  growth. Post-construction accounting cannot stop the preceding allocation.
- [PR #22626](https://github.com/apache/datafusion/pull/22626): merged
  **2026-06-02**, adding opt-in SLT allocator auditing and supporting APIs.
  **Reverted by [#22860](https://github.com/apache/datafusion/pull/22860) on
  2026-06-10.** It is not an available 55.2.0 library allocator.
- [PR #22834](https://github.com/apache/datafusion/pull/22834): **closed without
  merging**. It proposed example-only `OomGuard`, relying on an unstable
  allocation-error hook. No core/library API was delivered by it.

Both release 55.2.0 and inspected upstream main
`c6c1cc31d2f433930c9b4f3ca9fea023846ac276` lack the reverted SLT
`memory-accounting` feature and pool-limit `try_resize` method. Do not confuse
the latter with `MemoryReservation::try_resize`, which both have.
Both offer `ArrowMemoryPool`; its `reserve`/resize adapters call **infallible**
`grow`/resize. It provides accounting, not a checked pre-allocation hook.

For the named proposals, there is **no current main-only allocator API to enable**.
Other differences between main and 55.2.0 were not exhaustively audited.
[Upstream source notes](upstream-memory.md) retain the exact checked surfaces.

## Reproduction and evidence

The measurement harnesses are test-binary code, not library code:

- [Savu test entry point](../crates/savu/tests/memory_gap.rs), reusing the preserved
  [adversarial query](../crates/savu/examples/admission_boundary.rs).
- [Host test fixture](../crates/savu/tests/fixtures/host_memory_gap.rs), compiled
  against the isolated host revision with its existing dependencies.
- [Shared sampler](../crates/savu/examples/support/gap.rs) and
  [Rust report generator](../crates/savu/examples/memory_gap_report.rs).

Build on Linux outside the constrained cgroup:

```sh
cargo test --locked --test memory_gap --features linux -j 1 --no-run
```

Set `TEST_BINARY` to Cargo's emitted absolute executable path, then run each
case in a fresh unit. For example:

```sh
systemd-run --user --unit="savu-gap-$(date +%s)" --wait --pipe \
  -p MemoryMax=512M -p MemorySwapMax=0 -p RuntimeMaxSec=120 \
  --setenv=SAVU_SAMPLE_MEMORY=1 --setenv=SAVU_PROBE_ROWS=16000000 \
  "$TEST_BINARY" large
```

`bounded` uses smaller batches. Ordinary `cargo test` invokes this custom
diagnostic target without arguments and prints **NOT RUN** with its required
conditions. It never launches the destructive case in the gate's own cgroup.

For the host fixture, use an isolated checkout of the recorded host commit.
Copy `host_memory_gap.rs` to `ahti-server/tests/fixtures/host_memory_gap.rs`
and `gap.rs` to `ahti-server/examples/support/gap.rs`. Add only this test target
to that isolated manifest (no dependency changes):

```toml
[[test]]
name = "memory_gap"
path = "tests/fixtures/host_memory_gap.rs"
harness = false
```

Build with `cargo test --locked -p ahti-server --test memory_gap -j 1 --no-run`.
Run the emitted executable in a fresh 1 GiB, zero-swap cgroup with arguments
`ROWS PADDING SHAPE`. Supported rows are 10000/50000/200000, padding 32/512,
and shapes `count`, `distinct_payload`, `ordered_projection`.
Both harnesses reject the wrong dedicated-cgroup configuration before fixture
allocation. No host production source is patched.

[Per-run summaries](evidence/gap-runs.jsonl) retain all 78 repetitions, the raw
three readings at maximal gap, baselines, outcomes and partial-coverage flags.
[Raw logs and environment](evidence/gap-raw.tar.gz) include the operator plans,
sampler timestamps, real process exit statuses and the separately executed
named failure. The source and binary hashes are in its `environment.txt`;
the host fixture/shared-source hashes match the committed files.

Regenerate summaries with `cargo run --locked --example memory_gap_report -- LOG...`.
Pass only run logs, not build logs. The combined matrix intentionally returns 4
because three processes died before final sampling. A validation check confirmed
78 records, 75 complete observed windows, three OOM-truncated windows, and no
other incomplete run. Preliminary measurements remain separate.

Validation in this session also exercised deliberate faults: replacing unknown
allocator data with zero, dropping the reservation subtraction, and marking a
truncated trace complete each made its check fail. The real report executable
returned 4 for an empty input log, with unknown peaks, not zero-valued peaks.
Savu's native Linux regression tests (77 unit tests plus the ordinary integration
suites) and strict Clippy passed on the measured source. The host fixture was
compiled and executed on Linux; the full Ahti repository gate was not run.

## What is still unknown

- True continuous peaks and the size of missed sub-five-millisecond bursts.
  The three views are not atomic. Counter uncertainty and read skew affect
  differences; sampled allocator estimates are not formal peak bounds.
- Per-query allocation ownership. The host process owns storage and runtime
  memory too. Neither raw gap nor baseline adjustment identifies every owner.
- Which exact allocation caused the adversarial kill. Source order and the
  absence of query reservation calls are established; an allocating stack at
  the kill was not captured.
- Cold-data queries, joins, concurrent query/ingest/maintenance load, network
  response delivery, other payload distributions and other allocators.
- Allocator fragmentation, retained pages and file-cache contributions as
  separate causes of kernel charge in these runs.
- Production/release-build performance and instrumentation overhead.
- Any universal headroom figure, OOM protection, new enforcement mechanism,
  or stronger Lean-to-runtime correspondence. None was established or adopted.

