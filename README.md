# Savu

**Experimental cooperative admission, not an OOM shield.** Savu compares how
much memory DataFusion reports, how much the allocator sees, and how much Linux
charges. A guarded query can still be OOM-killed before requesting a reservation.

It is a Rust library for programs built on DataFusion and Arrow. Its first user
is Ahti.

The next goal is memory admission: helping the host refuse or reclaim work
before it exhausts its memory budget, with local authority on every node.
[Memory admission and multi-node boundaries](docs/memory-admission.md) defines
that goal, the host's responsibilities and the required acceptance tests.
The first primitive, `admit`, shares a finite DataFusion pool with application
values. `PressureGuard` and `PressurePool` add cooperative physical-growth
admission. Reclaim and multi-node coordination remain proposed, not capabilities
or OOM guarantees of the current library.

**Memory flight control for DataFusion.** One embedded Rust crate, one shared
admission authority, three views of memory. Run the [flight-control
demonstration](docs/flight-control.md) to see real SQL succeed, an application
allocation refused before its constructor, and the same runtime recover.
The guide covers installation,
cgroup deployment, readiness reporting and the precise proof boundary.

**Experimental integration, not a general OOM boundary.** A guarded DataFusion
aggregation can still be OOM-killed before its first query reservation: some
operators allocate first and update the pool afterwards. The [adversarial
audit](docs/pressure-audit.md) includes a reproducible counterexample and explains
what a host must establish before relying on protection.
The named, ignored acceptance test
`known_failure_large_batch_ooms_before_query_reservation` preserves that failure;
it is not a passing safety test. See the [upstream assessment](docs/upstream-memory.md)
for the matching issue and capabilities of the pinned DataFusion release.
The [gap report](docs/gap-report.md) records three Linux runs per configuration,
including the failing query. [Plain-language explanation](docs/gap-explained.md).

## Three views

1. **The pool.** DataFusion's `MemoryPool` counts reservations reported by
   operators. Some reserve before growing; others build state first and update
   their reservation afterwards. It is not an interception point for every allocation.
2. **The allocator.** A counting allocator counts every byte the program asks
   for and gives back.
3. **The kernel.** Linux charges the process's cgroup for every page it uses.
   `memory.current` is that charge. When it reaches `memory.max`, the kernel
   reclaims what it can, then kills the process.

## Why they disagree

- The pool knows only what operators report. Memory built outside a
  reservation never reaches it: untracked Arrow buffers, metadata, caches,
  strings, task state.
- The allocator counts the bytes it was asked for. It keeps more than that:
  fragmentation, freed memory not yet returned to the kernel, per-thread caches.
- The kernel counts pages that were actually touched. A large allocation never
  written costs little. It also charges what neither of the others sees: page
  cache from file reads, kernel memory, socket buffers, memory that C libraries
  allocate on their own.

The gap is the warning. When the kernel's charge climbs while the pool looks
calm, the process is heading for an out-of-memory kill that DataFusion cannot
see coming.

The readings are sequential, not an atomic snapshot. The kernel charge covers
the whole cgroup, including descendant cgroups and other processes in it;
the allocator and pool views cover this process. Their difference is a signal
to investigate, not proof that a particular allocation caused it.

## Debt

`Snapshot::debt` puts one number on that gap.

- **charge**: `memory.current` minus the page cache the kernel can drop. That
  cache is `file` minus `shmem`: shared memory sits inside `file`, but the
  kernel cannot drop it without swap.
- **claimed**: the larger of the allocator's bytes in use and the pool's
  reservations. Pool reservations describe memory the allocator already counts,
  so they are not added on top.
- **debt**: charge minus claimed. **overclaim**: claimed minus charge, for
  example pages allocated but not yet touched. At most one of them is above 0.

When a view or a needed line is missing, the debt is unknown, not 0.

## Freed memory that Linux still charges

A program frees memory to its allocator, not to Linux.

