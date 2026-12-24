# Reproducing Savu results

[Savu](../README.md) · [Research index](research.md) · [Verification](verification.md)

Use the repository root unless a command changes directories. A replay
checks a recorded computation. A new measurement needs its own environment,
source revision and output directory. Keep original results and failed
attempts intact.

## Layout

- [Rust workspace](../crates/savu/) and [integration tests](../crates/savu/tests/)
- [Lean project](../spec/) and [shared vectors](../vectors/)
- [Launchers and checkers](../experiments/), [archived evidence](evidence/)
  and [research index](research.md)

## Checks

Use rustup with [the pinned Rust toolchain](../rust-toolchain.toml) and
elan with [the pinned Lean toolchain](../spec/lean-toolchain). The full
gate also needs Sykli, Python, GNU utilities, the native build dependencies
and cached packages for offline tasks. See the [contract](../sykli.json)
for exact inputs, commands and feature flags.

```sh
mkdir -p .sykli
sykli run sykli.json --json > .sykli/receipt.json &&
  sykli verify .sykli/receipt.json --contract sykli.json
```

For a narrower check run the components directly.

```sh
cargo test --locked --test execution_contract
cargo test --locked --all-features
(cd spec && lake build && lake exe savu-vectors ../vectors &&
  lake exe savu-pressure-vectors ../vectors/pressure/admission.json &&
  lake exe savu-lending-vectors ../vectors/lending/recall.json)
```

The [execution fixture](../crates/savu/tests/execution_contract.rs) runs
file-backed GROUP BY and COUNT without spilling. It checks deliberately
detached results and a slow client holding a response. The
[concurrent cases](../crates/savu/tests/execution_contract/concurrent.rs)
exercise cancellation, two encoders competing for the last capacity,
and an alternative that reserves completion space in advance. Their
assertions cover ownership and correct replies. Allocator intervals
belong to the serial comparison only.

## Follow-up experiments

