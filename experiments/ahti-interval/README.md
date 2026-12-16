# Ahti release sampling intervals

[Results](../../docs/ahti-interval-result.md) · [Earlier release comparison](../ahti-release/README.md)

## Replay the captured data

Run from the Savu root with Python 3.11+ and sha256sum. Replay uses
the numeric evidence and does not launch services.

```sh
i=experiments/ahti-interval
o=docs/evidence/ahti-interval
sha256sum --check "$o/manifest.sha256"
python3 -B "$i/analyze.py" "$o" | cmp - "$o/report.json"
python3 -B "$i/plot.py" "$o/report.json" | cmp - "$o/comparison.svg"
```

Files named `BLOCK-DELAY.json` contain the measurements from a single
server. A delay of 000 means the sampler was disabled. The `fields`
array labels the numeric sample rows. Times are nanoseconds unless the
name specifies another unit. Memory is in bytes. Events record client
outcomes, CPU endpoints, the peak immediately after resetting the private
handle, the peak at completion, and the lifetime peak on a separate
handle. Only selected numeric columns from the Savu trace are retained.

## Collect another series

Use the [local prerequisites](../ahti-local/README.md), GNU nm and strip,
and a Linux user systemd manager with writable per-handle `memory.peak`
and readable thread `schedstat`. The previous local build provides
`savu_load` and `instrumented.lock`. If needed, create them using
`python3 -B experiments/ahti-local/build.py ../ahti` before starting.
Avoid replacing binaries in use. No prior live service is required.

The calibration runs in a private temporary cgroup. It touches and
releases a 32 MiB mapping and checks the reset and lifetime readings.
Use an empty output directory. Commands below assume the sibling checkout
contains the pinned Ahti revision.

```sh
i=experiments/ahti-interval
out=$(mktemp -d)
systemd-run --user --pipe --wait --collect --unit=savu-interval-calibration.service \
  --working-directory="$PWD" -p MemoryMax=256M /usr/bin/python3 -B "$i/calibrate.py" > "$out/calibration.json"
python3 -B "$i/interval_build.py" ../ahti "$out"
python3 -B "$i/measure.py" "$out"
python3 -B "$i/analyze.py" "$out" > "$out/report.json"
python3 -B "$i/plot.py" "$out/report.json" > "$out/comparison.svg"
```

The build uses the earlier release study's ignored Cargo cache. It
edits a disposable Git archive, keeps the allocation and collection
counters enabled, and adds a validated sleep setting to the sampler.
It checks the release profile and symbols before stripping and hashing
the new executable. The client and original service stay unchanged.

The driver launches 36 transient user units sequentially. Every service
has private credentials, loopback ports, a fresh store, and an eight-minute
runtime ceiling. The launcher's quiet check waits up to one minute for
a five-second host interval below 20% busy. Each run records observed
host activity, including the experiment. No completed service is dropped
based on host activity or performance.

The `SAVU_INTERVAL_MS` setting and `SAVU_TRACE` are both absent in the
control. For each enabled service the driver checks both flags and the
presence of one sampler thread. It reads sampler CPU from the first field
of that thread's `schedstat` and total server CPU from `cpu.stat`. The
client records the kernel peak before its settlement delay and row check.
A slow reader's request window includes both the pause and the drain.
