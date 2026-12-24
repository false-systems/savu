# DataFusion and Arrow memory accounting

[Savu](../README.md) · [Research index](research.md) · [Reproduction](reproduction.md)

Savu asks what a host can safely infer from the engine's reservation
stream. DataFusion owns its execution policy and decides how operators
respond to pressure. Savu can supply a host policy around a finite pool,
coordinate application allocations and measure the resulting process.

The original experiments used DataFusion 55.2.0 and
Arrow 59.3.2. See the [dependency hashes](evidence/query-enforcement/dependencies.sha256)
and [lockfile](../Cargo.lock). The upstream review below was refreshed on
2026-12-23. The [November source review](upstream-memory.md) is a dated
record of an earlier tree.

## What upstream already knows

| Topic | Upstream record and status at review |
| --- | --- |
| Memory accounting | [DataFusion #22758](https://github.com/apache/datafusion/issues/22758) tracks limitations. [#25650](https://github.com/apache/datafusion/issues/25650) discusses allocator-level approaches. Both are open. |
| Grouped aggregation | [#13831](https://github.com/apache/datafusion/issues/13831) reports an OOM during aggregation. [#24704](https://github.com/apache/datafusion/issues/24704) tracks work on blocked or chunked storage. Both are open. |
| Capacity and ownership | [#22526](https://github.com/apache/datafusion/issues/22526) concerns the size attributed to slices of a larger output batch. [#23658](https://github.com/apache/datafusion/issues/23658) asks for more aggregation tests under memory limits. Both are open. |
| Arrow accounting | [DataFusion #22898](https://github.com/apache/datafusion/issues/22898) and [arrow-rs #8938](https://github.com/apache/arrow-rs/issues/8938) are open discussions about tracking buffers through memory pools. [arrow-rs #12543](https://github.com/apache/arrow-rs/issues/12543), a specific zero-capacity shrink issue, is closed. |
| Earlier instrumentation | [#22626](https://github.com/apache/datafusion/pull/22626) introduced test instrumentation and was reverted by [#22860](https://github.com/apache/datafusion/pull/22860). The example guard in [#22834](https://github.com/apache/datafusion/pull/22834) closed unmerged. |

## Which source is being measured?

On the [55.2.0 grouped path](https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/grouped_hash_stream.rs#L658-L711),
processing the input batch precedes the reservation update. A host
cannot refuse earlier allocations through that later call.

Upstream [removed the legacy implementation](https://github.com/apache/datafusion/pull/27743).
On the [reviewed partial aggregation path](https://github.com/apache/datafusion/blob/3f47099ee7622cd6286b5f02af20e02a31ec5882/datafusion/physical-plan/src/aggregates/hash_stream.rs#L375-L414),
`aggregate_batch` precedes a conditional `try_resize` on the early-emission
path. This is a source reading of one path. The earlier OOM still needs a fresh reproduction.
The [new comparison](#the-same-query-at-two-revisions) covers single-mode
aggregation under finite pool limits.

Both the [release adapter](https://github.com/apache/datafusion/blob/55.2.0/datafusion/execution/src/memory_pool/arrow.rs#L49-L65)
and the [reviewed DataFusion adapter](https://github.com/apache/datafusion/blob/3f47099ee7622cd6286b5f02af20e02a31ec5882/datafusion/execution/src/memory_pool/arrow.rs#L35-L54)
call infallible reservation growth and resize. The corresponding
[Arrow pool traits](https://github.com/apache/arrow-rs/blob/5d55adc03a2b584db3ddcb19fe876664ead17f7b/arrow-buffer/src/pool.rs#L24-L66)
return a reservation from `reserve` and no error result from `resize`.
These calls can record ownership. They do not give a host a fallible
pre-allocation decision.

## Evidence that may help maintainers

**Batch size and order of calls.** In the [guarded aggregation comparison](pressure-audit.md),
one large batch led to an OOM kill before the first query reservation.
Smaller batches produced a controlled pressure refusal on the tested path.
The [gap report](gap-report.md#classification-of-the-adversarial-failure)
records the source path and incomplete observations. This adds a controlled
comparison to a previously reported class of problems.

**Key order at fixed cardinality.** In a [matched pair](query-enforcement-result.md#the-final-two-rows-matter),
swapping the final two rows preserved key frequencies and group counts
at batch boundaries. The peak pool reservation rose from 7,897,088 to
11,567,104 bytes. The two retained output buffers had the same capacities
across runs. See cases `last-new` and `last-duplicate` in the
[forecast](evidence/query-enforcement/predictions.json),
[raw observations](evidence/query-enforcement/observations.jsonl)
and [checked report](evidence/query-enforcement/report.json).
The [table replacement study](query-overlap-result.md) explains the
duplicate lookup on this pinned path. The numbers are version-specific.

**Arrow ownership.** [Batch metadata and spare capacity](query-ownership-result.md)
changed allocation demand even with shared array storage. The
[delivery tests](../crates/savu/tests/execution_contract/concurrent.rs)
exercise a related lifetime issue when a client keeps an output alive.
These observations concern different owners and do not reproduce the
specific slice accounting issue in #22526.

## The same query at two revisions

**At a 9 MiB pool limit, swapping the final two rows changed the outcome
on both tested revisions.** One ordering returned every correct group.
The other exhausted its reservation budget. Both returned the pool to
zero. This is a result about an execution budget. No physical memory
limit was imposed by this fixture.

The [standalone test](../experiments/df-reservations/tests/reservations.rs)
uses `SELECT key, COUNT(*) AS n FROM t GROUP BY key` on 1,835,008
non-null Int64 rows in batches of 4,096. There are 229,376 groups in
one partition. Key zero occurs 15 times, the final key once, and each
other key eight times. The final two rows contain zero and the only
occurrence of the final key. Every batch boundary has the same number
of distinct keys in both orders. Temporary files are disabled.

| DataFusion and Arrow | Last row is new, 64 MiB pool | Last row repeats, 64 MiB pool | Runs |
| --- | ---: | ---: | --- |
| 55.2.0 and 59.3.2 | 7,897,088 | 11,567,104 | [First](evidence/df-reservations/pinned-1.txt) · [Second](evidence/df-reservations/pinned-2.txt) |
| [3f47099e](https://github.com/apache/datafusion/commit/3f47099ee7622cd6286b5f02af20e02a31ec5882) and 60.2.0 | 8,683,640 | 13,140,088 | [First](evidence/df-reservations/upstream-1.txt) · [Second](evidence/df-reservations/upstream-2.txt) |

The numbers are peak reported pool reservations in bytes. Both orders
completed at 64 MiB. Both returned a typed resource error at one byte.
On success a one-value slice remained readable after all output batches
dropped. The eight logical bytes shared a key buffer of 2,097,152 bytes
capacity at zero pool reservation. This illustrates a buffer lifetime.
It does not establish a leak or identify an accounting defect.

The release peaks reproduce the [archived pair](query-enforcement-result.md#the-final-two-rows-matter)
without Savu or Ahti. The [current single-mode dispatch](https://github.com/apache/datafusion/blob/3f47099ee7622cd6286b5f02af20e02a31ec5882/datafusion/physical-plan/src/aggregates/mod.rs#L1416-L1420)
uses a different implementation from 55.2.0. It [reserves the initial table](https://github.com/apache/datafusion/blob/3f47099ee7622cd6286b5f02af20e02a31ec5882/datafusion/physical-plan/src/aggregates/single_stream.rs#L192-L198)
and [processes the batch before resizing](https://github.com/apache/datafusion/blob/3f47099ee7622cd6286b5f02af20e02a31ec5882/datafusion/physical-plan/src/aggregates/single_stream.rs#L340-L351).
These are source observations. The test did not trace individual
allocations or establish that the earlier duplicate-lookup mechanism
explains the new peaks. Neither the old OOM nor a general input-order
rule follows from these runs.

[Reproduction commands](../experiments/df-reservations/README.md) ·
[Source and output hashes](evidence/df-reservations/manifest.sha256)

The comparison was exploratory on x86-64 Linux, Rust 1.97.1. We chose
9 MiB after seeing the high-budget peaks. Each saved invocation ran
the entire matrix in a fresh test process. The test accepts either
correct completion or a checked refusal at that middle limit.

The [paired follow-up](df-paired-result.md) keeps the SQL and input
distributions fixed while varying how long a second query holds a grant.
It separates simultaneous starts from simultaneous reservation peaks.

## Possible upstream tests

| Candidate | Portable check | Question for maintainers |
| --- | --- | --- |
| Batch growth | Trace reservation requests and injected refusals for bounded input batches. Check result or typed refusal and final release. Avoid relying on an actual OOM. | Which operator and emission mode should define the contract on current main? |
| Duplicate at a table boundary | Vary the final key order at constant frequencies. Compare peak pool demand and correct output. Keep allocator-specific byte totals in a benchmark. | Is a reservation trace useful alongside aggregation memory-limit tests? |
| Shared Arrow output | Keep a slice live after dropping its parent, then release the final owner. Distinguish shared backing buffers from independently allocated metadata. | Which layer should own deduplication and which should report retained capacity? |

The paired test is ready for maintainer feedback. The other cases need
separate fixtures. No patch has been submitted.

## Draft community introduction

> Would a small GROUP BY test for reservation release be useful upstream?
> We ran the same single-partition Int64 COUNT on DataFusion 55.2.0 and
> [3f47099e](https://github.com/apache/datafusion/commit/3f47099ee7622cd6286b5f02af20e02a31ec5882).
> Swapping the final two rows preserved the key frequencies and group
> counts at every batch boundary. With a 9 MiB pool and spilling disabled,
> one order completed and the other returned a resource error on both
> revisions. Every run returned the pool to zero.
>
> Here are the [original measurements](https://github.com/false-systems/savu/blob/deb1f177feca04b29b2a3d7cf9002dcdaaa10709/docs/query-enforcement-result.md#the-final-two-rows-matter).
> We have a self-contained Rust test that uses DataFusion and Tokio.
> Would you prefer a test for correct results, typed refusal and final
> release, with the input-order comparison left as a diagnostic?
