# Ahti with and without the Savu observer

[Results and measurement boundaries](../../docs/ahti-compare-result.md)

## Replay from the Savu root

Only Python 3.11+ and sha256sum are needed to check the captured runs.

```sh
d=experiments/ahti-compare
e=docs/evidence/ahti-compare
sha256sum --check "$e/manifest.sha256"
python3 -B "$d/report.py" "$e" | cmp - "$e/report.json"
python3 -B "$d/plot.py" "$e/report.json" | cmp - "$e/memory.svg"
```

## Repeat locally

Use the [local build prerequisites](../ahti-local/README.md) and GNU nm.
Build the instrumented copy first to create the shared append client and
dependency lock. Skip that command if the original experiment binaries are
already in place. Avoid rebuilding a binary that a live service is using.
The second build uses the same Cargo target directory, refreshes the
timestamps of the three edited sources in a fresh archive and checks
symbols on both copies. Keep the dev profile with symbols for this test.

```sh
d=experiments/ahti-compare
out=$(mktemp -d)
python3 -B experiments/ahti-local/build.py ../ahti
python3 -B "$d/vanilla.py" ../ahti > "$out/build.json"
python3 -B "$d/compare.py" "$out"
python3 -B "$d/report.py" "$out" > "$out/report.json"
python3 -B "$d/plot.py" "$out/report.json" > "$out/memory.svg"
```

The driver runs four transient user services sequentially. Each uses new
loopback ports, private random credentials and a disposable store under
the ignored ahti-local target directory. Each service stops in a finally
block and has an eight-minute systemd time limit. The driver leaves the
original local unit and its data alone. Use a fresh output directory for
each experiment. Measurements and hashes contain no credentials.

## Separate counting from sampling

The [three-way comparison](../../docs/ahti-counter-result.md) reuses both
executables from the first study. The `counter` and `savu` arms run the
same instrumented executable. Only the latter receives `SAVU_TRACE`.
Without it the sampler returns before spawning its thread. The allocation
counter and collection probes remain active. The driver checks the live
executable hash, presence of the environment variable and number of
sampler threads. It checks trace creation after the workload. Only the
sampled arm must have positive probe counts in every window.

The original two-way driver and replay code are preserved under
`docs/evidence/ahti-compare/baseline`. The two-way reports replay with
the extended scripts and keep the original measurements and digests.

To replay the three-way study from the Savu root, run

```sh
d=experiments/ahti-compare
e=docs/evidence/ahti-counter
sha256sum --check "$e/manifest.sha256"
python3 -B "$d/counter.py" "$e" | cmp - "$e/report.json"
python3 -B "$d/counter_plot.py" "$e/report.json" | cmp - "$e/comparison.svg"
```

For a live comparison, use the same prerequisites and build steps above.
Use the build metadata that matches the installed binaries. For example,
after generating `build.json` in a fresh output directory with
`vanilla.py`, run

```sh
python3 -B "$d/compare.py" "$out" --counter
python3 -B "$d/counter.py" "$out" > "$out/report.json"
python3 -B "$d/counter_plot.py" "$out/report.json" > "$out/comparison.svg"
```

This launches nine services sequentially. Every configuration runs once
in each position. The three repetitions of each workload within one
service share a store and a running process.
