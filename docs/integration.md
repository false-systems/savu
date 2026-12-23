# Integrating a DataFusion host

[Savu](../README.md) · [Architecture](architecture.md) · [Reproduction](reproduction.md)

Savu is an embedded library. The host owns the runtime, allocator, request
policy and lifetime of every result. The [flight control guide](flight-control.md#install-in-a-host)
gives the Git dependency and a complete guarded pool configuration.
The crate is unpublished on crates.io. Pin a reviewed revision and align
the host's DataFusion dependencies with [Savu's manifest](../crates/savu/Cargo.toml).
The experiments here used the [locked versions](../Cargo.lock).

![Host application requests and DataFusion reservations share a logical pool and pressure guard. The host asks the guard directly. The DataFusion path uses PressurePool.](../branding/integration.svg)

*One possible wiring for fallible growth. Each path must obtain the
appropriate grants before construction. The host chooses when to retry.*

## Shared application admission

Use a finite pool and pass an `Arc` to the same instance into
`RuntimeEnvBuilder` and `admit`. The [minimal example](../README.md#getting-started)
shows the logical path without a Linux requirement.

`admit` reserves the caller's byte bound before invoking the constructor.
A refusal skips the constructor. An unknown or infinite pool limit and
sizes or limits above `isize::MAX` are rejected. The caller must bound the
construction peak as well as the final value. Allow room for overhead.

| Constructor outcome | Reservation owner |
| --- | --- |
| Success | `Admitted<T>` until the value drops |
| Error | `AdmissionError::Build(Admitted<E>)` because the error can retain memory |
| Unwind | `AdmissionPanic` wrapping the original payload and reservation |

If catching an unwind, downcast the outer payload to `AdmissionPanic`
and inspect its `get()` result. To share admitted work, clone an
`Arc<Admitted<T>>`. A clone of an inner buffer can escape the owner.
Interior mutation, detached tasks and lazy faults require their own
bounds. See [ownership tests](../crates/savu/tests/admission.rs).

## Reserving room to finish

Two completed queries can occupy the entire pool and leave neither
encoder room to produce a response. Use
`admit_with_completion(pool, name, work_bytes, completion_bytes, build)`
to acquire both shares in one request. The result includes a single-use
`CompletionPermit`. Its `build` method constructs the response without
another pool request. Dropping an unused permit returns its share.

An independent response can keep just its completion grant once work
drops. A response sharing Arrow buffers must also keep their owner alive.
Reserving both shares up front can reduce concurrency. The
[concurrent SQL test](../crates/savu/tests/execution_contract/concurrent.rs)
compares both approaches with a slow client and cancellation.

## Bounded physical growth

On Linux with cgroup v2, create one `PressureGuard` with a nonzero
allowance and maximum observation age. Share clones. Separate guards
can each promise the same available room. `status()` is advisory.
`try_reserve(bytes)` performs a new check and returns a `GrowthPermit`
on success. Keep that permit through all covered growth, including page
touches and work that outlives submission or cancellation.

In the diagram's application path, obtain a growth permit before
calling `admit` on the underlying logical pool. Release it once the
growth is fully materialized or abandoned, including error owners.
The logical reservation can remain live. An alternative is to call
`admit` on the guarded adapter as in the [demonstration](flight-control.md).
That keeps the promise through reservation release. Do not accidentally
ask for the same growth twice.

The [reader](../crates/savu/src/cgroup.rs) uses mount information and
cgroup membership. A snapshot of a visible subtree can be useful even
when hidden ancestors prevent pressure admission. Missing or malformed
observations, future timestamps and excessive age cause refusal.
Pressure stall figures require kernel support. Cgroup v1 is unsupported.

## DataFusion reservation growth

Install `PressurePool::new(logical, guard.clone())` as the runtime pool.
The adapter forwards registration and delegates logical limits and
fairness to the underlying pool. Fallible growth first obtains a
provisional physical promise. If the pool refuses, that promise drops.
Splitting a reservation preserves accounting. Shrinking or dropping it
returns capacity.

Infallible growth must succeed and still counts against later requests.
New positive fallible growth fails if the guard is poisoned. Releases
remain possible. A typed `PressureError` inside `DataFusionError::External`
does not guarantee automatic spill. Some operators build state before
requesting growth. Read the [audit](pressure-audit.md) before choosing
an allowance.

## Rechecking admission after a permit return

`PressureGuard::reserve_until(bytes, deadline, policy, release)` is a
blocking option. Keep threads that return permits free to run.

1. Try against a fresh observation. A fitting request can succeed even
   with other promises outstanding.
2. On insufficient room, wait for a positive permit return, adapter
   shrink or fallback timer. Each retry samples the hierarchy again.
3. At the first eligible refusal with no pending promises, consider one
   release of host-owned disposable memory. Round the shortage and padding
   to the configured unit. Respect the cap and minimum remaining time.
4. Run the callback outside the lock. A successful callback triggers
   another check. Only a grant authorizes growth.

Set `max_release` to zero for waiting alone. Each waiter needs exclusive
ownership of any disposable range. Another caller can win the race, and
lost scratch stays lost even after a timeout. The deadline bounds admission,
not filesystem I/O or the callback. Errors propagate. There is no FIFO
guarantee. See the [Rust retry loop and tests](../crates/savu/src/pressure/recheck.rs)
and [Linux example](../crates/savu/examples/recheck.rs).

## Instrumentation

A host can install a counting allocator in its executable. For example,
to wrap the system allocator use the following declaration.

```rust
#[global_allocator]
static ALLOCATOR: savu::CountingAllocator = savu::CountingAllocator::new(std::alloc::System);
```

Call `savu::snapshot(&pool, None)` for a pool of type
`Arc<dyn MemoryPool>`. The counter settles local allocations and frees at
[the threshold](../crates/savu/src/allocator.rs) and at thread exit.
`AllocatorView::unsettled_bound()` reports the error allowance in bytes.
Use the fields for calculations. Display values are rounded.

If the process already uses jemalloc, wrap that allocator and enable the
matching `jemalloc` feature. Align the control crate with the host's version.
Use `savu::snapshot(&pool, Some(&savu::JemallocStats))` for allocator
statistics. Linking an idle jemalloc would measure the wrong allocator.
Another allocator can supply `AllocatorStats`. See [watch](../crates/savu/examples/watch.rs)
and [reading debt](architecture.md#debt).

## Ahti integration boundary

The [local Ahti build](../experiments/ahti-local/README.md) instruments a
temporary server checkout. The sampler sees its DataFusion pool and
wraps its jemalloc allocator. Later trials use a [driver and helper](../experiments/ahti-pressure/README.md)
to control dispatch and worker growth. The [single-waiter study](ahti-recheck-result.md)
motivated the retry API. Using it on a server's normal query path requires
explicit host integration and a choice of scratch policy.
