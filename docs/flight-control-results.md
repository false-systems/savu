# Flight control: implementation and validation report

Date: 2026-11-19. Draft PR: [#10](https://github.com/false-systems/savu/pull/10),
stacked on the pressure proofs in #9. Validated implementation commit:
`dfd7ac672f28736d9f8d182469581c6c964d9975`. Subsequent report-only changes do not
change the native source tested below. Main has not been changed or merged.

**Later adversarial audit:** the guarded process can OOM before a query's first
reservation on a large input batch. See [pressure audit](pressure-audit.md). The
passing results here remain valid for this fixture, but are insufficient to call
the integration a general production memory-safety boundary.

## Outcome and scope

Savu now has a usable single-node DataFusion demonstration, an advisory
pressure-readiness API, deployment instructions and a conditional physical-charge
proof. It builds on the existing pressure guard and pool adapter rather than
introducing another memory authority. No release dependency was added.

The delivered scope is cooperative local memory admission. It does not implement
automatic eviction, runtime Protected/Elastic reclaim, distributed scheduling,
per-owner formal refinement or universal OOM prevention.

## Design and implementation

- `PressureGuard::status()` reports the tightest observed ancestor, observation
  age, outstanding promises, configured allowance and available physical growth.
  It uses the same locked calculation and checks as admission. It does not
  reserve anything; an earlier healthy report cannot authorize a later allocation.
- Unknown, stale and future observations remain typed errors. Infallible
  DataFusion growth remains visible in the wide promise counter. A zero available
  amount means no positive growth fits, not that telemetry is missing.
- `flight_control` is an executable example using actual DataFusion SQL and a
  touched application buffer through the same guarded pool. Its mission-style
  banner is accompanied by exact, machine-readable JSON diagnostics.
- The demo requires real logical exhaustion when testing a full logical pool.
  Self-review caught an error-source loss on this path; a failing regression was
  added before the fix. Unexpected errors now survive intact, including missing
  telemetry's exit code 4. A failed check never prints the completion event.
- Lean's `physical_charge_bounded` theorem composes accepted positive admission
  with explicit bounds on observation error, unmanaged growth and limit
  contraction. It passed the standard-axiom audit. No ledger/admission rule
  changed, so the existing shared scenarios remain the conformance cases.

## Validation

| Check | Result |
|---|---|
| Locked Sykli gate and exact-commit verification | All five tasks passed or reused valid cached proof results; 136 declared inputs |
| Native Linux ordinary suite | 77 unit tests and all ordinary integration suites passed; ignored pressure tests exercised separately |
| Native example regressions | Both passed |
| Native all-target/all-feature Clippy | Passed with warnings denied |
| Real Linux mission demo | Passed in a dedicated 512 MiB cgroup with swap disabled |
| Missing telemetry on macOS | Original explanation retained, exit code 4 |
| Wrong pending deduction | New status test failed: reported 80 instead of expected 50 |
| Freshness check bypass | New status test rejected the stale-observation acceptance |
| Lost telemetry error source | Regression failed before the fix and passed after it |
| False-success refusal checker | New example test failed under the deliberate mutation |
| Incorrect real SQL result | Demo exited 1 with `incorrect aggregate result`; no completion event |
| Already-drained cancellation stream | Pressure fixture rejected it for having no live reservation |
| Weakened physical theorem | Lean rejected allowing one extra byte beyond the allowance |
| Sustained Linux pressure | Passed for 120 seconds, including cancellation and recovery; no OOM events or kills |
| Unguarded negative control | Same rebuilt workload OOM-killed; service runtime 4.413 seconds |

Native testing rebuilt the committed Git archive in the `linux-dev` aarch64 VM,
on Linux 6.8 and Rust 1.97.1. It did not run a Mac binary on Linux. The initial
gate overlapped the demo correction and was superseded; only the final committed
run and its verified receipt count. One early negative-control attempt was
superseded while queued behind another build; the isolated rerun produced the
expected accounting assertion failure. Production code was never fault-injected.

The mission demo reported:

```text
preflight:    current=3825664, available=499490816, pending=0
cache-loaded: current=138776576, logical_reserved=134217728, pending=134217728
refused:      constructor_called=false, physical_oversize_refused=true,
              sql_logical_refused=true
recovered:    current=5070848, logical_reserved=0, pending=0
complete:     verified_queries=2, groups_per_query=64, rows_per_query=4096
```

Those are observed fixture values, not hardcoded assertions or universal memory
requirements. The cgroup readings come from Savu itself, not the launcher's
misleading memory-peak footer. Status timings are individual samples, not a
latency benchmark.

The first sustained run remained alive for 120 seconds and completed 16,320
correct queries, but failed acceptance because none of its opportunistically
started sort streams reached partial cancellation: all could legitimately be
refused while smaller aggregations continued. This is retained as a **failed**
run in `pressure-cancellation-red.log`, not counted as a pass. The fixture now
arms one genuinely partial stream, checks its live reservation, and cancels it
only after the concurrent sampler sees at least 80% of the cgroup limit charged.
It still runs the original opportunistic cancellation attempts. Worker counts,
budgets, duration, physical-pressure checks and progress/recovery assertions were
not reduced; no production policy changed to make the fixture pass.

## Sustained pressure result

Both guarded and unguarded runs used a dedicated 512 MiB cgroup, no swap,
448 MiB logical pool, a 384 MiB touched cache, four application workers and
four SQL workers. The guarded policy retained the existing 32 MiB allowance
and 250 ms maximum observation age. There was no allocator tuning.

```text
duration=120s
app_ok=3628 app_failed=863 app_refused=1 app_pressure_refused=49909
query_ok=17679 query_refused=0 query_cancelled=1 query_pressure_refused=2544
sampled_pool_peak=439066368 kernel_peak=490512384
final_kernel=86679552 final_pool=0
max_events_delta=0 oom_delta=0 oom_kill_delta=0
test result: ok. 1 passed; 0 failed
```

Every successful aggregation was checked for the correct groups and sums. The
863 application construction failures are deliberately exercised partial-buffer
errors, whose reservations remain owned until the errors are dropped. The run
also aborted live SQL tasks before/after the load, checked reservation recovery,
settled physical promises to zero and completed four final recovery queries.

The kernel peak was about **468 MiB**, below the 512 MiB limit. Completed-query
throughput was about **147 queries/second for this fixture**; there is no measured
production overhead or latency percentile. Final logical reservations were zero
while Linux still charged about 83 MiB, illustrating why logical release cannot
be treated as physical reclamation.

The unguarded run reached `memory.current=536870912` and was killed by Linux:

```text
Finished with result: oom-kill
Main processes terminated with: code=killed/status=KILL
Service runtime: 4.413s
```

Only the isolated test service was killed. This is an observed failure control,
not a successful test run or a throughput comparison against a healthy baseline.

## Deployment and release

Yes: **Savu is a Rust crate embedded in the DataFusion host**. There is no Savu
daemon, sidecar, database, privileged agent or network protocol to deploy.
Install by pinned Git revision today; `publish = false` remains unchanged.
The [deployment guide](flight-control.md) supplies the runtime wiring and a
repeatable `systemd-run` demonstration command.

A production host needs a finite operational pool, one shared authority,
readability of the complete cgroup hierarchy and measured unmanaged headroom.
Private cgroup namespaces and hidden ancestors can legitimately fail readiness.
The host owns spill, cancellation, bounded retries and recovery resources.
Conservative double counting remains because DataFusion does not announce page
materialization. Infallible growth and unreserved allocations remain bypasses.

No production host or Kubernetes deployment was performed. The later audit
checked the all-feature library with Rust 1.94.0 on macOS, not Linux/MSRV runtime
coverage. Registry packaging,
version selection, publication and landing the stacked PRs remain release work
requiring their own explicit authorization, not actions taken by this report.

## What the evidence supports

The community-facing idea is **memory flight control for DataFusion**: observe
physical pressure, account for outstanding promises, refuse before unsafe
controlled growth, and show the proof assumptions and failure controls.

The proof is conditional and model-level, not Rust-binary equivalence or a proof
that Linux cannot kill the process. No multi-node safety, automatic reclaim,
production latency percentile or universal performance improvement is claimed.
The sustained test is one bounded workload, not a general benchmark suite.

Raw logs and receipts are retained locally in `.sykli/flight-control/`, with the
current gate receipt at `.sykli/receipt.json`. Key logs are `native-final.log`,
`demo-linux.log`, `demo-macos-final.log`, `pressure.log`, the negative-control
logs, `unguarded.log`, `gate.log` and `verify.log`.