The normal gate runs the [DataFusion test](../experiments/df-reservations/README.md)
against the locked release and the [footer tests](../experiments/q0-metadata/README.md)
with synthetic input. The [upstream comparison](datafusion.md#the-same-query-at-two-revisions)
and [real footer replay](q0-metadata-result.md) have separate commands.
Neither requires re-running the closed q0 schedule.

Verify their source and saved output from the repository root.

```sh
sha256sum --check docs/evidence/df-reservations/manifest.sha256
sha256sum --check docs/evidence/q0-metadata/manifest.sha256
```

The [IOx comparison](../experiments/iox-pool/README.md) has a separate
offline replay. It checks both query matrices, the solo calibrations
and the reservation control. The original hosts and build instructions
are in the [standalone study](evidence/iox-pool/README.md).

```sh
python3 -B experiments/iox-pool/replay.py
```

The [lending guide](../experiments/df-lending/README.md) covers two
three-pod comparisons and tests of the earlier callback adapter.
Replay both policy schedules and check the archived sources locally.

```sh
e=docs/evidence/df-lending
sha256sum --check "$e/manifest.sha256"
python3 -B experiments/df-lending/replay.py "$e/raw" | cmp - "$e/summary.json"
python3 -B experiments/df-lending/replay.py "$e/checked" --checked | cmp - "$e/checked.json"
```

## Replay archived results

For the single-waiter study the checker reads both stores and reproduces
the summary. On a system with Python and GNU coreutils, run

```sh
x=experiments/ahti-recheck
y=docs/evidence/ahti-recheck
sha256sum --check "$y/manifest.sha256" &&
  python3 -B "$x/replay_recheck.py" "$y" | cmp - "$y/report.json"
```

See the [study instructions](../experiments/ahti-recheck/README.md)
for controls and the figure. For the other Ahti series use the matching
`experiments/ahti-*/README.md`. A live run requires the pinned Ahti
checkout, native Linux, a systemd user manager, cgroup v2 controllers,
suitable CPU placement and cached dependencies. Check the
[initial build](../experiments/ahti-local/README.md) and
[pressure preflight](../experiments/ahti-pressure/README.md). Never use
an existing service or a store containing other work.

### Historical query enforcement inputs

The [query study](query-enforcement-result.md) froze an earlier version of
the library. Its [original instructions](../experiments/query-predictor-round2/README.md#enforcing-the-estimate)
alone can report checksum differences for `lib.rs`, `pressure.rs` and
`pressure_vectors.rs` after later admission changes. This independent
replay exports the corresponding historical files into a new directory.
It uses the original baseline substitutions and leaves all hashes intact.

```sh
(
  set -eu
  work=$(mktemp -d)
  git archive deb1f177feca04b29b2a3d7cf9002dcdaaa10709 \
    crates/savu experiments/query-predictor-round2 experiments/query-predictor \
    docs/evidence/query-enforcement docs/evidence/query-handoff \
    docs/evidence/query-execution-phases rust-toolchain.toml sykli.json sykli.lock |
    tar -x -C "$work"
  cd "$work"
  d=experiments/query-predictor-round2
  e=docs/evidence/query-enforcement
  sed -e 's@  sykli\.@  docs/evidence/query-handoff/baseline/sykli.@' \
      -e 's@  experiments/query-predictor-round2/examples/enforce/main.rs$@  docs/evidence/query-handoff/baseline/main.rs.txt@' \
      "$e/freeze.sha256" | sed -f "$d/before_phases.sed" | sha256sum --check -
  python3 -B "$d/enforce.py" check "$e/predictions.json" "$e/observations.jsonl" |
    cmp - "$e/report.json"
)
```

## Live demonstrations

Use a disposable Linux environment with cgroup v2 and a systemd user
manager. Build outside the constrained unit. The [SQL example](flight-control.md#run-the-mission)
checks query, refusal and recovery. The [retry example](../crates/savu/examples/recheck.rs)
uses private disposable blocks and a worker holding a permit.

```sh
cargo build --locked --features linux --example recheck --example flight_control
target=$(cargo metadata --no-deps --format-version 1 | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')
systemd-run --user --wait --pipe --collect -p MemoryMax=512M \
  -p MemorySwapMax=0 "$target/debug/examples/recheck"
```

The limit is a fixture setting. Guarded execution requires visibility
of the full hierarchy and a finite limit. Record unsupported environments
as such. Do not substitute an unguarded run.

## Known failures

**The ordinary gate excludes intentional OOM and sustained pressure tests.**
Read the [audit](pressure-audit.md) and [original run report](flight-control-results.md#sustained-pressure-result)
before reproducing any of them. Use a disposable guest and a dedicated
limited unit with swap disabled. Do not run these cases on a shared host.

- `tests::known_failure_large_batch_ooms_before_query_reservation` in
  [admission_boundary](../crates/savu/examples/admission_boundary.rs) requires
  a typed pressure refusal. The process was killed before it could return
  one. See the [measured failure](gap-report.md#classification-of-the-adversarial-failure).
- The [application and query pressure tests](../crates/savu/tests/admission_query.rs)
  include an unguarded control killed despite logical pool samples staying
  within budget. A conservative whole-query promise also failed to make
  query progress. A later guarded incremental run passed its bounded
  fixture. None of these observations cancels a failure in a different case.

For the sustained control, set `TEST_BINARY` to the absolute executable
printed by the build in that guest. The command intentionally selects
one ignored test. The guarded variant is
`pressure::guarded_pressure_refuses_recovers_and_cancels`.

```sh
cargo test --locked --all-features --test admission_query --no-run
systemd-run --user --unit="savu-pressure-$(date +%s)" --wait --pipe \
  -p MemoryMax=512M -p MemorySwapMax=0 -p RuntimeMaxSec=180 \
  --setenv=SAVU_TEST_MEMORY_MAX=536870912 \
  "$TEST_BINARY" --ignored --exact \
  pressure::sustained_pressure_refuses_recovers_and_cancels --nocapture
```
