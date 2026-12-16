# Query ownership and predictor v2

The [results](../../docs/query-ownership-result.md) separate an instrumented
ownership experiment from a second evaluation on the original SQL path.
See the two local plans for [ownership](../../docs/evidence/query-predictor-round2/plan.md)
and [fresh holdouts](../../docs/evidence/query-predictor-round2/v2/plan.md).
The [group arrival study](../../docs/query-growth-result.md) adds an
independent example to this package. The v2 freeze still refers to the
earlier gate, archived under `docs/evidence/query-growth/baseline`.

## Replay saved evidence

From the repository root, use Python 3.10+ and GNU sha256sum. The offline
checks do not require Rust, SQL or a running user service manager.
For earlier studies, before_phases.sed redirects the remaining old
manifest, worker and gate paths to the copies saved before adding
batch tracing. The final before_replay.sed step selects the checker
sources archived before worker verification changed. Both substitutions
preserve the original hashes.

```sh
d=experiments/query-predictor-round2
e=docs/evidence/query-predictor-round2
v="$e/v2"
sed 's@  sykli\.@  docs/evidence/query-growth/baseline/sykli.@' "$e/freeze.sha256" | sed -f "$d/before_phases.sed" | sed -f "$d/before_replay.sed" | sha256sum --check -
sha256sum --check "$v/freeze.sha256"
python3 -B "$d/experiment.py" check "$e/predictions.json" "$e/observations.jsonl"
python3 -B "$d/v2.py" check "$v/predictions.json" "$v/observations.jsonl"
```

The first checker exits 0. The v2 checker prints all seven rows and exits
1 because sorted-wide missed two forecasts. Each JSONL file starts with the
prediction and binary digests, followed by ordered raw worker records.
New prediction files contain `cases` and `binary_sha256`. The runner
checks the executable before starting the schedule. Replay checks
both digests before evaluating any record. Keep the prediction file
with the observations.

For old list-only predictions, keep the frozen `environment.txt`
beside the predictions. The v2 holdout shares the environment in
its parent ownership directory. A missing or ambiguous worker hash
stops replay. These checks detect mismatches. They cannot authenticate
who produced a matching set of files.

## Make a forecast

Use the pinned Linux x86-64 toolchain. This crate reuses v1's prediction,
observer and execution code from the adjacent package. The v2 script adds
batch metadata to the v1 grant. Its forecast command only accepts query
constraints. The measured study supports experimental 100% budgets. A
strict request, incompatible shape or unsupported platform gets no grant.

```sh
d=experiments/query-predictor-round2
cargo build --locked --manifest-path "$d/Cargo.toml"
bin="${CARGO_TARGET_DIR:-$d/target}/debug/savu-ownership"
python3 -B "$d/v2.py" forecast "$bin" '{"id":"demo","rows":1049600,"batch_rows":1024,"domain":40000,"budget_pct":100,"strict":false,"shape":"int64_count"}'
```

The result is an estimate. For this example the additional grant is 327,920
bytes. The experiment makes no change to Savu or Ahti admission policy.

## Reproduce in a fresh directory

These commands start new runs. They require a Linux systemd user manager
with cgroup v2 memory limits. Each case is a new process with a 300-second
limit, no swap and 64 MiB above the rounded logical budget. Run from the
repository root after setting the variables above. To record a new
prospective test, preserve the code, inputs and predictions before execution.

```sh
out=$(mktemp -d)
python3 -B "$d/experiment.py" predict "$bin" > "$out/predictions.json"
python3 -B "$d/experiment.py" run "$bin" "$out/predictions.json" > "$out/observations.jsonl"
python3 -B "$d/experiment.py" check "$out/predictions.json" "$out/observations.jsonl"
python3 -B "$d/v2.py" predict "$bin" "$v/workload.json" "$v/fixtures.json" > "$out/v2.json"
python3 -B "$d/v2.py" run "$bin" "$out/v2.json" "$v/workload.json" "$v/fixtures.json" > "$out/v2.jsonl"
python3 -B "$d/v2.py" check "$out/v2.json" "$out/v2.jsonl"
```

The repository gate checks formatting, Clippy, Rust tests and a synthetic
fault test of the ownership checker. The isolated schedules and the v2
evaluation are manual. The Rust tiny test checks the actual SQL plan and
output. Allocation deltas are checked only in fresh worker processes to
avoid interference from other tests.

## Group arrival experiment

The [growth example](examples/growth.rs) uses separate Arrow capacity
readings and a log of positive engine reservations. Its [checker](growth.py)
compares all batch cardinalities, both buffer capacities and the sequence of
pool levels against predictions made before execution. The dimensions-only
calculation works without Cargo or fixture data. Its arguments are rows,
batch size and the guaranteed key domain size, or `unknown` for the domain.
It applies only to the pinned Int64 COUNT shape described in the
[plan](../../docs/evidence/query-growth/plan.md).

