# Ahti adaptive sampler experiment

[Results](../../docs/ahti-adaptive-result.md) · [Earlier interval study](../ahti-interval/README.md)

## Offline replay

Use Python 3.11+, sha256sum and the pinned Rust toolchain. Run from
the Savu root. No Ahti checkout or service is required for replay.

```sh
j=experiments/ahti-adaptive
z=docs/evidence/ahti-adaptive
sha256sum --check "$z/manifest.sha256"
rustfmt --edition 2021 --check "$j/policy.rs"
checkdir=$(mktemp -d)
rustc --edition 2021 --test "$j/policy.rs" -o "$checkdir/policy"
"$checkdir/policy"
python3 -B "$j/evaluate.py" "$z" | cmp - "$z/report.json"
python3 -B "$j/pressure.py" report "$z" | cmp - "$z/pressure.json"
python3 -B "$j/plot.py" "$z/report.json" | cmp - "$z/comparison.svg"
```

Files named `BLOCK-POLICY.json` contain a single fresh service's
observations. The second series lives under `pressure/`. The `fields`
list describes the sample columns. Times use nanoseconds unless the
name specifies another unit. Memory is in bytes. `wait` is the delay
scheduled before a sample and `next` is the new decision. An admission
can interrupt the adaptive wait. The replay checks every transition
using the recorded counters and cumulative number of admitted queries.
The CPU fields record time on the server cgroup and the sampler thread.

## Live runs

Use the [interval study prerequisites](../ahti-interval/README.md),
including the local client and instrumented Cargo lock. The launcher
uses the previous studies' ignored target directories. It builds from a
temporary copy of the pinned Ahti commit, with a different executable
name. Avoid rebuilding the executable while a series is running.

```sh
j=experiments/ahti-adaptive
out=$(mktemp -d)
systemd-run --user --pipe --wait --collect --unit=savu-interval-calibration.service \
  --working-directory="$PWD" -p MemoryMax=256M /usr/bin/python3 -B experiments/ahti-interval/calibrate.py > "$out/calibration.json"
python3 -B "$j/adaptive_build.py" ../ahti "$out"
python3 -B "$j/drive.py" "$out"
python3 -B "$j/pressure.py" run "$out"
python3 -B "$j/evaluate.py" "$out" > "$out/report.json"
python3 -B "$j/pressure.py" report "$out" > "$out/pressure.json"
python3 -B "$j/plot.py" "$out/report.json" > "$out/comparison.svg"
```

Use a new directory for each study. The commands run 36 mixed-workload
servers followed by nine dedicated retained-reader servers, one at a
time. Each server runs under user systemd with private credentials,
a fresh store, ephemeral loopback ports and an eight-minute lifetime
limit. There is a quiet check before launch that waits up to one minute
for five seconds of host CPU usage below 20%. The recorded host activity
includes startup and seeding. Measurements start after warmup. The
sampler remains enabled through gaps and settlement. The off control
does not create a sampler thread.

The adaptive wakeup assumes one engine and one observer thread per
process. On successful query admission the engine increments a counter
and wakes the registered thread. Only the adaptive policy registers
one. Several admissions can share a wakeup. An append alone has no
query admission hook. The policy changes sampling frequency only.