- The allocator takes memory from Linux in pages and cuts them into pieces.
- When the program frees a piece, the allocator marks it free and keeps the
  page. The next request may need it, and asking Linux again is slow.
- Linux charges for pages, and it cannot see inside them. A page full of
  freed pieces costs the same as a page full of data.
- The allocator hands a page back only when the whole page is free, and
  usually only after a wait. jemalloc waits about 10 seconds by default, and
  then returns the page only when that part of its memory is next used, unless
  its background threads are on. Memory that goes quiet can stay held.
- jemalloc splits its memory into arenas, up to several per CPU it sees. Each
  arena keeps its own freed pages, so many arenas keep many times more.

A program that builds and drops large buffers quickly can therefore be charged
far more than it uses. In Ahti's probe, at one moment jemalloc had 96 MiB of
pages with live data and 1,151 MiB of pages in all, and Linux killed the
process at its 1 GiB limit.

The counting allocator cannot see this: it counts requests, not pages. Only
the allocator underneath knows, so a host can give `snapshot` a source of the
allocator's own figures (`AllocatorStats`). The debt then splits into three
parts:

- **fragmentation**: the allocator's active bytes minus its allocated bytes.
  Active pages hold live data, but not only live data: the free pieces
  between the live ones cannot be returned while the page is in use.
- **held**: its resident bytes minus its active bytes. Resident pages are all
  the pages it has. The difference is mostly freed memory not yet returned.
- **unexplained**: what is left of the charge after the claim and both parts.
  Where there is a debt, that is the debt minus both.

No part is clipped to 0. Unexplained keeps its sign: below 0, the allocator's
figures account for more than the kernel charges beyond the claim. That
happens when the views were read at different moments, or when the allocator
still counts pages the kernel has stopped charging. In Ahti's probe the
allocator held 1,055 MiB against a debt of 809 MiB.

Without a source, or when the allocator does not give a figure, a part is
unknown, not 0. So is one whose two figures come out of order.

`JemallocStats` (feature `jemalloc`) reads jemalloc's figures and the most
arenas it may run. Address space jemalloc calls "retained" has no memory
behind it and is not counted as held.

## The ledger of memory promises

The ledger says who holds memory and who loses it first when memory runs short.

- A **Protected** consumer has a floor: a budget it is promised. Its
  reservation never goes above the floor. A Protected reserve within the floor
  may cut Elastic memory to make room. Only its own release lowers what it
  holds.
- An **Elastic** consumer may be cut. Reclaim cuts the lowest priority first,
  ties broken by the lower id. The last one cut may lose only part.
- A **shared buffer** held by several consumers counts its size once.
- **Debt** is what the kernel charges that no consumer claimed. When debt
  grows, Elastic memory is cut to make room. What still does not fit is
  **overrun**.
- **Overrun is the alarm.** It rings only when nothing is left to cut: no free
  room and no Elastic memory. When room comes back, overrun moves back into
  debt.

The ledger decides. Nothing acts on its decisions yet.

## Shared application admission

`admit` reserves from the **same pool** passed to DataFusion, before calling an
application's constructor. Refusal does not call the constructor. A constructor
keeps its reservation attached to the returned `Admitted<T>` on success, or to
`AdmissionError::Build(Admitted<E>)` on failure: errors can own partial allocations.
An unwinding panic resumes with an `AdmissionPanic` payload that owns the original
payload and reservation. Capacity returns only when that owner is destroyed.
Callers catching a panic can downcast to `AdmissionPanic` and inspect the original
payload through `get()`; its original type is not the outer panic payload type.

