# Savu flight control

Status: implementation in progress, stacked on the pressure-admission proofs.

## Product and deployment decision

Savu is an embedded Rust crate for DataFusion hosts, not a sidecar, allocator,
daemon or cluster scheduler. The host installs one `PressurePool` around its
finite logical pool and shares its `PressureGuard` with application admission.
No release dependency or wire protocol is added. DataFusion 55.2 and Rust 1.94
are the current integration boundary. Publication, version selection and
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

The executable example will share one guarded pool between real SQL aggregation
and a touched application buffer, report physical capacity, reject an oversized
request without invoking its constructor, then verify query results and final
ownership accounting. It will exit 4 when required kernel observations are
unavailable, preserving the reason. It must not silently fall back to an
unguarded pool. Fixture budgets are explicit, not production defaults.

Validation includes the repository gate, Linux native tests, the executable in
a dedicated cgroup, a 120-second guarded pressure run and the isolated unguarded
OOM control. New checks must reject deliberate faults. A conditional Lean
theorem will connect observed admission to actual charge only under explicit
bounds on observation error, unmanaged growth, outstanding growth and limit
contraction. It is not an unconditional Linux or Rust-binary proof.

## Boundary

Automatic eviction, cancellation policy, Protected/Elastic runtime actuation,
multi-node fencing and host-wide pressure remain outside this milestone. The
host owns these actions and any bounded retry queues. No other repository is
changed. Conservative double counting of resident reservations remains: the
DataFusion pool does not announce when promised pages become resident.
