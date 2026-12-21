# Memory admission and multi-node boundaries

Status: design with cooperative fixed-budget and bounded-growth primitives. `admit` and
`Admitted<T>` implement reserve-before-construction and owned reservation
lifetime using the host's DataFusion pool. `PressureGuard` checks fresh complete
cgroup headroom and accounts for concurrent growth promises. `PressurePool`
adapts DataFusion's native reservation growth. Acknowledged reclaim and the
distributed contract below remain unimplemented.
The existing abstract ledger rules and proofs are unchanged.

## Goal

Help a DataFusion host turn memory overload into bounded waiting, spilling or a
controlled refusal, rather than an out-of-memory kill of the service. Savu is a
local budget authority before significant allocations, with kernel observations
alongside it. It is not a replacement allocator or a cluster scheduler.

The first useful result is one real host workload that previously exhausted its
memory limit now completes or fails cleanly, while the service remains usable.
Multi-node callers must fit the contract from the start; cluster coordination
must not be required for a node to protect its own budget.

This is not an unconditional promise to prevent OOM. That would require control
over every source of memory growth, effective ancestor limits, competing
processes and host-wide pressure. The initial supported boundary should be one
host process in a dedicated cgroup, with bounded unmanaged memory and an
explicit operational budget. Shared cgroups require coordinated accounting;
independent authorities must not each promise the entire shared capacity.

## What exists and what is missing

Today Savu reads DataFusion reservations, counted allocations and Linux cgroup
usage. Its deterministic ledger assigns Protected and Elastic reservations,
counts shared buffers once, orders cuts and records debt and overrun.

`admit` shares a finite pool with DataFusion, refuses before running a factory
and keeps the reservation with its returned value, construction error, or
unwinding panic payload until that owner is destroyed. It trusts the host's declared
allocation bound and ownership discipline. Infallible DataFusion growth and
unmanaged allocations can bypass that pool. It neither samples the kernel nor
uses the Protected/Elastic ledger for admission.

`PressureGuard` uses the tightest finite ancestor headroom, a host-supplied
unmanaged allowance and live growth permits. Missing/stale observations and
hidden ancestors refuse admission. Callers must retain each permit until its
bounded growth is fully materialized or abandoned, including async work and
escaping error/panic owners. It cannot infer this from a DataFusion reservation.
A conservative whole-query integration survived the reproduced pressure but failed
query progress. `PressurePool` instead checks individual fallible reservation
growth, retaining each promise until shrink/drop because DataFusion does not
report materialization. It forwards registration and the existing logical pool
policy, rolls back failed growth and accounts for infallible growth without
violating DataFusion's requirement that it succeed. Typed pressure errors are
not an automatic spill mechanism. Neither primitive purges retained pages or
promises that logical release restores physical room.