```rust
use std::{collections::TryReserveError, sync::Arc};
use datafusion_execution::{
    memory_pool::{GreedyMemoryPool, MemoryPool},
    runtime_env::RuntimeEnvBuilder,
};
use savu::admit;

let pool: Arc<dyn MemoryPool> = Arc::new(GreedyMemoryPool::new(128 << 20));
let runtime = RuntimeEnvBuilder::new()
    .with_memory_pool(Arc::clone(&pool))
    .build_arc()?;
// Give `runtime` to the host's DataFusion SessionContext.
let buffer = admit(&pool, "application-buffer", 32 << 20, || {
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(32 << 20)?;
    bytes.resize(32 << 20, 0u8);
    Ok::<_, TryReserveError>(bytes)
})?;
assert_eq!(buffer.get().len(), 32 << 20);
// The buffer's reservation leaves less room for DataFusion operators.
drop(buffer); // Drops the value before returning its reservation.
```

The caller supplies a byte bound covering the value and peak construction
memory; Savu does not inspect arbitrary `T` or intercept its allocations. Keep
all owners covered. To share a value, use `Arc<Admitted<T>>`, not an escaping
clone of an inner `Arc<T>`. Interior mutation or detached clones can bypass the
bound. There is no mutable access, resizing or extraction API on `Admitted`.

This reuses DataFusion's finite pool policy, not the Protected/Elastic ledger.
It does not add a second counter, read kernel pressure, cut another consumer or
guarantee physical memory. Registration/error overhead and allocations outside
the pool still need headroom. **DataFusion's infallible `grow`/`resize` paths can
bypass its limit**; only cooperative fallible reservations are constrained.
Returning a reservation says nothing about pages retained by the allocator.
Unknown/infinite pool limits and sizes/limits above `isize::MAX` are refused.

### Bounded physical growth

`PressureGuard` is a separate cooperative guard for physical growth. Share one
guard (or its clones) across all cooperating callers. Before beginning an
operation, `try_reserve(bytes)` reads `memory.current` and `memory.max` at every
ancestor and uses the smallest remaining headroom. It deducts the configured
unmanaged-memory allowance and all outstanding `GrowthPermit`s under one lock.
Concurrent operations cannot each spend the same observed room.

The host supplies nonzero headroom and a maximum observation age. Missing,
malformed, stale or future observations refuse admission. An uncovered complete
hierarchy and at least one finite limit are required; a container/subtree view
with hidden ancestor limits is rejected rather than treated as unlimited.
Limits are read on each attempt, including ancestor usage from sibling cgroups.

Keep the growth permit until **all** bounded growth is materialized (including
touching pages), or the work and its unfinished owners are genuinely abandoned.
For an asynchronous operation, retain it through actual completion/cancellation,
not just submission. Errors, panic payloads and spawned work can retain unfinished
growth too. Lazy allocations, later page faults, escaping tasks and other
processes are not intercepted. An `Admitted<T>` still owns the separate logical
reservation after a fully materialized construction releases its growth permit.

Dropping a growth permit does not claim to free resident pages. The next attempt
reads the kernel again; retained memory can keep admission closed. There is no
automatic purge, eviction, queue or distributed authority.
The synchronous reader performs filesystem I/O while holding the admission lock;
no allocator or caller-supplied construction runs under that lock.

### DataFusion reservation growth

`PressurePool::new(pool, guard)` wraps the host's existing logical pool. Install
the adapter in DataFusion's runtime. Every fallible reservation growth must pass
the physical check and the underlying pool policy; logical refusal rolls back
its physical promise. Registration, fair-share policy and logical limits stay
with the underlying pool. Split reservations, shrinking and dropping keep both
accounts consistent.

```rust
use std::{sync::Arc, time::Duration};
use datafusion_execution::{
    memory_pool::{GreedyMemoryPool, MemoryPool},
    runtime_env::RuntimeEnvBuilder,
};
use savu::{PressureGuard, PressurePool};

let logical: Arc<dyn MemoryPool> = Arc::new(GreedyMemoryPool::new(448 << 20));
// Example workload policy, not universal safe defaults.
let guard = PressureGuard::new(32 << 20, Duration::from_millis(250))?;
let queries: Arc<dyn MemoryPool> =
    Arc::new(PressurePool::new(Arc::clone(&logical), guard.clone()));
let runtime = RuntimeEnvBuilder::new().with_memory_pool(queries).build_arc()?;
// Application constructors use the same `logical` pool with `admit`, and
// `guard.try_reserve(bound)` through fully materialized/touched construction.
```