Replay the frozen results from the repository root with these commands.

```sh
d=experiments/query-predictor-round2
e=docs/evidence/query-growth
sed 's@  sykli\.@  docs/evidence/query-overlap/baseline/sykli.@' "$e/freeze.sha256" | sed -f "$d/before_phases.sed" | sed -f "$d/before_replay.sed" | sha256sum --check -
python3 -B "$d/growth.py" limits 6000123 8192 800000
python3 -B "$d/growth.py" check "$e/predictions.json" "$e/observations.jsonl"
```

For a new run, use a fresh directory, preserve its predictions before
execution and use the Linux systemd setup described above.

```sh
cargo build --locked --manifest-path "$d/Cargo.toml" --example growth
bin="${CARGO_TARGET_DIR:-$d/target}/debug/examples/growth"
out=$(mktemp -d)
python3 -B "$d/growth.py" predict "$bin" > "$out/predictions.json"
python3 -B "$d/growth.py" run "$bin" "$out/predictions.json" > "$out/observations.jsonl"
python3 -B "$d/growth.py" check "$out/predictions.json" "$out/observations.jsonl"
```

The example keeps the v2 grant fixed across all eight matched queries.
The reported component ceilings are conditional on the pinned container
rules. They cannot authorize a whole query. In particular, a negative v2
headroom remains visible even when the new capacity predictions pass.

## Table replacement and duplicate lookups

The [results](../../docs/query-overlap-result.md) cover two schedules.
The worker uses a private allocator observer and stores opaque allocation
IDs. It retains the output and reservation checks from the growth study.
No allocator or admission policy changes are made to Savu by this example.

To replay from the repository root, use the archived gate files for the
first freeze. The first checker exits 1 because the timing and reservation
predictions failed. Its JSON report is still usable. The retrospective
analysis and the prospective follow-up have distinct inputs.

```sh
d=experiments/query-predictor-round2
e=docs/evidence/query-overlap
v="$e/duplicate"
sed 's@  sykli\.@  docs/evidence/query-overlap/duplicate/baseline/sykli.@' "$e/freeze.sha256" | sed -f "$d/before_phases.sed" | sed -f "$d/before_replay.sed" | sha256sum --check -
sed 's@  sykli\.@  docs/evidence/query-enforcement/baseline/sykli.@' "$v/freeze.sha256" | sed -f "$d/before_phases.sed" | sed -f "$d/before_replay.sed" | sha256sum --check -
python3 -B "$d/overlap.py" check "$e/predictions.json" "$e/observations.jsonl"
python3 -B "$d/duplicate.py" retrospective "$e"
python3 -B "$d/duplicate.py" check "$v/predictions.json" "$v/observations.jsonl"
```

Generate an order-independent estimate for a large Int64 COUNT using
the duplicate-aware table rule. The input describes a guaranteed domain.
The worker accepts the 100% experimental policy only. The model covers
the common pinned shape with 2,048, 4,096 or 8,192 rows per batch, at least
524,288 rows and a cap of at least 65,536 groups. Both the grant and
the named components depend on the pinned container implementations.

```sh
cargo build --locked --manifest-path "$d/Cargo.toml" --example overlap
bin="${CARGO_TARGET_DIR:-$d/target}/debug/examples/overlap"
python3 -B "$d/duplicate.py" forecast "$bin" '{"id":"demo","rows":1835008,"batch_rows":4096,"domain":229376,"budget_pct":100,"strict":false,"shape":"int64_count"}'
```

For a new measured run use a fresh destination and preserve the generated
predictions first. These commands start isolated systemd services. Pick
`study=overlap` for the first schedule or `study=duplicate` for the second.
Both use the original dimensions-only worker grant. The corrected forecast
is compared offline against that same worker, so these runs cannot certify
an enforcement change.

```sh
study=duplicate
out=$(mktemp -d)
python3 -B "$d/$study.py" predict "$bin" > "$out/predictions.json"
python3 -B "$d/$study.py" run "$bin" "$out/predictions.json" > "$out/observations.jsonl"
python3 -B "$d/$study.py" check "$out/predictions.json" "$out/observations.jsonl"
```

## Enforcing the estimate

The [admission results](../../docs/query-enforcement-result.md) use the
Rust `enforce` example. It computes the grant from declared constraints,
reserves work and response together, and gives DataFusion a finite pool.
The worker supports the pinned Int64 COUNT shape on x86-64 Linux. The
[plan](../../docs/evidence/query-enforcement/plan.md) lists its assumptions.

Replay the saved run from the repository root. The handoff study
archived the original worker and gate files before extending the example.

```sh
d=experiments/query-predictor-round2
e=docs/evidence/query-enforcement
sed -e 's@  sykli\.@  docs/evidence/query-handoff/baseline/sykli.@' \
    -e 's@  experiments/query-predictor-round2/examples/enforce/main.rs$@  docs/evidence/query-handoff/baseline/main.rs.txt@' \
    "$e/freeze.sha256" | sed -f "$d/before_phases.sed" | sed -f "$d/before_replay.sed" | sha256sum --check -
python3 -B "$d/enforce.py" check "$e/predictions.json" "$e/observations.jsonl"
```

