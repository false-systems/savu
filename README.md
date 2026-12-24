![Savu · Memory admission for analytical systems. False Systems research.](branding/savu.svg)

# Savu

*Memory admission for analytical systems.*

**Can a host start another query and still honour the memory promises
it has already made?**

Savu is an open-source Rust library and an independent experimental
systems research project at False Systems. It brings together engine
reservations, allocator measurements and Linux memory accounting.
A host can use Savu to reserve room before starting work, wait for
capacity or refuse a request.

Apache DataFusion and Arrow are the first integration. Ahti is the
first experimental host. The crate depends directly on DataFusion.
An engine-independent library is a [longer-term goal](docs/roadmap.md).

**Admission is experimental.** A guarded aggregation was
[OOM-killed before its first query reservation](docs/pressure-audit.md).
Savu cannot guarantee that a process will stay within its memory limit.

## Three views of memory

![A DataFusion pool records promises, the allocator reports allocation and page statistics, and Linux accounts for the whole cgroup. The readings occur at different times.](branding/views.svg)

Consider a query that returns a batch to a slow client. The engine can
release its working reservation while the client still owns the output.
After the client drops the last buffer, the allocator may keep the pages
for reuse. Linux can continue to charge them to the cgroup.

The readings have different scopes and are taken in sequence. Adding
them would count some bytes twice. Subtracting them cannot identify
which query caused a change. The [architecture](docs/architecture.md)
explains how to interpret the difference.

## What exists today

A **memory promise** is capacity set aside for an owner. While the
promise is outstanding, another request cannot spend that capacity
under the same accounting rule. A promise can precede allocation.