DataFusion does not report when a reservation becomes resident, so the adapter
conservatively retains its physical promise until shrink/drop. Live bytes can
therefore also be counted in the kernel charge. It does not reserve an entire
query's potential peak at once. Even allocations later reported to the pool can
occur before a reservation request. Hash aggregation processes a batch before
updating its reservation; a large batch can therefore OOM before Savu can refuse.
These bursts, permanently unreserved allocations and allocator overhead all need
explicit bounds. A fixed allowance without those bounds is not a safety guarantee.

Pressure refusals preserve a typed `PressureError` inside
`DataFusionError::External`; they do not imply automatic spilling. **Infallible
DataFusion growth still bypasses refusal**, but is accounted for and restricts
subsequent fallible growth. Releases work even after the guard is poisoned;
new nonzero fallible growth refuses. This is cooperative protection, not an
unconditional OOM guarantee.

`tests/admission_query.rs` executes a real aggregation, fills its shared pool
with a touched application buffer, requires a resource-exhaustion error from
the same query, then releases the buffer and verifies the query succeeds again.
This is a fixed-budget integration test, not the design's full OOM-prevention
or multi-node acceptance test.

The same test binary has an explicit Linux pressure run: four SQL workers and
four application-allocation workers contend for a 448 MiB pool for 120 seconds
inside a dedicated 512 MiB cgroup with swap disabled. It holds a touched 384 MiB
application cache, varies additional allocations, retains partial-construction
errors, aborts live SQL tasks and drops partially consumed query streams. It
requires real physical pressure, controlled refusals, correct successful query
results, reservation recovery and no new kernel OOM events. Pool observations
are sampled, not proof that every transient state was observed. The workload
uses `CountingAllocator<System>` to report live Rust allocation estimates and
their bounds; it does not establish jemalloc retention behavior.

**Known failure:** with the default glibc allocator in `linux-dev`, this workload
was cgroup-OOM-killed despite pool samples staying within budget. Logical room
is not physical headroom: a released reservation does not return retained pages
to Linux. This is a failing pressure acceptance case, not an OOM-prevention claim.

Rebuild in `linux-dev` before running. In the Linux checkout, compile outside
the constrained cgroup, then set `TEST_BINARY` to the absolute executable path
printed by Cargo:

```sh
cargo test --locked --all-features --test admission_query --no-run
systemd-run --user --unit="savu-pressure-$(date +%s)" --wait --pipe \
  -p MemoryMax=512M -p MemorySwapMax=0 -p RuntimeMaxSec=180 \
  --setenv=SAVU_TEST_MEMORY_MAX=536870912 \
  "$TEST_BINARY" --ignored --exact \
  pressure::sustained_pressure_refuses_recovers_and_cancels --nocapture
```

This test is explicitly ignored by ordinary `cargo test`: it needs its own
cgroup and two minutes of load. The normal repository gate does not run it.
`pressure::guarded_pressure_refuses_recovers_and_cancels` runs the same pool,
cgroup limit, workers and duration with growth permits and no allocator tuning.
It uses a fixture-specific 32 MiB unmanaged allowance, a 250 ms observation-age
limit and native incremental query reservation admission. The earlier whole-query
64 MiB promise survived but failed query progress; its progress assertion is
retained. Ordinary green tests do not establish that the pressure run passes.

## What is proved, and what is only tested

The pressure-admission model now separately proves positive-grant safety,
aggregate promise accounting and interleaved rollback. Nine shared scenarios run
against Lean and the production Rust guard/adapter. See
[pressure verification](docs/pressure-verification.md) for the correspondence,
theorems and explicit assumptions. This proves neither the Rust binary nor
physical OOM prevention; the older ledger proofs below remain separate.