Build the example and request a forecast without running SQL.

```sh
cargo build --locked --manifest-path "$d/Cargo.toml" --example enforce
bin="${CARGO_TARGET_DIR:-$d/target}/debug/examples/enforce"
"$bin" forecast '{"id":"demo","rows":1835008,"batch_rows":4096,"domain":229376,"budget_pct":100,"strict":false,"shape":"int64_count"}'
```

For a fresh measurement, use a systemd user manager with cgroup v2 memory
and swap controls. The first command after directory creation checks the
Rust forecasts against Python before saving the schedule. The run starts
one service per case. Keep the new files separate from the saved evidence.

```sh
out=$(mktemp -d)
python3 -B "$d/enforce.py" predict "$bin" > "$out/predictions.json"
python3 -B "$d/enforce.py" run "$bin" "$out/predictions.json" > "$out/observations.jsonl"
python3 -B "$d/enforce.py" check "$out/predictions.json" "$out/observations.jsonl"
```

## Sharing a host with a live response

The [handoff study](../../docs/query-handoff-result.md) uses the same
worker with a client holding the first query's response. One or two
threads request admission from the same pool. The checker accepts either
thread as the winner and checks each reservation through the final drop.

Replay the saved evidence from the repository root.

```sh
d=experiments/query-predictor-round2
e=docs/evidence/query-handoff
sed -e 's@  sykli\.@  docs/evidence/query-retention/baseline/sykli.@' \
    -e 's@  experiments/query-predictor-round2/examples/enforce/main.rs$@  docs/evidence/query-retention/baseline/main.rs.txt@' \
    "$e/freeze.sha256" | sed -f "$d/before_phases.sed" | sed -f "$d/before_replay.sed" | sha256sum --check -
python3 -B "$d/handoff.py" check "$e/predictions.json" "$e/observations.jsonl"
```

To run a new schedule under the Linux conditions above, use a fresh directory.

```sh
cargo build --locked --manifest-path "$d/Cargo.toml" --example enforce
bin="${CARGO_TARGET_DIR:-$d/target}/debug/examples/enforce"
out=$(mktemp -d)
python3 -B "$d/handoff.py" predict "$bin" > "$out/predictions.json"
python3 -B "$d/handoff.py" run "$bin" "$out/predictions.json" > "$out/observations.jsonl"
python3 -B "$d/handoff.py" check "$out/predictions.json" "$out/observations.jsonl"
```

## Thread placement and retained pages

The [retention study](../../docs/query-retention-result.md) compares
three sequential queries on the main thread, one reused worker, fresh
workers, and a switch from main to fresh workers. The saved schedule
includes two repetitions at each of two sizes. The checker validates
the thread identities, live response charges and sample order. The
comparison scores the physical hypotheses independently.

Replay the saved results from the repository root.

```sh
d=experiments/query-predictor-round2
e=docs/evidence/query-retention
sed -e 's@  sykli\.@  docs/evidence/query-arenas/baseline/sykli.@' \
    -e 's@  experiments/query-predictor-round2/examples/enforce/main.rs$@  docs/evidence/query-arenas/baseline/main.rs.txt@' \
    "$e/freeze.sha256" | sed -f "$d/before_phases.sed" | sed -f "$d/before_replay.sed" | sha256sum --check -
python3 -B "$d/retention.py" check "$e/predictions.json" "$e/observations.jsonl" | cmp - "$e/report.json"
python3 -B "$d/retention.py" compare "$e/report.json"
```

A new schedule needs x86-64 Linux with glibc, readable
`/proc/self/smaps`, and the systemd user services described above.
Each isolated process asks glibc to trim its heap once after all replies
have dropped and the workers have joined.

```sh
cargo build --locked --manifest-path "$d/Cargo.toml" --example enforce
bin="${CARGO_TARGET_DIR:-$d/target}/debug/examples/enforce"
out=$(mktemp -d)
python3 -B "$d/retention.py" predict "$bin" > "$out/predictions.json"
python3 -B "$d/retention.py" run "$bin" "$out/predictions.json" > "$out/observations.jsonl"
python3 -B "$d/retention.py" check "$out/predictions.json" "$out/observations.jsonl" > "$out/report.json"
python3 -B "$d/retention.py" compare "$out/report.json"
```

## One glibc arena

The [arena study](../../docs/query-arenas-result.md) repeats each placement
with the default allocator and a one-arena cap. The launcher applies the
setting inside each temporary service. After the last measurement the
worker exports glibc's arena report. The checker verifies the selected
setting and counts the heaps in the XML.

Replay the paired measurements from the repository root.

