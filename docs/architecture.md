# How Savu accounts for memory

[Savu](../README.md) · [Integration](integration.md) · [Verification](verification.md)

A memory promise sets aside capacity for an owner. Two decisions can apply
to the same work. Can it take more of the host's logical budget? Is there
room for its next physical growth? These decisions use different accounts
and have different release conditions.

## Three views

![Engine reservations, allocator statistics and cgroup charge are sampled separately.](../branding/views.svg)

| Reading | Scope | What can be missed |
| --- | --- | --- |
| DataFusion `MemoryPool` | Reservations registered with this pool, including admitted application values | Allocations made outside the pool or reported after growth |
| `CountingAllocator` | Requested bytes less freed bytes through the installed Rust allocator | Other allocation paths, page residency and the unsettled part of each thread's counters |
| `AllocatorStats` | Optional figures from the underlying allocator | Attribution to a query and memory held elsewhere |
| Linux `memory.current` | The cgroup and its descendants, including file cache and other tasks | Which owner caused a charge and changes between readings |

The [snapshot reader](../crates/savu/src/snapshot.rs) takes these readings
in sequence. Even process-wide and pool-wide peaks from the same run may
occur at different times. Record the order, scope and uncertainty of any
comparison. The [gap report](gap-report.md) shows how a truncated trace
affects what can be inferred.

## Debt

`Snapshot::debt()` estimates a discrepancy in bytes. Its calculation is

```text
cache estimate = max(file − shmem, 0)
charge         = max(memory.current − cache estimate, 0)
claimed        = max(pool reservations, allocator in use, 0)
debt           = max(charge − claimed, 0)
overclaim      = max(claimed − charge, 0)
```

The cache adjustment is a heuristic. The guard checks unadjusted cgroup
headroom. The maximum in `claimed` avoids adding overlapping quantities,
but it cannot reconstruct their union. Missing kernel, allocator, file or
shared-memory readings leave debt unknown. A positive overclaim can arise
when the pool promises space before a process touches pages.

With matching jemalloc statistics, **fragmentation** is active minus
allocated and **held** is resident minus active. A missing or inverted
pair gives no estimate. The residual `charge − claimed − fragmentation − held`
keeps its sign. The [allocator reader](../crates/savu/src/held.rs) keeps
jemalloc's retained virtual address space separate from resident memory.

## Freed memory that Linux still charges

![An illustrative sequence. The last owner frees a value and returns its reservation. The allocator keeps pages for reuse and the cgroup charge can persist until later reclaim.](../branding/release.svg)

A released reservation makes logical capacity available. An allocator
can reuse freed space without immediately returning pages. Other live
allocations may share those pages. Later work can therefore fit with
little new charge, or a request can be refused while the pool has room.
The diagram shows one possible ordering. There is no recovery deadline.

The [thread placement](query-retention-result.md), [arena](query-arenas-result.md)
and [Ahti recovery](ahti-creep-result.md) studies vary the owner and
allocator conditions. None supplies a universal conversion factor between
requested bytes and Linux charge.

## Outstanding promises and admission

![The smallest observed headroom is divided between an allowance, existing promises, a new request and unused space.](../branding/promises.svg)

For a positive request the [pressure guard](../crates/savu/src/pressure.rs)
reads the visible hierarchy while holding the shared accounting lock.
For each finite limit it computes remaining room from the limit and
current charge. The smallest remaining room must cover the allowance,
pending promises and the new request. An incomplete hierarchy, no finite
limit, or an invalid observation prevents a positive grant.

A grant increases the pending count before another caller can use that
room. A parent-pool refusal rolls back the provisional amount. A growth
permit covers work until it materializes or is abandoned. With DataFusion
the adapter cannot observe materialization, so it conservatively keeps
the promise until shrink or drop. Already charged pages may count again
as pending. See the [writer](ahti-writer-result.md) and
[materialization](ahti-materialized-result.md) comparisons.

The lock coordinates callers of one guard. It cannot freeze the kernel's
counters, prevent another process allocating or stop a limit change.
See the [physical bound and its premises](pressure-verification.md#conditional-physical-charge-bound).

## The ledger of memory promises

The [Rust ledger](../crates/savu/src/ledger.rs) and [Lean model](../spec/Savu/Ledger.lean)
describe a separate allocation policy. The host chooses the consumers and
capacity at creation. Snapshot debt does not automatically enter the ledger.

- **Protected consumers** can reserve up to a floor. A request within
  that floor can cut elastic claims when the fixed commitments fit.
  A consumer that needs to burst must represent that work separately.
- **Elastic consumers** give up space in priority order, lowest first,
  with the lower identifier breaking a tie. The final cut can be partial.
- **Shared buffers** count once until their final owner leaves.
- **Debt and overrun** record additional charge. Growth can exhaust
  elastic capacity. Any excess stays visible as overrun and moves back
  into debt when space becomes available.

The ledger computes cuts. A running host would need to select victims,
wait for acknowledgement and verify the release. The
[admission design](memory-admission.md) distinguishes those proposed
actions from the current pool and pressure APIs.