The rules are written twice: in Lean 4 (`spec/`) and in Rust
(`crates/savu/src/ledger.rs`). Lean proves them. The Rust copy is tested
against the same scenarios.

Proved in Lean, in `spec/Savu/Theorems.lean`:

| Theorem | Guarantee |
|---|---|
| `conservation` | After any operations, reservations plus shared plus debt never exceed the capacity. |
| `protection` | Only a Protected consumer's own release lowers its reservation. |
| `reclaim_spares_protected` | Reclaim never cuts a Protected consumer. |
| `reclaim_order` | Reclaim never cuts a consumer while an Elastic one of lower priority still holds memory. |
| `reclaim_exact` | Reclaim frees exactly what was asked, or all Elastic memory if that is less. |
| `floor_available` | If all floors plus shared plus debt fit, a Protected reserve within its floor is granted. |
| `share_join_keeps_shared`, `unshare_keeps_shared`, `unshare_last_frees_once` | A shared buffer counts once, and is freed once. |
| `step_valid` | Every operation keeps a valid ledger valid. |
| `overrun_means_exhausted` | Overrun appears only when no room and no Elastic memory are left. |
| `charge_kept`, `grow_debt_charges_exactly` | No charge the kernel reports is dropped. |
| `settle_exact`, `settle_bound` | Per-thread counters plus the global counter equal the true total, and the unflushed part is at most threshold × threads. |

`lake build` fails if any theorem rests on anything but Lean's three standard
axioms, so a `sorry` cannot slip in.

Tested in Rust, not proved:

- **The Rust ledger.** `vectors/` holds 43 scenarios, each with expected
  results worked out by hand. Lean (`lake exe savu-vectors`) and Rust
  (`cargo test`) replay them all, and both must match. After each ledger step,
  Rust also checks state validity, conservation, protection, exhaustion,
  charge changes, reclaim amount and order (including id ties), floor
  availability, shared-buffer accounting and unchanged state on refusal, over
  4000 random operation sequences too. Tests of the checker itself require it
  to reject deliberately wrong transitions while accepting correct controls.
  These checks do not establish equivalence to the Lean model.
- **Number size.** Lean counts with unbounded numbers, Rust with `u64`. A
  ledger that `Ledger::new` accepts keeps reservations plus shared plus debt
  within its `u64` capacity. Debt plus overrun can exceed `u64::MAX`, even
  though each field fits; the test checker uses `u128` for this sum. Growing
  overrun past `u64::MAX` is refused with `Refusal::Overflow`, which Lean does
  not have.
- **The counting allocator.** Lean proves the settlement scheme, not the code:
  thread-locals, atomics and thread exit are tested. So is reading while other
  threads settle: one test places a reading at every point among a few threads'
  steps, another reads while a thread allocates and frees 1 MiB in a loop.
- **The cgroup reader and the debt.** Unit tests on sample text, and on Linux a
  test that reads the process's real cgroup. The sample mount tables cover the
  whole hierarchy at `/sys/fs/cgroup`, a subtree mounted over it, cgroup v2
  mounted elsewhere, cgroups outside every mount, hidden mounts and visible
  alternatives. Visibility follows mount parent ids, not mount-table line
  order; an overmount of another filesystem can hide cgroup accounting too.
- **What the allocator holds.** Unit tests on fixed figures, missing ones
  included. `tests/jemalloc.rs` installs `CountingAllocator<Jemalloc>` in a
  separate process, allocates and touches 32 MiB, checks the allocator's
  figures rise and fall with the allocation and free, and reads a snapshot
  with a real DataFusion pool. On Linux with the `linux` feature it also
  requires the real cgroup view and a known debt. It does not establish that
  jemalloc's resident estimate equals the kernel charge, or prevent OOM.

## Use