```sh
d=experiments/query-predictor-round2
e=docs/evidence/query-arenas
sed -e 's@  sykli\.@  docs/evidence/query-parallel/baseline/sykli.@' \
    -e 's@  experiments/query-predictor-round2/examples/enforce/main.rs$@  docs/evidence/query-parallel/baseline/main.rs.txt@' \
    "$e/freeze.sha256" | sed -f "$d/before_phases.sed" | sed -f "$d/before_replay.sed" | sha256sum --check -
python3 -B "$d/arenas.py" check "$e/predictions.json" "$e/observations.jsonl" | cmp - "$e/report.json"
python3 -B "$d/arenas.py" compare "$e/report.json"
```

For a fresh schedule, use the same x86-64 Linux, glibc, smaps and systemd
requirements as the retention study. The 32 services run sequentially.

```sh
cargo build --locked --manifest-path "$d/Cargo.toml" --example enforce
bin="${CARGO_TARGET_DIR:-$d/target}/debug/examples/enforce"
out=$(mktemp -d)
python3 -B "$d/arenas.py" predict "$bin" > "$out/predictions.json"
python3 -B "$d/arenas.py" run "$bin" "$out/predictions.json" > "$out/observations.jsonl"
python3 -B "$d/arenas.py" check "$out/predictions.json" "$out/observations.jsonl" > "$out/report.json"
python3 -B "$d/arenas.py" compare "$out/report.json"
```

## Two admitted queries in parallel

The [parallel study](../../docs/query-parallel-result.md) runs matched
serial and concurrent requests with the default allocator and one arena.
The host can pay for both grants. The checker verifies the intersection
of the physical SQL execution intervals and records each worker's CPU
time. It checks the response charges after both workers have joined.

Replay the saved results from the repository root.

```sh
d=experiments/query-predictor-round2
e=docs/evidence/query-parallel
sed -e 's@  sykli\.@  docs/evidence/query-sustained/baseline/sykli.@' \
    -e 's@  experiments/query-predictor-round2/examples/enforce/\(main\|parallel\).rs$@  docs/evidence/query-sustained/baseline/\1.rs.txt@' \
    -e 's@  experiments/query-predictor-round2/parallel.py$@  docs/evidence/query-sustained/baseline/parallel.py.txt@' \
    "$e/freeze.sha256" | sed -f "$d/before_phases.sed" | sed -f "$d/before_replay.sed" | sha256sum --check -
python3 -B "$d/parallel.py" check "$e/predictions.json" "$e/observations.jsonl" | cmp - "$e/report.json"
python3 -B "$d/parallel.py" compare "$e/report.json"
```

For fresh measurements use x86-64 Linux, glibc, readable
`/proc/thread-self/schedstat` and a systemd user manager with cgroup v2
memory and swap controls. Build in release mode. The 96 services run
one at a time. Avoid other heavy workloads during measurement.

```sh
cargo build --locked --release --manifest-path "$d/Cargo.toml" --example enforce
bin="${CARGO_TARGET_DIR:-$d/target}/release/examples/enforce"
out=$(mktemp -d)
python3 -B "$d/parallel.py" predict "$bin" > "$out/predictions.json"
python3 -B "$d/parallel.py" run "$bin" "$out/predictions.json" > "$out/observations.jsonl"
python3 -B "$d/parallel.py" check "$out/predictions.json" "$out/observations.jsonl" > "$out/report.json"
python3 -B "$d/parallel.py" compare "$out/report.json"
```

## Sustained execution

The [sustained study](../../docs/query-sustained-result.md) keeps the
same two workers and host for 128 consecutive pairs in each service.
Each pair releases both replies before the controller samples memory
and dispatches more work. The previous section uses the archived worker,
checker and gate files for its original checksums.

Replay the saved results from the repository root.

```sh
d=experiments/query-predictor-round2
e=docs/evidence/query-sustained
sed -e 's@  experiments/query-predictor-round2/\(parallel\|sustained\|test_sustained\).py$@  docs/evidence/query-sustained-repeat/baseline/\1.py.txt@' \
  -e 's@  sykli\.@  docs/evidence/query-burst-position/baseline/sykli.@' \
  -e 's@  experiments/query-predictor-round2/examples/enforce/sustained.rs$@  docs/evidence/query-burst-position/baseline/sustained.rs.txt@' \
  -e 's@  experiments/query-predictor-round2/examples/enforce/parallel.rs$@  docs/evidence/query-single-worker/baseline/parallel.rs.txt@' \
  "$e/freeze.sha256" | sed -f "$d/before_phases.sed" | sed -f "$d/before_replay.sed" | sha256sum --check -
python3 -B "$d/sustained.py" check "$e/predictions.json" "$e/observations.jsonl" | cmp - "$e/report.json"
python3 -B "$d/sustained.py" compare "$e/report.json"
```

New measurements need the parallel study's Linux environment and
readable `/proc/self/smaps_rollup`. The 16 services run in sequence.
Each service samples both the current charge and cumulative cgroup peak.

