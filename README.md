# Savu

**Can we afford to start this request while keeping the memory promises
we've already made?** Savu is an embedded Rust library that helps a host
answer that question before it admits new work.

Today Savu targets DataFusion and Arrow. Ahti is its first host. Savu
compares what DataFusion reserves, what the allocator sees and what Linux
charges. **Admission is experimental.** An operator can allocate before
requesting a reservation, so a guarded query can still be OOM-killed.

## Where Savu is headed

The goal is a memory admission library that other execution engines can
embed. A database running a query and a storage worker starting compaction
could use the same accounting rules. Each host would decide whether to
queue, retry or refuse work when memory is tight.

The proposed design separates three responsibilities.

| Layer | Responsibility |
|---|---|
| Engine integrations | Translate engine operations into requests to reserve, grow and release memory. DataFusion is the first integration. |
| Savu core | Track outstanding promises in the ledger and decide whether a new request fits the budget. |
| Memory measurements | Report physical headroom and allocator usage from sources such as Linux cgroups and jemalloc. |

The current crate depends directly on DataFusion. The goal is for the
core to depend on neither DataFusion nor Ahti, so a new engine can supply
its own integration without changing the ledger.

## When another worker consumes memory

In the [size-only queue comparison](docs/ahti-size-result.md), a queue
using only query sizes returned every correct answer and ran 4.7% faster
than reuse-aware Savu on heavy queries. Neither queue crossed the
512 MiB experimental growth budget in the samples.

The [background pressure experiment](docs/ahti-pressure-result.md) kept
query sizes fixed and added a second memory user in Ahti's cgroup. With
256 MiB already held, each guard admitted just one query per burst and
stayed within budget. The size-only queue crossed the budget in all three
bursts. When the worker began allocating 384 MiB during execution, every
policy crossed the budget. A guard can defer the next query, but it
cannot stop an independent worker from allocating.

When [both workers used the same guard](docs/ahti-coop-result.md),
all six cooperative bursts finished within the sampled growth budget.
The independent worker crossed it in all three controls. Even with
priority, the worker waited 3.8–7.5 seconds after the last SQL permit
returned before Savu observed enough room for its 384 MiB request.

[Splitting 384 MiB into three 128 MiB allocations](docs/ahti-chunks-result.md)
let SQL collection overlap the first allocation in all four simultaneous
starts. When the worker arrived one second later, the two sides took
turns. Smaller grants shortened the time to finish both workloads in
all eight matched pairs, but increased the longest SQL queue wait.

In the [fairness experiment](docs/ahti-fairness-result.md), alternating
turns kept either side from being passed over twice in a row when both
were waiting. Oldest-first shortened the longest SQL wait in 13 of 18
comparisons with independent retries. Median worker completion rose
from 2.05 to 4.47 seconds. Both sides finished all 54 bursts within
the sampled growth budget.

Under [five minutes of continuous demand per policy](docs/ahti-sustained-result.md),
both queues completed work in every 30-second interval. The longest
gap was 5.04 seconds. In each trial, all remaining work finished
within 1.62 seconds after arrivals stopped. File-cache charge fell
sharply during the alternating run, giving the guard extra headroom
and limiting what we can conclude about relative throughput.

In [16 trials varying when file cache was released](docs/ahti-cache-result.md),
both policies held SQL and worker permits together over 96% of the
time with extra headroom. At about 512 MiB available, alternating
shortened the longest SQL wait on every store. Per 30 seconds it
averaged 17 more SQL answers and 17 fewer worker chunks than retry.

During [16 live file refills](docs/ahti-refill-result.md), Savu
deferred the first reservation attempt after every completed refill.
All 32 operations active at refill start finished successfully.
When a file release found one side waiting for a permit, the two
queues held permits together within 81 ms in all nine cases.