| Component | What the host can use |
| --- | --- |
| [Measurements](docs/architecture.md#three-views) | Sample a DataFusion pool, count Rust allocation requests, read optional jemalloc statistics and inspect Linux cgroup v2 charges. |
| [Shared admission](docs/integration.md#shared-application-admission) | Reserve application memory from the same finite pool used by queries before running a constructor. |
| [Completion permits](docs/integration.md#reserving-room-to-finish) | Reserve work and output together so a completed query can encode its response. |
| [Pressure guard](docs/integration.md#bounded-physical-growth) | Compare proposed growth and outstanding promises with observed headroom across the cgroup hierarchy. |
| [DataFusion adapter](docs/integration.md#datafusion-reservation-growth) | Check fallible reservation growth against both the guard and the underlying pool. |
| [Ledger](docs/architecture.md#the-ledger-of-memory-promises) | Model protected budgets, reclaimable allocations and shared buffers. The host would have to carry out any reclaim decisions. |

### Rechecking admission after a permit return

A host can block until a deadline. Returning a permit wakes waiters.
Each retry reads the kernel again. The host can also offer disposable
scratch space for release. A successful release still needs a fresh
admission decision. See the [retry protocol](docs/integration.md#rechecking-admission-after-a-permit-return).

## Selected findings

These comparisons use different workloads and controls. The Ahti
experiments used dedicated builds and drivers. The policies tested
there are experimental host choices. See the [standalone DataFusion
test](docs/datafusion.md#the-same-query-at-two-revisions) for a case where
swapping two input rows changed whether a query fit a 9 MiB pool.

**A correct logical estimate can still miss the physical peak.**
For a constrained Int64 GROUP BY with COUNT, all nine admitted queries
completed within their measured work and total grants. In five of those
runs the cgroup peak exceeded the logical host budget. The experiment
used a separate, higher cgroup limit.
[Query study](docs/query-enforcement-result.md) · [Recorded attempts](docs/evidence/query-enforcement/observations.jsonl)

**Reuse changed how long a queue waited.** In heavy Ahti bursts,
crediting possible reuse and checking the query pool raised aggregate
throughput from 2.41 to 5.61 correct answers per second compared with
the original physical guard. A single query slot was faster than the
combined policy in five of six matched blocks.
[Reuse study](docs/ahti-reuse-result.md) · [Measurements](docs/evidence/ahti-reuse/report.json)

**A simple queue can win.** With ample headroom and two known query
sizes, a size-only queue delivered 4.7% more correct answers per second
than reuse-aware Savu in heavy Ahti bursts. It was faster in every
qualifying heavy pair. The mixed workload gave a less consistent result.
[Size comparison](docs/ahti-size-result.md) · [Measurements](docs/evidence/ahti-size/report.json)

**Cooperation changed the outcome under pressure.** When SQL and a
mapping worker shared one guard, both finished within the sampled
512 MiB growth budget in six of six bursts. An independent worker
crossed the budget in all three controls. Sharing delayed the worker
by several seconds. The workloads took turns. Short crossings between
samples could go unseen. The kernel limit was higher than the budget.
[Cooperative admission](docs/ahti-coop-result.md) · [Measurements](docs/evidence/ahti-coop/report.json)

**The timing of a release decision mattered.** With one SQL waiter,
reconsidering scratch release when a worker returned its permit let SQL
finish within one second in 31 of 32 busy windows, compared with 1 of 32
for a single decision. Both policies retried immediately. The file was
synthetic, CPU contention varied and the driver ran outside Ahti.
[Recheck study](docs/ahti-recheck-result.md) · [Measurements](docs/evidence/ahti-recheck/report.json)

**A small result can require substantial planning memory.** ClickBench
q0 returned a count of 99,997,497 in three runs under a 512 MiB limit
with statistics disabled. The result buffer held eight bytes. A separate
footer replay still held about 10 MB of requested allocations after the
decoder dropped. Whole-query admission remains unproved.
[Query ledger](docs/q0-ledger.md) · [Footer replay](docs/q0-metadata-result.md)

The [research index](docs/research.md) includes the allocator reuse
comparisons, negative results, earlier predictions and replay instructions.

## Formal foundations

Lean 4 models the ledger and the pressure guard separately. The ledger
proofs cover conservation, protection and reclaim order. The pressure
model accounts for outstanding grants and rollback when the parent
pool refuses growth.

A [conditional physical bound](docs/pressure-verification.md#conditional-physical-charge-bound)
also requires bounds on measurement error, unmanaged growth and limit
reductions. The host must justify those assumptions.

Rust and Lean replay shared scenarios. Rust tests also exercise real
DataFusion reservations, concurrent owners and cancellation. The
[verification guide](docs/verification.md) separates these checks from
theorems. Equivalence of the Rust implementation and the model is open.

## Current limitations

- An operator can allocate before reporting growth. Some DataFusion
  reservation paths cannot refuse a request.
- An independent process can consume headroom between samples.
  Returning a permit does not force the allocator to release pages.
- A simpler scheduler may serve a stable workload faster. The retry
  interface supplies neither FIFO ordering nor a throughput guarantee.
- Predicting the peak of an arbitrary execution plan remains open.
  The [coverage map](docs/coverage-map.md) classifies plans from their
  structure. It contains no execution measurements.

See the [failed acceptance cases](docs/reproduction.md#known-failures)
before choosing a workload or an operational memory allowance.

## Getting started

From a checkout, run the portable integration test. It executes SQL,
holds results for a client and checks that cancellation returns capacity.

```sh
cargo test --locked --test execution_contract
```

To share an application budget with DataFusion, pass the same pool
to the runtime and to Savu. This example reserves a small buffer.
The sizes are illustrative.

```rust
use datafusion_execution::{
    memory_pool::{GreedyMemoryPool, MemoryPool},
    runtime_env::RuntimeEnvBuilder,
};
use std::sync::Arc;

fn main() {
    let pool: Arc<dyn MemoryPool> = Arc::new(GreedyMemoryPool::new(8 << 20));
    let _runtime = RuntimeEnvBuilder::new()
        .with_memory_pool(Arc::clone(&pool))
        .build_arc().unwrap();
    let buffer = savu::admit(&pool, "input", 4096, || {
        Ok::<_, ()>(vec![0_u8; 4096])
    }).unwrap();
    assert_eq!(pool.reserved(), 4096);
    drop(buffer);
    assert_eq!(pool.reserved(), 0);
}
```

The [integration guide](docs/integration.md) covers dependencies,
ownership and Linux pressure checks. For a live demonstration, run
[query, refusal and recovery](docs/flight-control.md#run-the-mission)
in a dedicated cgroup.

## Research and community

- [Research index](docs/research.md) and [reproduction guide](docs/reproduction.md)
- [DataFusion and Arrow findings](docs/datafusion.md)
- [Design boundaries](docs/memory-admission.md) and [open questions](docs/roadmap.md)

Independent reproductions, counterexamples and criticism of the model
are welcome in [Savu issues](https://github.com/false-systems/savu/issues).
Include the plan, allocator, kernel, limits and observation interval.
For upstream work, start with a small case that other maintainers can
run independently of Savu.

## License

[Apache-2.0](LICENSE)