Savu needs the same `datafusion-execution` major version as the host: an
`Arc<dyn MemoryPool>` from another version is a different trait. Savu uses
55.2.

```toml
[dependencies]
savu = { git = "https://github.com/false-systems/savu", rev = "<commit>", features = ["linux"] }
```

The host installs the allocator. It wraps any allocator, so jemalloc can stay:

```rust
#[global_allocator]
static ALLOCATOR: savu::CountingAllocator = savu::CountingAllocator::new(std::alloc::System);
```

Then it takes snapshots of its pool:

```rust
let snap = savu::snapshot(&pool, None); // pool: Arc<dyn MemoryPool>
println!("{snap}");
if let Some(debt) = snap.debt() {
    // debt.debt: bytes Linux charges that neither the allocator nor the pool claims
}
```

A host whose global allocator is jemalloc adds the `jemalloc` feature and
passes the reader. Cargo lets only one crate link jemalloc, so Savu must use
the host's `tikv-jemalloc-ctl` version (0.7). In a host on another allocator
the feature would link an idle jemalloc and report that it holds nothing: do
not use it there.

```rust
let snap = savu::snapshot(&pool, Some(&savu::JemallocStats));
if let Some(debt) = snap.debt() {
    // debt.fragmentation, debt.held_by_allocator: Option<u64>
    // debt.unexplained: Option<i64>, below 0 when the allocator accounts for
    // more than the debt
}
```

The line then ends with the three parts:

```text
... | debt 809 MiB: fragmentation 81 MiB, held 1055 MiB, unexplained -327 MiB, up to 32 arenas
```

Another allocator needs only an `AllocatorStats` of its own.

`crates/savu/examples/watch.rs` prints one line per second. In a 1 GiB cgroup
on Linux:

```text
pool 24 MiB of 256 MiB | allocator 36 MiB ±64.0 KiB | kernel 37 MiB, file 0 B, shmem 0 B, stalled 0.00% some, 0.00% full (10 s) | debt 685.0 KiB
```

Figures of 1 MiB and more print as whole MiB, rounded to the nearest, and
never in a larger unit. The fields of `Snapshot` and `Debt` hold exact bytes.

The allocator figure is bytes allocated minus bytes freed, loaded from one
counter at one moment. Each thread settles its own counts into that counter
past 64 KiB, and when it ends, so the figure is off by less than 64 KiB per
thread still holding bytes. The ± shows that bound.

## What Savu does not do yet

- `admit` can refuse application construction through a shared finite pool;
  the ledger still only decides who would be cut. Nothing executes those cuts
  or automatically cancels a query.
- No eBPF.
- Snapshots and the ledger are not connected. Nothing turns a snapshot's debt
  into `grow_debt` or `shrink_debt`, and nothing reads `memory.max` as the
  ledger's capacity. The host decides both.
- The ledger's consumers are fixed when it is built. There is no register or
  unregister.
- A Protected consumer cannot burst above its floor. A burst needs a separate
  Elastic consumer.
- The kernel's view needs Linux with cgroup v2. cgroup v1 is not read.
  Pressure is read only when the kernel has pressure stall information turned
  on.
- The cgroup is found through `/proc/self/mountinfo`, so a subtree mounted at
  `/sys/fs/cgroup` works. A process in a cgroup namespace that kept the host's
  cgroup2 mount gets no kernel view: from inside the namespace, the directories
  between that mount and its own cgroup have no visible names. Mounting cgroup2
  inside the namespace fixes it.

## Layout

- `spec/`: the Lean 4 model, the proofs, and the Lean replayer of the vectors.
- `crates/savu/`: the Rust library.
- `vectors/`: shared scenarios, one file per promise.

## Checks

`sykli run` runs them all: Lean build and proofs, Lean replay of the vectors,
`cargo fmt`, `cargo clippy` and `cargo test`. The Linux-only code is built and
tested in a Linux machine with `cargo test --features linux`.

## License

Apache-2.0.