A host can opt into [blocking rechecks](../README.md#rechecking-admission-after-a-permit-return)
with `PressureGuard::reserve_until`. When growth promises return, the
guard retries admission. A host may supply a one-shot callback to
discard its own scratch on a refusal with zero pending promises.
Savu reads the cgroup again before granting any growth. The host
still owns cancellation, queue bounds and the disposable range.

The ledger has no actuator. A cut changes a reservation number, not a buffer.
Snapshots do not drive the ledger. Consumer membership is fixed. There is no
reclaim actuator or distributed protocol.
Lean proves the abstract ledger's rules and, separately, the pressure model's
positive-grant safety, aggregate accounting and rollback. Shared scenarios test
agreement with Rust, not implementation equivalence. See
[pressure verification](pressure-verification.md). Physical reclamation and
survival under memory pressure are not proved.

The real Linux experiments on 2026-11-19 motivate two requirements:

- A process reached its 512 MiB cgroup limit with zero DataFusion reservations
  and little snapshot debt. Its live allocations were counted by the allocator,
  but were not constrained by the pool. Low debt is not low OOM risk.
- After freeing a touched 256 MiB allocation with jemalloc decay deliberately
  disabled, kernel usage stayed around 262 MiB. Explicit purge reduced it to
  about 5 MiB. Freeing to an allocator is not necessarily returning RAM to Linux.

These were controlled experiments, not production-host or multi-node tests.

## Ownership

| Component | Owns | Does not own |
|---|---|---|
| Savu | Local accounting, atomic admission decisions, reservation ownership, pressure state and ordered reclaim requests | Query semantics, arbitrary buffer eviction, network transport or cluster placement |
| Host / execution engine | Routing controlled allocations through admission; buffer lifetimes; bounded queues; spill, eviction and cancellation; reporting completed releases | Overriding a local refusal because another node has spare RAM |
| Distributed scheduler | Placement, concurrency, bounded retry policy and task-attempt lifecycle | Promising local memory from an old capacity advertisement |
| Allocator and Linux | Allocating/reclaiming pages and enforcing kernel limits | Honouring Savu's logical reservation numbers |

Savu remains an embeddable library. These boundaries introduce no daemon,
database, transport, repository dependency or change to another component's
wire contract. Concrete host and scheduler integration needs its own review.

## Local admission contract

The following are required semantics, not final Rust type or method names.

1. **Reserve before allocating.** The host requests a bounded amount for an
   identified consumer and receives an owned grant or a refusal. A grant covers
   both allocated bytes and its still-unused entitlement. Growing a buffer
   requires additional admission before growth; a failed allocation returns its
   unused grant. Concurrent requests cannot spend the same remaining budget.
2. **Cover the host, not just DataFusion.** Integrate with DataFusion's existing
   pool rather than creating an unrelated second allowance. Also cover large
   input/output buffers, caches and exchange queues. Temporary coexistence of
   old/new buffers during resize, decoding and copying needs budget too.
   Small unmanaged allocations must have an explicit bounded allowance, not an
   assumption that the counting allocator enforces them.
3. **Refuse without hidden work.** A refusal grants no memory and reports why:
   insufficient budget, pressure, unavailable measurements or an invalid/stale
   owner. Whether to wait, spill or fail belongs to the host. Any wait queue must
   be bounded and cancellable; spill itself needs bounded working memory.
4. **Keep ownership until release.** Lifetime tracking must prevent double
   release, leaking grants on errors and releasing while buffers remain usable.
   A reservation transfer changes ownership without creating capacity. Shared
   buffers count once within an authority and release only after the last real
   holder drops them. Unused grants can be returned without a physical free.
5. **Do not block inside the global allocator.** Admission belongs at fallible,
   bounded application/operator boundaries, before allocations. The counting
   allocator remains an observer; turning its hook into a blocking controller
   risks recursion and deadlock and cannot supply application-level recovery.

## Budget, pressure and unknown data

Use an explicit operational budget below the applicable kernel limits. Reserve
headroom for allocator overhead, retained pages, unmanaged work and growth while
a corrective action is in flight. Headroom and observation age limits need
measured bounds for the supported workload, not an unexplained percentage.

Admission must account for granted-but-not-yet-used memory as well as existing
commitments. A low current charge does not mean outstanding grants are free to
be granted again. Reconciliation must avoid double-counting the same buffer in
the pool, allocator and kernel views; those numbers must not simply be summed.

Use total kernel charge and remaining headroom for pressure decisions. Snapshot
debt is diagnostic: it subtracts the larger of allocator usage and pool
reservations. Ledger debt means charge not owned by its consumers. An allocation
can therefore be absent from the ledger while absent from snapshot debt too.
Blindly feeding `Snapshot::debt` into `grow_debt` is not a valid integration.
The implementation must define and test that reconciliation before enforcement.
Do not treat the page-cache subtraction used for diagnostic debt as a promise
that all those pages can be reclaimed immediately.

Check the limiting cgroup hierarchy, not just the leaf's `memory.max`; ancestor
headroom can be consumed by siblings. If that boundary cannot be established,
report incomplete coverage rather than inventing capacity. A kernel value of
`max` is not an infinite operational budget. Host-wide pressure remains outside
a guarantee made solely from local cgroup observations.

Missing or stale required observations stop new controlled grants/growth in
enforcement mode; they do not become zero usage or unlimited capacity. Releases
and bounded recovery must remain possible. Read-only observation can still work
with partial coverage but must not claim enforcement. A lowered limit or loss of
headroom stops admission and initiates recovery; existing live memory cannot be
retroactively made to fit by editing the ledger.

## Reclaim is a request, then a result

Under pressure, first stop admitting more work. Request cuts from Elastic
consumers in the ledger's existing priority order. The host may release caches,
spill where supported or cancel eligible work. It must report actual completion
or failure, including partial progress; sending a request is not completion.

There are three distinct events:

1. A reclaim plan selects a consumer and amount.
2. The host releases ownership of the corresponding live buffers.
3. Kernel observations and conservative accounting permit new commitments.

Pending reclamation is not spendable capacity. Allocator retention can remain
charged after step 2; maintain a conservative allowance for it until reconciled.
A completed purge is also not proof that a specified number of bytes became
available: re-observe. Unchanged kernel usage does not by itself disprove a
buffer release, since concurrent work may grow.

The current ledger can cut Elastic reservations immediately, including during
a Protected reserve. A runtime adapter must not expose that new room as a grant
before the required releases complete. Planning/confirmation state, concurrency
and partial-failure semantics are a prerequisite, not already proved by the
current model. Any change to ledger rules must update Lean, Rust and vectors
together; no existing proof may be presented as covering the new runtime.

Protected reservations keep their existing promise: reclaim cannot cut them.
Do not silently make Protected work cancellable to pass a pressure test. When
Elastic work cannot release enough, refuse further admission and surface the
exhaustion. Keep bounded recovery resources available so spill/cancellation do
not depend on obtaining the budget they are trying to recover. Hysteresis and
bounded action deadlines must avoid repeated purge/cancel storms; a timeout
reports failure, never an imaginary release.

## Multi-node contract

Every execution node retains local admission authority. Capacity reports are
timestamped placement hints, not grants. A remote scheduling decision must pass
local admission when work arrives, even if a coordinator previously selected
that node. There is no cluster-wide pool whose unused bytes override a refusal.

The host must identify a query, task attempt, local authority incarnation and
request when associating distributed work with reservations. Distinct retries
or speculative attempts consume distinct budgets while both remain alive.
Within an attempt, duplicate delivery must not allocate twice or release twice;
the same request identity with different contents is an error. Old-incarnation
messages cannot mutate a restarted authority's reservations. Deduplication state
must itself be bounded without letting expired identities become valid again.

Cancellation, lease expiry and lost heartbeats revoke permission for future
work; none proves that the current worker stopped or its memory disappeared.
Do not release its live reservation until the local owner confirms release or
termination establishes that the memory owner is gone. Reconcile remaining
cgroup charges before reopening admission. Restart must not reuse old grants:
establish the surviving ownership and baseline, or quiesce the old workers.

The execution engine bounds sender, receiver and in-flight exchange buffers.
Backpressure must reach producers; retries must not create unbounded queues.
A transferred buffer can exist on both nodes simultaneously: each copy needs
local budget. Shared-buffer accounting is local, not cross-node deduplication.
Reserve bounded control/drain resources and define a cancellation path so two
nodes cannot wait forever for each other to free a fully occupied data queue.

If a node is unreachable or refuses admission, the scheduler can wait, fail or
retry elsewhere within a bounded policy. A partition does not authorize local
oversubscription. Duplicate execution and result correctness remain the engine's
responsibility; memory admission does not establish exactly-once execution.

## Delivery and acceptance

Deliver the smallest real host integration first. Define ownership and
reconciliation, implement local admission plus acknowledged reclaim, then test
two-node coordination using the same local contract. No cluster service is a
prerequisite for the first local acceptance result.

| Required case | Evidence required before claiming support |
|---|---|
| Concurrent admission and ownership | Requests at capacity cannot overgrant; allocation failure, resize, sharing and transfer preserve accounting; duplicate release cannot create room |
| Real oversized host workload | The former OOM workload now completes, waits within a bound or returns a controlled error; service remains responsive; isolated Linux cgroup records no OOM kill |
| Memory outside DataFusion | A large application buffer is admitted or refused before touching pages even when the pool and snapshot debt are small |
| Pending/failed reclaim | Delayed, partial or failed cancellation cannot fund another grant; an allocation racing a reclaim cannot exceed the budget; Protected floors remain intact |
| Allocator retention | Free without purge does not falsely restore physical headroom; reclaim success/failure is distinguished from a drop in Linux charge |
| Missing/stale data and limit changes | No new unsafe grants; releases/recovery still work; unknown remains visible; tighter ancestor limits are exercised |
| Two nodes, one under pressure | Stale capacity information cannot override refusal; exchanges remain bounded; the scheduler terminates or makes progress without a retry loop; neither node is OOM-killed |
| Loss, duplicates and restart | Late releases, duplicate requests, cancellation timeouts, partitions and old-incarnation messages cannot free or spend another attempt's capacity |

Use actual DataFusion execution and the host's buffers, plus native Linux cgroup
and allocator readings. Check correctness, throughput, latency, refusal rate
and peak memory against the same workload without enforcement; record the
tradeoff rather than hiding it. For each safety check, introduce a deliberate
violation and observe failure before relying on a passing run. Existing abstract
proofs and unit tests supplement, but do not replace, these integration results.

## Decisions still needed before implementation

- The first host paths to cover and their bounded unmanaged/recovery allowance.
- Reservation lifetime representation and the adapter to DataFusion's pool,
  including fixed ledger consumers versus task-attempt ownership.
- The reconciliation rule and pending-reclaim state model, with its invariants.
- Measured headroom, freshness, action deadlines and hysteresis for that host.
- Concrete scheduler message identities, fencing and retry/backpressure policy,
  owned and reviewed with the components that produce and consume them.

These are implementation decisions to resolve against the contracts above, not
permission to add dependencies or modify other repositories. The first milestone
is controlled overload on one node; the second demonstrates that remote work
cannot bypass it.
