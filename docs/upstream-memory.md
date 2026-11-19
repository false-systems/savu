# Upstream memory accounting, checked 2026-11-20

Savu is experimental cooperative admission, **not OOM protection**. These findings
do not select a new enforcement design or upgrade that claim.

## Exact target

The lockfile and SQL test dependency target **DataFusion 55.2.0**. The released
library dependencies allow the 55.2-compatible range; the evidence here is for
the locked version, not every compatible resolution. Arrow resolves to 59.3.2.
The inspected host checkout also locks DataFusion 55.2.0.

## What exists, and what does not

| Upstream work | Verified status and relevance |
|---|---|
| [Epic #22758](https://github.com/apache/datafusion/issues/22758) | Open collection of memory-accounting limitations; not a delivered guarantee. |
| [#22898](https://github.com/apache/datafusion/issues/22898) | Open proposal distinguishing post-construction `claim()` from proposed fallible builder growth. Claims cannot prevent the allocation that precedes them. |
| [PR #22626](https://github.com/apache/datafusion/pull/22626) | Merged 2026-06-02 at `488a5845`. Added opt-in SLT allocator auditing and supporting pool-resize APIs; the allocator was test infrastructure, not a normal DataFusion library allocator. |
| [PR #22860](https://github.com/apache/datafusion/pull/22860) | **Reverted that work**, merged 2026-06-10 at `666f8621`. The 55.2.0 SLT manifest has no `memory-accounting` feature; its `MemoryPool` trait has no pool-limit `try_resize`. Do not confuse that with `MemoryReservation::try_resize`, which does exist. |
| [PR #22834](https://github.com/apache/datafusion/pull/22834) | **Closed without merging.** Proposed an example-only `OomGuard`, not a core API. It used unstable `alloc_error_hook` through `RUSTC_BOOTSTRAP`, query-worker stamping and a jemalloc-resident polling thread. Its description is not evidence of a supported stable recovery mechanism. |
| [#25650](https://github.com/apache/datafusion/issues/25650) | Open later discussion of allocator-level observation/enforcement; explicitly records the revert. |

In 55.2.0, `datafusion_execution::memory_pool::arrow::ArrowMemoryPool` exists.
Its Arrow `reserve` implementation calls **infallible** `reservation.grow`, and
its resize adapter calls infallible `MemoryReservation::resize`. It supports
accounting, but is not a fallible pre-allocation safety hook. Simply wrapping it
with Savu does not convert these calls into checked grants.

Current upstream `main` was also checked at
`c6c1cc31d2f433930c9b4f3ca9fea023846ac276`. Its SLT manifest likewise has no
`memory-accounting` feature; its pool trait lacks the reverted pool-limit resize
method, and its Arrow adapter still uses infallible `grow`/`resize`. None of the
allocator wrappers described in #22626/#22834 is a current main-only API that
Savu can enable. This is a check of those named surfaces, not an exhaustive audit
of every memory-related change between 55.2.0 and main.

Sources checked include the [55.2.0 SLT manifest](https://github.com/apache/datafusion/blob/55.2.0/datafusion/sqllogictest/Cargo.toml),
[pool trait](https://github.com/apache/datafusion/blob/55.2.0/datafusion/execution/src/memory_pool/mod.rs),
and [Arrow adapter](https://github.com/apache/datafusion/blob/55.2.0/datafusion/execution/src/memory_pool/arrow.rs),
as well as the locally installed release sources. Saved API responses are under
`.sykli/flight-control/upstream/`.

## Reproducer classification

The named counterexample is
`known_failure_large_batch_ooms_before_query_reservation`, in
[`admission_boundary`](../crates/savu/examples/admission_boundary.rs).
It exercises a single-partition Int64 grouping operation, not a join or a
variable-width group-output decoder.

- **Matching mechanism: [#13831](https://github.com/apache/datafusion/issues/13831),
  open, “OOM in `GroupedHashAggregateStream::group_aggregate_batch()`”.** Its
  discussion explicitly identifies reservation updates after processing a batch.
  Our synthetic Int64 case is a different input manifestation of that boundary,
  not proof of the exact same allocating instruction as the original string case.
- [#25606](https://github.com/apache/datafusion/issues/25606) separately covers
  transient aggregate-map growth. It reinforces why a row count or unexplained
  constant is not a byte bound; our traces do not isolate a specific resize peak.
- [#22723](https://github.com/apache/datafusion/issues/22723), closed completed,
  concerns nested-loop join spilling. Our plan contains no join: not this case.
- [#22739](https://github.com/apache/datafusion/issues/22739), open, concerns
  `GroupValuesRows::emit` output decoding. Our failure happens before the first
  query reservation, on a primitive grouping path: related family, not an exact
  match to that output-decoding report.
- [#20714](https://github.com/apache/datafusion/issues/20714) is the broader open
  accounting/benchmark proposal, not a more specific diagnosis.

The gap therefore already has an upstream issue number: **#13831**. No duplicate
issue was filed. Linking the existing report is not a new upstream contribution;
no public comment or claim of a novel discovery was made.

## Order of remaining work

Measure pool reservations, allocator usage and kernel charge per query shape and
input scale before selecting enforcement. Retain baseline, sample interval,
allocator error bounds, failed runs and incomplete coverage. Do not subtract
independent peaks to manufacture a simultaneous gap.

An allocator wrapper would be installed by the final host executable, not by the
library. Counting allocations and safely turning failed allocations into query
errors are different problems: stable Rust infallible allocations do not become
recoverable query errors merely because `GlobalAlloc::alloc` returns null. No
unstable hook, allocator panic or new wrapper policy is adopted here.

Only after the enforced mechanism is chosen should its hypotheses be aligned
with Lean and exercised by corresponding tests. The existing conditional proof
does not establish the missing pre-allocation discipline. The claim stays frozen
until repeated adversarial runs yield query errors rather than process kills
on explicitly named supported paths.
