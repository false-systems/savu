# Savu flight control

Status: implemented, stacked on the pressure-admission proofs. See the
[validation report](flight-control-results.md) for measured results; this is not
a published registry release.

**Audit verdict: experimental, not a general production OOM boundary.** The
[adversarial audit](pressure-audit.md) reproduced an OOM with the guard enabled:
DataFusion allocated hash-aggregation state before its first query reservation.
The successful mission below is a bounded fixture, not a coverage guarantee for
arbitrary DataFusion plans or input batches.

## Product and deployment decision

Savu is an embedded Rust crate for DataFusion hosts, not a sidecar, allocator,
daemon or cluster scheduler. The host installs one `PressurePool` around its
finite logical pool and shares its `PressureGuard` with application admission.
No release dependency or wire protocol is added. DataFusion 55.2 is the current
integration boundary; validation uses Rust 1.97.1. Publication, version selection and
deployment to an actual service are separate release actions.

This milestone makes that integration inspectable and runnable. Flight control
is the demonstration's name, not another accounting subsystem or API layer.

## Readiness contract

`PressureGuard::status` returns a fresh observation of the limiting cgroup,
outstanding physical promises, the configured unmanaged allowance and the
remaining admissible growth. It checks freshness and poison exactly as admission
does, while holding the same lock. It never reserves memory or runs host work.
Missing, incomplete, stale or future observations return the original typed
error, not zero capacity or a success-shaped partial report.

The report is advisory: another caller or the kernel can change headroom as soon
as the lock is released. Hosts must still use `try_reserve` or `PressurePool`.
An available value of zero means no positive growth fits; it is not an OOM
diagnosis. Reports do not cover the logical pool's separate fairness policy.

## Demonstration and acceptance

The executable example shares one guarded pool between real SQL aggregation
and a touched application buffer, report physical capacity, reject an oversized
request without invoking its constructor, then verify query results and final
ownership accounting. It exits 4 when required kernel observations are
unavailable, preserving the reason. It does not silently fall back to an
unguarded pool. Fixture budgets are explicit, not production defaults.

Validation includes the repository gate, Linux native tests, the executable in
a dedicated cgroup, a 120-second guarded pressure run and the isolated unguarded
OOM control. New checks must reject deliberate faults. A conditional Lean
theorem connects observed admission to actual charge only under explicit
bounds on observation error, unmanaged growth, outstanding growth and limit
contraction. It is not an unconditional Linux or Rust-binary proof.

## Boundary

Automatic eviction, cancellation policy, Protected/Elastic runtime actuation,
multi-node fencing and host-wide pressure remain outside this milestone. The
host owns these actions and any bounded retry queues. No other repository is
changed. Conservative double counting of resident reservations remains: the
DataFusion pool does not announce when promised pages become resident.

## Install in a host

Today this is a Git dependency. The package has `publish = false`: do not tell
users to `cargo add savu` from crates.io or imply that a release exists. Pin a
reviewed, validated commit rather than a moving branch:

```toml
[dependencies]
savu = { git = "https://github.com/false-systems/savu", rev = "<reviewed-commit>", features = ["linux"] }
```

Use the same DataFusion major version in the host (currently 55.2). The repository
gate uses Rust 1.97.1; the audit checked the all-feature library with Rust 1.94.0
on macOS, not native Linux runtime/MSRV coverage. Keep the host's allocator. The optional `jemalloc` feature
is only for a host already using the matching jemalloc version. The guard does
not require a counting allocator; that allocator adds diagnostic visibility.

Wire the same guarded pool into the runtime and application constructors:

```rust
use std::{sync::Arc, time::Duration};
use datafusion_execution::{
    memory_pool::{GreedyMemoryPool, MemoryPool},
    runtime_env::RuntimeEnvBuilder,
};
use savu::{PressureGuard, PressurePool};

// Illustrative fixture numbers, not universal production recommendations.
let guard = PressureGuard::new(32 << 20, Duration::from_millis(250))?;
let pool: Arc<dyn MemoryPool> = Arc::new(PressurePool::new(
    Arc::new(GreedyMemoryPool::new(128 << 20)), guard.clone(),
));
let runtime = RuntimeEnvBuilder::new()
    .with_memory_pool(Arc::clone(&pool)).build_arc()?;
let status = guard.status()?; // Advisory; never substitute this for admission.
// Use savu::admit(&pool, ...) for bounded application construction.
// Give runtime to the host's SessionContext.
```