```sh
cargo build --locked --release --manifest-path "$d/Cargo.toml" --example enforce
bin="${CARGO_TARGET_DIR:-$d/target}/release/examples/enforce"
out=$(mktemp -d)
python3 -B "$d/sustained.py" predict "$bin" > "$out/predictions.json"
python3 -B "$d/sustained.py" run "$bin" "$out/predictions.json" > "$out/observations.jsonl"
python3 -B "$d/sustained.py" check "$out/predictions.json" "$out/observations.jsonl" > "$out/report.json"
python3 -B "$d/sustained.py" compare "$out/report.json"
```

## Three passes at smaller group counts

The [repeat study](../../docs/query-sustained-repeat-result.md) keeps the
same worker and switches from 448 to 384 batches per query. Use
`--repeat` for the three-pass schedule and comparison. Omitting it
preserves the original two-pass experiment. The repeat study archives
the three earlier Python files needed to verify the previous freeze.

Replay the saved results from the repository root.

```sh
d=experiments/query-predictor-round2
e=docs/evidence/query-sustained-repeat
sed -e 's@  experiments/query-predictor-round2/sustained.py$@  docs/evidence/query-burst-position/baseline/sustained.py.txt@' \
  -e 's@  sykli\.@  docs/evidence/query-burst-position/baseline/sykli.@' \
  -e 's@  experiments/query-predictor-round2/examples/enforce/sustained.rs$@  docs/evidence/query-burst-position/baseline/sustained.rs.txt@' \
  -e 's@  experiments/query-predictor-round2/examples/enforce/parallel.rs$@  docs/evidence/query-single-worker/baseline/parallel.rs.txt@' \
  -e 's@  experiments/query-predictor-round2/parallel.py$@  docs/evidence/query-single-worker/baseline/parallel.py.txt@' \
  "$e/freeze.sha256" | sed -f "$d/before_phases.sed" | sed -f "$d/before_replay.sed" | sha256sum --check -
python3 -B "$d/sustained.py" --repeat check "$e/predictions.json" "$e/observations.jsonl" | cmp - "$e/report.json"
python3 -B "$d/sustained.py" --repeat compare "$e/report.json"
```

For new measurements use the same release build and Linux environment
as the sustained study. Keep the 24 new observations in a fresh directory.

```sh
cargo build --locked --release --manifest-path "$d/Cargo.toml" --example enforce
bin="${CARGO_TARGET_DIR:-$d/target}/release/examples/enforce"
out=$(mktemp -d)
python3 -B "$d/sustained.py" --repeat predict "$bin" > "$out/predictions.json"
python3 -B "$d/sustained.py" --repeat run "$bin" "$out/predictions.json" > "$out/observations.jsonl"
python3 -B "$d/sustained.py" --repeat check "$out/predictions.json" "$out/observations.jsonl" > "$out/report.json"
python3 -B "$d/sustained.py" --repeat compare "$out/report.json"
```

## Moving the burst

The [burst-position study](../../docs/query-burst-position-result.md)
keeps 64 small pairs and 64 large pairs. The first small pair after the
burst moves to 81, 97 or 113. A fourth schedule ends on a large pair.
Each placement runs four times with each allocator. The baseline
directory preserves the worker, checker and gate inputs from before
this change so the two previous studies remain verifiable.

Replay the saved results from the repository root.

```sh
d=experiments/query-predictor-round2
e=docs/evidence/query-burst-position
sed -e 's@  sykli\.@  docs/evidence/query-burst-length/baseline/sykli.@' \
  -e 's@  experiments/query-predictor-round2/examples/enforce/sustained.rs$@  docs/evidence/query-burst-length/baseline/sustained.rs.txt@' \
  -e 's@  experiments/query-predictor-round2/examples/enforce/parallel.rs$@  docs/evidence/query-single-worker/baseline/parallel.rs.txt@' \
  -e 's@  experiments/query-predictor-round2/\(parallel\|sustained\).py$@  docs/evidence/query-single-worker/baseline/\1.py.txt@' \
  "$e/freeze.sha256" | sed -f "$d/before_phases.sed" | sed -f "$d/before_replay.sed" | sha256sum --check -
python3 -B "$d/burst_position.py" check "$e/predictions.json" "$e/observations.jsonl" | cmp - "$e/report.json"
python3 -B "$d/burst_position.py" compare "$e/report.json" | cmp - "$e/comparisons.json"
```

To measure again, use the same Linux environment as the sustained study
and a fresh output directory. The adjustable burst needs a new build.

```sh
cargo build --locked --release --manifest-path "$d/Cargo.toml" --example enforce
bin="${CARGO_TARGET_DIR:-$d/target}/release/examples/enforce"
out=$(mktemp -d)
python3 -B "$d/burst_position.py" predict "$bin" > "$out/predictions.json"
python3 -B "$d/burst_position.py" run "$bin" "$out/predictions.json" > "$out/observations.jsonl"
python3 -B "$d/burst_position.py" check "$out/predictions.json" "$out/observations.jsonl" > "$out/report.json"
python3 -B "$d/burst_position.py" compare "$out/report.json"
```

