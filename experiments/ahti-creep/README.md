# Memory after Ahti query bursts

[Result](../../docs/ahti-creep-result.md) · [Scale run](../ahti-scale/README.md)

From the Savu root, replay with Python 3.11+ and sha256sum.

```sh
h=experiments/ahti-creep
u=docs/evidence/ahti-creep
sha256sum --check "$u/manifest.sha256"
python3 -B "$h/report.py" "$u" | cmp - "$u/report.json"
```

For a live run use the [scale test prerequisites](../ahti-scale/README.md#run-on-a-fresh-store)
through the timed client build. Use the same plain release executable.
Start a separate temporary loopback store with the command below.

```sh
python3 -B "$h/measure.py"
```

The first line names the output directory under the ignored target.
The driver generates private credentials, runs the server in a transient
user service with a 6 GiB limit and no swap, then stops the service and
discards its store. It keeps only build metadata and the measurements.
The one-hour checkpoint interval keeps scheduled checkpoints outside
the test. The query pool is 256 MiB with no spill. After loading and
verifying 1M rows with a single writer, wait 20 seconds before measuring.

Each burst issues three serial HTTP requests. The order is count,
distinct, distinct, count, repeated three times. The control queries
count occurrences. The other queries count distinct payloads, which
exceeded the query budget in the scale study. Each sample scrapes
Ahti's authenticated metrics and reads the server cgroup. The driver
takes samples before the burst, just after the third response and at
2, 5 and 15 seconds. The last control also has 30 and 60 second samples.
These are sequential readings, with small timing differences between
fields. No SQL runs during each pause. The driver checks readiness and
the total row count again at the end.

For a new run set `run` to the printed path, then use a temporary
directory so the checked-in evidence stays intact. The replay compares
the executable hashes with the original scale study.

```sh
out=$(mktemp -d)
mkdir "$out/ahti-creep" "$out/ahti-scale"
cp "$run/build.json" "$run/cycles.jsonl" "$out/ahti-creep/"
cp docs/evidence/ahti-scale/build.json "$out/ahti-scale/"
python3 -B "$h/report.py" "$out/ahti-creep"
```

Replay checks the outcomes captured here, including all expected
memory refusals, server counters, observation times, storage gauges
and the absence of cgroup limit hits. If behavior changes, examine
the raw run before interpreting any summary.
