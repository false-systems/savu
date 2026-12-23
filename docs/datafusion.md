# DataFusion and Arrow memory accounting

[Savu](../README.md) · [Research index](research.md) · [Reproduction](reproduction.md)

Savu asks what a host can safely infer from the engine's reservation
stream. DataFusion owns its execution policy and decides how operators
respond to pressure. Savu can supply a host policy around a finite pool,
coordinate application allocations and measure the resulting process.

The published experiments discussed here used DataFusion 55.2.0 and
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
path. This is a source reading of one path. The historical failure and
peak figures require a new experiment on the current operators.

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

## Possible upstream tests

| Candidate | Portable check | Question for maintainers |
| --- | --- | --- |
| Batch growth | Trace reservation requests and injected refusals for bounded input batches. Check result or typed refusal and final release. Avoid relying on an actual OOM. | Which operator and emission mode should define the contract on current main? |
| Duplicate at a table boundary | Vary the final key order at constant frequencies. Compare peak pool demand and correct output. Keep allocator-specific byte totals in a benchmark. | Is a reservation trace useful alongside aggregation memory-limit tests? |
| Shared Arrow output | Keep a slice live after dropping its parent, then release the final owner. Distinguish shared backing buffers from independently allocated metadata. | Which layer should own deduplication and which should report retained capacity? |

These are proposals. First reproduce against a recorded upstream revision
and minimize the fixture so a maintainer can run it without Savu or Ahti.

## Draft community introduction

> We have been comparing DataFusion reservations with allocator and Linux
> cgroup measurements in a host-side study. In DataFusion 55.2.0, swapping
> the last two rows of an integer GROUP BY changed peak reservations even
> though group counts at batch boundaries stayed fixed. We also recorded
> how input batch size changed the outcome of a guarded aggregation.
>
> Here are the [paired observations](https://github.com/false-systems/savu/blob/deb1f177feca04b29b2a3d7cf9002dcdaaa10709/docs/query-enforcement-result.md#the-final-two-rows-matter)
> and [reservation timing study](https://github.com/false-systems/savu/blob/c63fd061e4afb0526feff666dddd55af36ae3636/docs/gap-report.md#classification-of-the-adversarial-failure).
> Since grouped aggregation has changed, which current path would be most
> useful to recheck? Would a small regression fixture comparing reservation
> events and final release be useful alongside the memory-limit tests?