## Varying the burst length

The [length study](../../docs/query-burst-length-result.md) fixes the
probe at pair 97. Each of eight lengths runs four times with both
allocator settings. The zero control retains the same host budget and
runs only small queries. The baseline directory preserves the previous
worker and gate inputs for replay of the position study.

Replay the saved results from the repository root.

```sh
d=experiments/query-predictor-round2
e=docs/evidence/query-burst-length
sed -e 's@  sykli\.@  docs/evidence/query-single-worker/baseline/sykli.@' \
  -e 's@  experiments/query-predictor-round2/examples/enforce/\(parallel\|sustained\).rs$@  docs/evidence/query-single-worker/baseline/\1.rs.txt@' \
  -e 's@  experiments/query-predictor-round2/\(parallel\|sustained\|burst_length\).py$@  docs/evidence/query-single-worker/baseline/\1.py.txt@' \
  "$e/freeze.sha256" | sed -f "$d/before_phases.sed" | sed -f "$d/before_replay.sed" | sha256sum --check -
python3 -B "$d/burst_length.py" check "$e/predictions.json" "$e/observations.jsonl" | cmp - "$e/report.json"
python3 -B "$d/burst_length.py" compare "$e/report.json" | cmp - "$e/comparisons.json"
```

To measure again, use the same Linux environment as the sustained study
and a fresh output directory. Rebuild the worker for length control.

```sh
cargo build --locked --release --manifest-path "$d/Cargo.toml" --example enforce
bin="${CARGO_TARGET_DIR:-$d/target}/release/examples/enforce"
out=$(mktemp -d)
python3 -B "$d/burst_length.py" predict "$bin" > "$out/predictions.json"
python3 -B "$d/burst_length.py" run "$bin" "$out/predictions.json" > "$out/observations.jsonl"
python3 -B "$d/burst_length.py" check "$out/predictions.json" "$out/observations.jsonl" > "$out/report.json"
python3 -B "$d/burst_length.py" compare "$out/report.json"
```

## One large query on either worker

The [single-worker study](../../docs/query-single-worker-result.md)
changes only pair 96. SS, LS, SL and LL give the sizes for workers A
and B in order. The checker validates distinct grants and both reply
charges. Each arm runs four times with both allocator settings. The
baseline directory preserves previous worker, checker and gate inputs.
The measured directory preserves the exact burst_length.py used in the
run. The subsequent change restores the previous length report's JSON
field order. It leaves the worker study's output byte-identical.

Replay the saved results from the repository root.

```sh
d=experiments/query-predictor-round2
e=docs/evidence/query-single-worker
sed -e 's@  experiments/query-predictor-round2/burst_length.py$@  docs/evidence/query-single-worker/measured/burst_length.py.txt@' \
  -e 's@  experiments/query-predictor-round2/examples/enforce/sustained.rs$@  docs/evidence/query-release-order/baseline/sustained.rs.txt@' \
  -e 's@  experiments/query-predictor-round2/\(parallel\|sustained\|single_worker\).py$@  docs/evidence/query-release-order/baseline/\1.py.txt@' \
  -e 's@  sykli\.@  docs/evidence/query-release-order/baseline/sykli.@' \
  "$e/freeze.sha256" | sed -f "$d/before_phases.sed" | sed -f "$d/before_replay.sed" | sha256sum --check -
python3 -B "$d/single_worker.py" check "$e/predictions.json" "$e/observations.jsonl" | cmp - "$e/report.json"
python3 -B "$d/single_worker.py" compare "$e/report.json" | cmp - "$e/comparisons.json"
```

To measure again, use the same Linux environment as the sustained study
and a fresh output directory. Rebuild for unequal worker grants.

```sh
cargo build --locked --release --manifest-path "$d/Cargo.toml" --example enforce
bin="${CARGO_TARGET_DIR:-$d/target}/release/examples/enforce"
out=$(mktemp -d)
python3 -B "$d/single_worker.py" predict "$bin" > "$out/predictions.json"
python3 -B "$d/single_worker.py" run "$bin" "$out/predictions.json" > "$out/observations.jsonl"
python3 -B "$d/single_worker.py" check "$out/predictions.json" "$out/observations.jsonl" > "$out/report.json"
python3 -B "$d/single_worker.py" compare "$out/report.json"
```

## Reversing the reply order

The [release-order study](../../docs/query-release-order-result.md)
keeps the dispatch and collection order fixed. Only the two unequal
replies at pair 96 can switch release order. Each mixed assignment
runs with both orders under both allocator settings in four passes.
The baseline directory preserves the previous worker, checkers and
gate inputs.

