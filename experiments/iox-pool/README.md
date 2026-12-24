# Replay the IOx per-query pool comparison

[Study and results](../../docs/evidence/iox-pool/README.md) · [Initial plan](../../docs/evidence/iox-pool/plan.md) · [Fork follow-up](../../docs/evidence/iox-pool/fork-plan.md)

The [archive](../../docs/evidence/iox-pool/) is the complete standalone
study, including its Rust hosts, dependency lock, measurements and
[third-party notices](../../docs/evidence/iox-pool/NOTICE). Keep these
files together. New runs belong in separate directories.

## Verify the saved runs

From the repository root with Python 3.10 or later, run

```sh
python3 -B experiments/iox-pool/replay.py
```

The check pins the original manifest, verifies every file it names,
compares both fork calibrations, checks the reservation-only control
and recomputes both summaries with the original checker. The recorded
outcomes of freely competing queries can vary across runs. The checker
requires the controlled serial and held cases to match their predictions.

The two matrices contain 87 pairs, including the zero-allowance controls.
The solo calibrations and the [reservation requests](../../docs/evidence/iox-pool/reserve.csv)
are separate. The replay cannot recover query results or establish
binary provenance from logs. The archived executable hashes identify
the original binaries, which are excluded from the repository.

## Run new queries

Copy the archive first. This keeps Cargo outputs and the upstream
checkout outside the evidence directory. These commands exercise the
DataFusion 55.2.0 port and its two tests. They may fetch dependencies.

```sh
set -eu
work=$(mktemp -d)
cp -R docs/evidence/iox-pool "$work/study"
cd "$work/study"
cargo +1.97.1 test --locked
cargo +1.97.1 run --locked > fresh.csv
python3 -B check.py fresh.csv > fresh-summary.json
```

For the pinned DataFusion 52.5.0 fork, follow the [native instructions](../../docs/evidence/iox-pool/native.md)
in that scratch copy. The recorded link scripts refer to local Cargo
artifact names. Check the Tokio selection on a fresh build. The archived
[upstream tests](../../docs/evidence/iox-pool/upstream-tests.log) cover
only the two filtered pool tests.

## How to interpret this baseline

The host runs an optional IOx policy with two query slots. With equal
allowances, an idle slot still limits how far its peer can grow. The
[small-request control](../../docs/evidence/iox-pool/controls.log) shows
what this protects. Both Rust hosts check result counts and distinguish
reservation refusals from other failures.

The Core server disabled that policy at the pinned revision. These runs
do not establish server performance, a physical memory bound or a ranking
against Savu. The [Savu ledger trials](../../docs/df-admission-result.md)
used a different host and schedule. See the [proposed comparisons](../../docs/roadmap.md#can-an-idle-query-lend-its-allowance).