When [independent refills grew from 384 to 832 MiB](docs/ahti-margin-result.md),
the service crossed its fixed experimental ceiling in three of four
512 MiB refills and every larger refill. Savu had already deferred
SQL at each first crossing. The independent writer could keep
allocating without a permit.

When [the writer requested 64 MiB permits](docs/ahti-writer-result.md)
and held them until truncation, no sample crossed the same ceiling.
Only 4 of 32 refills reached their target. Linux charged the written
pages while Savu still counted the outstanding promises. Both queues
resumed within 188 ms of every truncation.

[Returning each permit after the append and two matching charge readings](docs/ahti-materialized-result.md)
raised full refills from 4 to 22 out of 32. One refill exceeded the
961.25 MiB ceiling by 112 KiB. The first high reading came while the
writer still held the permit for that chunk.

In [128 refills with four allowances](docs/ahti-allowance-result.md),
no sample crossed that ceiling, including the fresh control. Charge
grew by up to 512 KiB beyond a 64 MiB write when no other queue held
a permit. Alternating turns finished 52 of 64 refills versus 32 with
retry. In 13 quiet endings, the mapping worker yielded while SQL was
refused with enough space for a mapping.

We tested [one extra mapping while SQL waited](docs/ahti-backfill-result.md)
in 144 refills on two fresh Ahti stores. Requiring at least 750 ms
before the file was due for truncation reduced quiet endings from
41 to 31 per 48 refills. All 16 extra mappings finished in time.
With an immediate attempt, 4 of 22 ran past truncation. No sample
exceeded the 961.25 MiB ceiling.

In [240 refills varying mapping size and background memory](docs/ahti-sizing-result.md),
64 MiB mappings throughout the main comparison let SQL complete
35% more requests while the worker mapped 37% fewer bytes than at
128 MiB. Sizing only the extra job adaptively reduced quiet endings
from 27 to 15 per 48 refills. Its total mapped bytes changed by
less than 1%. A separate check caught a 128 MiB job running past
truncation despite starting with 826 ms left.

In [144 refills testing how long to wait](docs/ahti-patience-result.md),
the 600 ms policy completed 2.5% more mapped bytes and 4.9% more
SQL requests than immediate sizing. The effect on SQL tail latency
remains uncertain. Across both waiting policies, the worker finished
a 128 MiB mapping in 14 of 15 cases starting with 96 to just under
128 MiB available, compared with 3 of 35 starting below 96 MiB.

On [two fresh stores testing the 96 MiB cutoff](docs/ahti-selective-result.md),
waiting selectively cut total time to extra requests by 74% versus
fixed waiting. Its throughput lead disappeared when we omitted the
last block. In all 38 cases starting with 64 to just under 96 MiB
available, SQL stayed blocked until file truncation. Starting the
worker earlier often left more idle time after it finished.

[Replaying the same SQL stalls across four studies](docs/ahti-headroom-result.md)
showed that timing matters. In all 204 cases with 64 to below 96 MiB
available at the first qualifying turn in the final two seconds, Savu
granted SQL while the truncate command was still running. After Ahti
occupied a SQL slot, the next sample still showed a median 320 MiB of
scratch charge. Looking earlier in the same refills revealed 34 cases
that started in that memory band and recovered before truncation.

In a [live test of progressive scratch release](docs/ahti-progressive-result.md),
the writer scheduled 128 MiB of disposable scratch for release one
second early. A new SQL request started and finished in that final
second in 31 of 48 refills, up from 8 of 48 with the full file held.
The early-release group faced more CPU contention and completed
fewer SQL requests overall. It was already behind before the first
scheduled release.

In the [comparison of fixed and demand-based releases](docs/ahti-deficit-result.md),
all three policies finished SQL early in the 14 matched positions
where each saw a fresh shortage within the 128 MiB cap. Rounding
to pages discarded 49% less scratch than fixed release there.
Across all refills, fixed release finished 28/48 early versus 22/48
for pages. No three-policy block met the CPU matching criteria.