Replay the saved results from the repository root.

```sh
d=experiments/query-predictor-round2
e=docs/evidence/query-release-order
sed -e 's@  experiments/query-predictor-round2/examples/enforce/sustained.rs$@  docs/evidence/query-release-repeat/baseline/sustained.rs.txt@' \
  -e 's@  experiments/query-predictor-round2/\(single_worker\|release_order\).py$@  docs/evidence/query-release-repeat/baseline/\1.py.txt@' \
  -e 's@  sykli\.@  docs/evidence/query-release-repeat/baseline/sykli.@' \
  "$e/freeze.sha256" | sed -f "$d/before_phases.sed" | sed -f "$d/before_replay.sed" | sha256sum --check -
python3 -B "$d/release_order.py" check "$e/predictions.json" "$e/observations.jsonl" | cmp - "$e/report.json"
python3 -B "$d/release_order.py" compare "$e/report.json" | cmp - "$e/comparisons.json"
```

To measure again, use the same Linux environment as the sustained study
and a fresh output directory. Rebuild for selectable reply order.

```sh
cargo build --locked --release --manifest-path "$d/Cargo.toml" --example enforce
bin="${CARGO_TARGET_DIR:-$d/target}/release/examples/enforce"
out=$(mktemp -d)
python3 -B "$d/release_order.py" predict "$bin" > "$out/predictions.json"
python3 -B "$d/release_order.py" run "$bin" "$out/predictions.json" > "$out/observations.jsonl"
python3 -B "$d/release_order.py" check "$out/predictions.json" "$out/observations.jsonl" > "$out/report.json"
python3 -B "$d/release_order.py" compare "$out/report.json"
```

## Release order at three sizes

The [three-size study](../../docs/query-release-repeat-result.md)
runs the 32-service release-order schedule at 320, 447 and 448 full
batches per query. It interleaves matched pairs across sizes and adds
one memory sample at pair 96 while both replies are still held. The
baseline directory preserves the previous checker and worker sources
and gate inputs. The [interruption note](../../docs/evidence/query-release-repeat/interruption.md)
identifies a replacement in the saved series. The continuation script
is a record of that collection step. Use a fresh directory for new runs.

Replay the saved results from the repository root in Bash.

```bash
d=experiments/query-predictor-round2
e=docs/evidence/query-release-repeat
sed -f "$d/before_phases.sed" "$e/freeze.sha256" | sed -f "$d/before_replay.sed" | sha256sum --check -
head -n 52 "$e/observations.jsonl" | sha256sum | cut -d' ' -f1 | cmp - <(head -1 "$e/continuation.sha256" | cut -d' ' -f1)
tail -2 "$e/continuation.sha256" | sed -f "$d/before_phases.sed" | sed -f "$d/before_replay.sed" | sha256sum --check -
python3 -B "$d/release_repeat.py" check "$e/predictions.json" "$e/observations.jsonl" | cmp - "$e/report.json"
python3 -B "$d/release_repeat.py" compare "$e/report.json" | cmp - "$e/comparisons.json"
```

To measure again, use the same Linux environment as the sustained study
and a fresh output directory. Rebuild for the pre-release sample.

```bash
cargo build --locked --release --manifest-path "$d/Cargo.toml" --example enforce
bin="${CARGO_TARGET_DIR:-$d/target}/release/examples/enforce"
out=$(mktemp -d)
python3 -B "$d/release_repeat.py" predict "$bin" > "$out/predictions.json"
python3 -B "$d/release_repeat.py" run "$bin" "$out/predictions.json" > "$out/observations.jsonl"
python3 -B "$d/release_repeat.py" check "$out/predictions.json" "$out/observations.jsonl" > "$out/report.json"
python3 -B "$d/release_repeat.py" compare "$out/report.json"
```

## Execution around table growth

The [execution study](../../docs/query-execution-phases-result.md)
samples both workers at input boundaries on pair 96. Adjacent quiet
controls leave the scan unchanged. The separate pilot is excluded
from the 48-service comparison.

Replay the saved results from the repository root.

```sh
d=experiments/query-predictor-round2
e=docs/evidence/query-execution-phases
sed -f "$d/before_work_hold.sed" "$e/freeze.sha256" | sed -f "$d/before_replay.sed" | sha256sum --check -
python3 -B "$d/execution_phases.py" check "$e/predictions.json" "$e/observations.jsonl" | cmp - "$e/report.json"
python3 -B "$d/execution_phases.py" compare "$e/report.json" | cmp - "$e/comparisons.json"
python3 -B "$e/work_release.py" | cmp - "$e/work_release.json"
```

For fresh measurements use the same Linux environment as the
sustained study. Each invocation runs 16 fresh services and checks
any previous passes before appending. The first pass requires a
new destination.