This conservative integration retains both promises with `Admitted<T>`, including
construction errors and unwinding panic payloads. An advanced host can instead
use the underlying logical pool plus a short-lived growth permit, but must prove
that *all* covered growth is materialized or abandoned before releasing it.

## Run the mission

On Linux with cgroup v2, compile outside the constrained cgroup. `cargo build`
prints the build profile; `cargo metadata --no-deps --format-version 1` reports
the configured `target_directory`. Set `DEMO_BINARY` to its absolute
`debug/examples/flight_control` path:

```sh
cargo build --locked --example flight_control --features linux
systemd-run --user --unit="savu-flight-$(date +%s)" --wait --pipe \
  -p MemoryMax=512M -p MemorySwapMax=0 -p RuntimeMaxSec=60 \
  "$DEMO_BINARY"
```

The stderr banner is `SAVU / FLIGHT CONTROL — query · refuse · recover`.
Stdout is newline-delimited JSON: `preflight`, `cache-loaded`, `refused`,
`recovered`, `complete`. Exact bytes are retained. The wide pending counter and
age in microseconds are decimal strings to avoid truncating a `u128` in JSON
consumers. A report names the limiting ancestor, which may differ from the
process's leaf cgroup. JSON does not include invented zero-valued missing fields.

The fixture touches a 128 MiB cache, verifies two real SQL aggregations, refuses
an impossible physical promise, rejects application construction and SQL at a
full logical pool, then checks that both promise accounts settle to zero. It
proves a reproducible integration path, not production throughput. A failure
exits 1; unavailable/stale/future required telemetry exits 4. There is no
automatic downgrade to observation-only mode.

## Deploy and operate

1. Embed the crate in each execution process; deploy that process's normal
   binary or image. There is no Savu service, privileged sidecar or network port.
2. Use one shared authority for all cooperating growth within its supported
   boundary. Prefer a dedicated cgroup and a finite operational pool. Independent
   guards must not each promise the same physical room.
3. Check the full cgroup hierarchy is readable. Hidden ancestors, subtree-only
   mounts or a private cgroup namespace may make ordinary containers unsuitable.
   A successful leaf snapshot does not establish enforcement readiness. Validate
   `status()` from the deployed process; do not weaken hierarchy checks or add
   broad privileges to make it green. Kubernetes manifests are not supplied as a
   claim of support without that environment's acceptance test.
4. Establish bounds on growth before reservation calls, permanently unreserved
   allocations, growth during observation and allocator overhead for each supported
   workload. Hash aggregation and some sort transformations allocate before
   updating their reservation. Merely lowering a row-count batch setting does not
   bound bytes, table resizing or temporary copies. Until these bounds and their
   enforcement exist, do not treat the adapter as a production OOM boundary.
   Set allowance, logical capacity and age explicitly; an age limit alone does
   not bound how many bytes can arrive.
5. Run bounded canary traffic. Collect refusal reasons, correct query results,
   latency, throughput, `memory.current`, `memory.peak` and OOM event deltas.
   Status reads perform synchronous I/O under the guard lock; do not poll per
   row. No sampling-frequency or throughput guarantee is claimed here.
6. On pressure, let the host spill, cancel or refuse within bounded deadlines.
   `PressureError` inside `DataFusionError::External` does not automatically
   trigger DataFusion's resource-exhaustion spilling path. Never retry in an
   unbounded loop or fund new grants from a cancellation request alone.
7. Roll back by draining and redeploying the prior validated host build. Removing
   enforcement while admitting the same load restores the original OOM exposure;
   throttle admission rather than silently bypassing a failed guard.

## Community story and release boundary

“Memory flight control for DataFusion: observe the hull, account for every
promise, refuse an unsafe launch.” The futuristic element is an executable
contract: Lean proofs, shared Rust/Lean scenarios, and a real Linux negative
control beside a surviving guarded workload. The demo's mission-style banner
does not leak into library error messages or replace precise diagnostics.

Before a registry release: review and land the stacked PRs with exact-commit
proof, validate the advertised minimum Rust version and crate packaging, choose
a version, and explicitly authorize publication. No version, tag, merge,
publication, community announcement or production deployment occurs here.
