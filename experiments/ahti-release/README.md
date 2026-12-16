# Ahti release comparison

[Results](../../docs/ahti-release-result.md) · [Earlier dev builds](../../docs/ahti-counter-result.md)

## Replay

From the Savu root, use Python 3.11+ and sha256sum. The checks use the
recorded counters and outcomes. No live service or Ahti checkout is
needed for replay.

```sh
r=experiments/ahti-release
f=docs/evidence/ahti-release
sha256sum --check "$f/manifest.sha256"
python3 -B "$r/study.py" report "$f" | cmp - "$f/report.json"
python3 -B "$r/plot.py" "$f/report.json" | cmp - "$f/comparison.svg"
```

## Build

Use the [local prerequisites](../ahti-local/README.md) plus GNU nm, size and
strip. Use the same sibling Ahti checkout or substitute its path.
The earlier local build supplies the append client and instrumented
lock. Skip its build command if those are already installed. Leave a
running local server's binary alone.

```sh
python3 -B experiments/ahti-local/build.py ../ahti
```

The release builder extracts a fresh Git archive of the same Ahti
revision. It compiles plain Ahti, then wraps its existing jemalloc
allocator with Savu, then restores the instrumented query engine and
server startup code for the final build. In the middle build the
original engine and library sources remain byte-identical to plain
Ahti. The sampler module is absent from that build's module tree.

```sh
r=experiments/ahti-release
out=$(mktemp -d)
python3 -B "$r/release.py" ../ahti
python3 -B "$r/study.py" prepare "$out"
```

The builder uses a separate Cargo target under `experiments/ahti-release/target/cargo`.
For a faster first build, a copy of the sibling checkout's
`target/release` cache can be placed at `target/cargo/release` beneath
the experiment before building. All host Rust and protocol sources
receive fresh timestamps. Keep dependencies cached for offline Cargo.

The server builds use Ahti's release profile with thin LTO and one
codegen unit. The last compiler invocation delays stripping so the
checker can look for the allocator and collection statics with nm.
It checks for the sampler startup symbol in the executable, strips all
three binaries and records their hashes and code sizes. The client stays identical to
the earlier dev experiments. The two configurations with both counters
use the same executable. Only the sampled one receives `SAVU_TRACE`.

## Run

```sh
python3 -B "$r/study.py" run "$out"
python3 -B "$r/study.py" report "$out" > "$out/report.json"
python3 -B "$r/plot.py" "$out/report.json" > "$out/comparison.svg"
```

Use a new output directory for each study. The [existing launcher](../ahti-compare/compare.py)
starts and stops 16 transient user units sequentially. Every server
gets an empty private store, loopback ports, and random credentials.
The launcher checks the running executable, client, memory limits,
sampler thread, environment flag and trace creation. It records numeric
measurements and outcomes and discards the private fixture. The original
local service is independent of these temporary instances.

Before each launch, the driver checks host CPU activity over five-second
intervals. It starts after a reading below 20% busy or after one minute,
whichever comes first. It records aggregate Linux CPU ticks around each
service, including startup, seeding, client work and shutdown. Host busy
time excludes idle and I/O wait. This check can reduce interference from
other builds but cannot isolate the machine.

We use a balanced four-block schedule. Within blocks each ordered pair
of distinct configurations occurs once across the schedule. Each
configuration runs once in every position. The report pairs matching
workload windows by block, mode and repetition. It preserves all service
totals and per-window measurements.