```sh
cargo build --locked --release --manifest-path "$d/Cargo.toml" --example enforce
bin="${CARGO_TARGET_DIR:-$d/target}/release/examples/enforce"
out=$(mktemp -d)
python3 -B "$d/execution_phases.py" predict "$bin" > "$out/predictions.json"
for pass in 1 2 3; do
  python3 -B "$d/execution_phases.py" pass "$bin" "$out/predictions.json" "$out/observations.jsonl" "$pass" || exit 1
done
python3 -B "$d/execution_phases.py" check "$out/predictions.json" "$out/observations.jsonl" > "$out/report.json"
python3 -B "$d/execution_phases.py" compare "$out/report.json"
```

## Holding small work through batch 224

The [work release experiment](../../docs/query-work-hold-result.md)
changes only the small worker's wait policy on the mixed pair. Both
modes trace both queries and sample immediately before dropping small
work. The [plan](../../docs/evidence/query-work-hold/plan.md) defines
the comparisons. The baseline directory preserves earlier inputs for
the execution study. Its recorded hashes remain unchanged.

Replay from the repository root with Python 3.10+ and GNU sha256sum.

```sh
d=experiments/query-predictor-round2
e=docs/evidence/query-work-hold
sed -f "$d/before_wave.sed" "$e/freeze.sha256" | sed -f "$d/before_replay.sed" | sha256sum --check -
python3 -B "$d/work_hold.py" check "$e/predictions.json" "$e/observations.jsonl" | cmp - "$e/report.json"
python3 -B "$d/work_hold.py" compare "$e/report.json" | cmp - "$e/comparisons.json"
PYTHONPATH="$d" python3 -B "$e/sensitivity.py" | cmp - "$e/sensitivity.txt"
```

For fresh measurements use the Linux setup from the sustained study.
Each pass checks the schedule and any previous passes before running
16 new services. Keep the same binary for all three passes.

```sh
cargo build --locked --release --manifest-path "$d/Cargo.toml" --example enforce
bin="${CARGO_TARGET_DIR:-$d/target}/release/examples/enforce"
out=$(mktemp -d)
python3 -B "$d/work_hold.py" predict "$bin" > "$out/predictions.json"
for pass in 1 2 3; do
  python3 -B "$d/work_hold.py" pass "$bin" "$out/predictions.json" "$out/observations.jsonl" "$pass" || exit 1
done
python3 -B "$d/work_hold.py" check "$out/predictions.json" "$out/observations.jsonl" > "$out/report.json"
python3 -B "$d/work_hold.py" compare "$out/report.json"
```

## Forecasting overlap across workers

The [wave results](../../docs/query-wave-result.md) compare a model
frozen before execution with a separate forecast at the start of the
last large batch. The two sets of measurements use the same release
binary. The pilot records are excluded. Both replay paths check the
worker digest against their frozen predictions. The baseline directory
holds previous source and gate inputs for the work hold study.

Replay the saved results from the repository root with GNU sha256sum
and Python 3.10 or later.

```sh
d=experiments/query-predictor-round2
e=docs/evidence/query-wave
c="$e/checkpoint"
sed 's@  sykli\.@  docs/evidence/ahti-local/baseline/sykli.@' "$e/freeze.sha256" | sed -f "$d/before_replay.sed" | sha256sum --check -
sha256sum --check "$e/checkpoint/freeze.sha256"
python3 -B "$d/wave.py" check "$e/predictions.json" "$e/observations.jsonl" | cmp - "$e/report.json"
python3 -B "$d/wave.py" compare "$e/report.json" | cmp - "$e/comparisons.json"
PYTHONPATH="$d" python3 -B "$c/study.py" check "$c/predictions.json" "$c/observations.jsonl" | cmp - "$c/report.json"
```

For fresh measurements use native x86-64 Linux, glibc and the systemd
user manager as in the other studies. Use an empty directory for each
new series. The following commands run 108 primary services and 72
separate checkpoint services. Both schedules include three passes.
Each run creates a new file and flushes every observation.

```sh
cargo build --locked --release --manifest-path "$d/Cargo.toml" --example enforce
bin="${CARGO_TARGET_DIR:-$d/target}/release/examples/enforce"
out=$(mktemp -d)
python3 -B "$d/wave.py" predict "$bin" > "$out/predictions.json"
python3 -B "$d/wave.py" run "$bin" "$out/predictions.json" "$out/observations.jsonl"
python3 -B "$d/wave.py" check "$out/predictions.json" "$out/observations.jsonl" > "$out/report.json"
python3 -B "$d/wave.py" compare "$out/report.json" > "$out/comparisons.json"
out=$(mktemp -d)
PYTHONPATH="$d" python3 -B "$c/study.py" predict "$bin" > "$out/predictions.json"
PYTHONPATH="$d" python3 -B "$c/study.py" run "$out/predictions.json" "$out/observations.jsonl" "$bin"
PYTHONPATH="$d" python3 -B "$c/study.py" check "$out/predictions.json" "$out/observations.jsonl" > "$out/report.json"
```