In the [single-waiter test](docs/ahti-recheck-result.md), a worker
held a permit when SQL first asked for memory. Reconsidering scratch
release when that permit returned let SQL finish within one second
in 31 of 32 windows, compared with 1 of 32 for a one-time decision.
Both policies retried SQL immediately. All 57 positive trims across
busy and idle windows received a grant on the next try, with or
without 256 KiB of padding. CPU contention varied across windows.

## Ahti experiments

The [local Ahti experiment](docs/ahti-local-result.md) measures
overlapping SQL, gRPC appends and paused HTTP readers on a real server.
The [launcher](experiments/ahti-local/README.md) runs it on loopback.
The [plain Ahti comparison](docs/ahti-compare-result.md) repeats those
workloads with and without Savu and measures both servers from Linux.
The [sampler-off experiment](docs/ahti-counter-result.md) keeps the
allocation counter and collection probes active to isolate the extra
cost of periodic sampling and trace output.
The [release comparison](docs/ahti-release-result.md) measures the
allocation counter alone, then adds collection probes and sampling.
The [sampling interval study](docs/ahti-interval-result.md) compares
CPU time and peak coverage for waits from 5 to 100 ms.
The [adaptive sampler study](docs/ahti-adaptive-result.md) tests
admission wakeups, burst traffic, idle gaps and retained responses.
The [plain Ahti scale test](docs/ahti-scale-result.md) follows four
writers through 100 million records and measures how reads behave
during write stalls.
The [memory recovery test](docs/ahti-creep-result.md) follows jemalloc
and Linux after repeated query refusals at a fixed one million rows.
The [paired query test](docs/ahti-delay-result.md) measures how a
0–15 second wait changes memory growth and the second query's peak.
The [Ahti admission experiment](docs/ahti-admit-result.md) compares
Savu's live headroom checks with immediate dispatch and a fixed wait.
The [four-client queue study](docs/ahti-queue-result.md) compares
verified answers per second, waiting time and memory growth under
immediate dispatch, fixed concurrency and Savu admission.
The [reuse experiment](docs/ahti-reuse-result.md) tests whether
jemalloc and query-pool measurements can shorten the queue for
heavy and mixed workloads.

## Admission and query memory

Today `admit` shares a finite DataFusion pool with application values.
`PressureGuard` and `PressurePool` add cooperative admission for physical
growth. [Memory admission and multi-node boundaries](docs/memory-admission.md)
describes the host's responsibilities and the acceptance tests for proposed
features such as reclaim and multi-node coordination.

