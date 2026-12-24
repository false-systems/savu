# Replay the q0 Parquet footer

[Study and limitations](../../docs/q0-metadata-result.md) · [Rust observer](src/main.rs) · [Replay script](replay.py)

This standalone experiment uses Parquet 59.3.2 and bytes. It never executes
a query. The [original schedule](../../docs/q0-native-schedule.md) is closed.

## Inputs

Use a local copy of the exact ClickBench file or its final 2,439,324 bytes.
The [original file record](../../docs/evidence/q0-native/file-identity.json)
gives the footer hash and trailer. Only the tail is checked and read.
If the two ranges from the [planning study](../../docs/clickbench-q0-parquet-audit.md#reproduce-the-planning-check)
are already available, concatenate the footer and trailer in that order.
Do not pass a successful full-object HTTP response as a range.

## Run

From the repository root, set `HITS` to the input path. The Python wrapper
checks the length, SHA-256 of the body and exact trailer before passing
a temporary copy to each fresh process. Use a trusted input. The direct
Rust binary assumes the wrapper validated the body.

```sh
d=experiments/q0-metadata
target=$(mktemp -d)
cargo test --locked --manifest-path "$d/Cargo.toml" --target-dir "$target"
cargo build --locked --manifest-path "$d/Cargo.toml" --target-dir "$target"
python3 -B "$d/replay.py" "$target/debug/q0-metadata" "$HITS"
```

The two tests require no external data. One checks that a slice keeps
its charge until the last alias drops. The other supplies a synthetic
trailer, checks the decoder's request, and exercises the budget before
decoding. The real replay also checks the row count, row groups and
column count. On each one-byte-short run, only the suffix may be copied.
A changed footer must stop the wrapper before it launches the binary.

The [saved output](../../docs/evidence/q0-metadata/) records two complete
invocations. Raw byte limits follow from the fixture. Requested allocation
measurements are diagnostics specific to this build.