[What would make a query safe to admit?](docs/query-memory-roadmap.md)
follows one query that exceeded its grant despite an accurate pool forecast.
It lays out the next tests for input ownership, engine growth and delivery.
The [ownership results](docs/query-ownership-result.md) show how spare batch
capacity affected memory and why sorted keys still broke two v2 forecasts.
The [group arrival study](docs/query-growth-result.md) measures the two
output buffers separately. One more distinct key in the first batch saved
6,217,728 bytes in the last batch, with identical per-key frequencies.
The [replacement study](docs/query-overlap-result.md) tracks which buffers
coexist when a hash table doubles. A duplicate lookup at full capacity
triggered growth even with a guaranteed limit on distinct keys.
The [admission experiment](docs/query-enforcement-result.md) reserves the
corrected estimate before constructing input. Both one-byte shortfalls
stopped before construction, and all nine admitted queries completed.
The [shared host experiment](docs/query-handoff-result.md) kept a client
response live while two threads competed for one grant. All four races
admitted one contender. Linux charges exceeded the logical budget by up to
40,770,544 bytes.
The [thread placement study](docs/query-retention-result.md) measured
current charges after release. Switching from the main thread to workers
added 20.5–40.2 MB to the peak compared with using fresh workers throughout.
In the [one-arena experiment](docs/query-arenas-result.md), restricting
glibc to one arena reduced the peak by about 38 MB in both large runs
that switched from the main thread to workers. Every measured Linux peak
still exceeded the logical budget.
The [parallel SQL experiment](docs/query-parallel-result.md) ran two
admitted queries at once. The default allocator delivered about 1.61
times the serial throughput. One arena cut concurrent throughput by
13.8–15.5% for a median peak saving of about 1.0–2.3 MB.
The [sustained study](docs/query-sustained-result.md) kept both workers
alive for 128 pairs. All 16 first pairs fit their host budgets. Linux
charges later crossed the budget in five default-allocator runs.
The [three-pass repeat](docs/query-sustained-repeat-result.md) reduced
each query to 384 batches. The third pass caught the only budget
crossing in 24 runs. With the default allocator, the first small pair
after a burst left about 23 MB more resident on all three passes.
The [burst-position study](docs/query-burst-position-result.md) moved
that switch to pairs 81, 97 and 113. With default glibc, memory jumped
at 11 of 12 switches and at none of 36 control readings. Tracked live
Rust bytes stayed unchanged at the switch.
The [burst-length study](docs/query-burst-length-result.md) found that
one large pair was enough. The next small pair left 21.95–22.66 MB
more resident on all four default passes.
The [single-worker study](docs/query-single-worker-result.md) kept
one query small. One large query on either worker left about 23 MB
extra through the final eight pairs in all eight mixed default runs.
The [release-order study](docs/query-release-order-result.md) found
two-step rises in seven of eight default runs with the large reply
released first and six of eight with the small reply released first.
The [three-size repeat](docs/query-release-repeat-result.md) found
distinct peak ranges before either reply dropped at all three sizes
under default glibc. The median extra memory in the final window rose
from 23.82 MB at 447 batches to 41.95 MB at 448.
The [execution traces](docs/query-execution-phases-result.md) place the
first persistent peak gap at batch 224 of the large query in both sizes.
By then the small worker had released its work and still held its reply.
[Holding the small worker's work](docs/query-work-hold-result.md)
through batch 224 removed the persistent gap at 447 batches and
moved it to the last batch at 448. Peak memory did not consistently fall.
The [two- and four-worker forecasts](docs/query-wave-result.md) tracked
extra live Rust bytes closely but missed Linux charge changes. In a
separate test, a fresh reading plus the expected table growth predicted
the next charge within 1 MiB in all 72 services with coordinated peers.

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

### Reserving room to finish

When a result must stay live while the host encodes a response, use
`admit_with_completion(pool, name, work_bytes, completion_bytes, build)`.
One pool request covers both stages before `build` runs. On success it
returns the admitted work and a single-use `CompletionPermit`. Call
`permit.build(encode)` to construct the response without asking for more
capacity. An independent response keeps just its own grant after the work
is dropped. A response sharing work buffers must keep their owner alive too.
Dropping an unused permit returns its share.

The host must bound peak memory for both stages and decide when to retry a
refused request. Reserving output early can reduce query concurrency. It
removes the need to wait for another pool grant during bounded encoding.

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

### Rechecking admission after a permit return

`PressureGuard::reserve_until(bytes, deadline, policy, release)` is an
opt-in blocking alternative to `try_reserve`. All clones share the
same pending count. Dropping a positive permit or shrinking a
`PressurePool` reservation wakes waiting calls. A fallback timer also
catches changes in Linux charge that happen without a permit return.

1. Try to reserve against a fresh cgroup reading. A fitting request
   returns a normal `GrowthPermit`, even if other promises are live.
2. On insufficient room, wait while promises remain. On the first
   refusal with zero pending promises, consider one scratch release.
   Round the shortage and optional padding up to the host's release
   unit. Skip the callback if the shortage cannot fit within the
   aligned cap or too little time remains.
3. Run the host callback outside the admission lock. Recheck the
   kernel immediately after it succeeds. Only a fresh grant permits
   growth. If charge remains high, keep retrying until the deadline.
   Observation and callback errors propagate to the host.

Use a blocking thread that can wait without holding up permit
returns. The deadline bounds admissions. It cannot interrupt filesystem
I/O or a host callback. There is no FIFO ordering. Each waiter can
request its own release, so give it exclusive ownership of the
disposable range. Scratch can be lost even if admission later fails.
Set `max_release` to zero to wait without releasing scratch.

The [Linux example](crates/savu/examples/recheck.rs) gives a worker
an outstanding promise and creates private, disposable memory in
8 MiB blocks. Try it on a Linux host with cgroup v2 and a systemd
user manager.

```sh
cargo build --example recheck --features linux
systemd-run --user --wait --pipe --collect -p MemoryMax=512M \
  -p MemorySwapMax=0 "$PWD/target/debug/examples/recheck"
```

The [single-waiter study](docs/ahti-recheck-result.md) motivated this
API. The study used an external driver. Ahti must opt in and choose
its own release policy before this applies to its query path. The
Rust retry loop leaves the ledger and the pressure grant rule
unchanged. Its wakeups, callback and timing are tested in Rust and
fall outside the Lean proofs.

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

`cargo test --test execution_contract` runs a file-backed SQL query in a
standalone process. The [test host](crates/savu/tests/execution_contract.rs)
generates a CSV with 65,536 distinct Int64 keys and runs a single-partition
GROUP BY with COUNT and spilling disabled. It reserves 16 MiB from a 24 MiB
host pool before planning. DataFusion's own finite pool operates inside that
grant. The host keeps the grant through the last Arrow batch and separately
admits a 1 MiB binary response before encoding it.

The test deliberately bypasses admission and detaches Arrow results to check
that both failures are visible. It then holds a response clone under 8 MiB
of background reservations. Dropping the last clone lets the next query run.
Encoding has to wait until the background reservation is released.

The same test then runs [two concurrent sessions](crates/savu/tests/execution_contract/concurrent.rs)
against a 32 MiB host pool. A slow client holds 1 MiB, so only one query
can start. Releasing the response lets the other retry. The test pauses
both CSV streams just before end-of-input, cancels one task with live
aggregate state and checks that its permit survives unregistration.
The other session keeps its reservation.

The control reuses the cancelled session and exposes a progress problem.
Two completed results hold 16 MiB each, leaving neither encoder its 1 MiB.
The test drops one result, encodes the other and replays the discarded
read-only query against the unchanged CSV. It validates every key and count
in both responses and checks that both pools and the host return to zero.

With `admit_with_completion`, the same 32 MiB admits one 17 MiB request.
The test fills the remaining 15 MiB and verifies the first encoder still
finishes. Once the background reservation is released, it retries the
waiting request while the first client holds its 1 MiB reply. At 34 MiB
both requests execute concurrently. Each case checks exactly one CSV scan
per query, two correct responses and zero outstanding reservations at the
end. A separate cancellation checks that both grants return.

The printed intervals are whole-process allocator growth in bytes, including
counter uncertainty at both readings. Only the serial run checks these
intervals. The concurrent run checks ownership and reservations. The budgets
are test inputs. Neither run establishes a continuous allocation bound or
physical OOM protection.

`savu-predict` [forecasts memory before seeing the keys](experiments/query-predictor/README.md)
for one Int64 GROUP BY plan. The [measured results](docs/query-predictor-result.md)
show why work and response grants need separate checks. In a 15,625-batch
holdout, the work peak exceeded its forecast by 2.33 MiB while the combined
grant still covered the peak. The experiment's strict policy refuses this
estimate. The measured runs are manual.

`sykli run` checks the predictor's unit tests, Lean build and proofs, Lean
replay of the vectors, `cargo fmt`, `cargo clippy` and `cargo test`. The Linux-only
code is built and tested on Linux with `cargo test --features linux`.

## License

Apache-2.0.
