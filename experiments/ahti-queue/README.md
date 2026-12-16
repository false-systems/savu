# Successful Ahti queries with a FIFO queue

[Results](../../docs/ahti-queue-result.md) · [Earlier admission experiment](../ahti-admit/README.md)

## Replay offline

Run from the repository root with Python 3.11+, sha256sum and rustfmt.

```sh
l=experiments/ahti-queue
m=docs/evidence/ahti-queue
rustfmt --edition 2024 --check "$l/guard.rs"
sha256sum --check "$m/manifest.sha256"
python3 -B "$l/report.py" "$m" | cmp - "$m/report.json"
python3 -B "$l/plot.py" "$m/report.json" | cmp - "$m/throughput.svg"
```

Replay verifies the calibration schedules, the main experiment's client
quotas, FIFO order, actual concurrency, permit lifetimes, per-request
outcomes against server counters, fixed storage, sample coverage and
final readiness. The trace stores status codes. The live client checked
each SQL answer before returning a 200. Replay cannot independently
re-execute those queries or recover exact kernel readings at admission.

## Run locally

Use the [previous experiment's prerequisites](../ahti-admit/README.md#live-run)
and the same Ahti server and load client. Both drivers use its isolated
loopback launcher. Build the serial helper for the calibration service
and the concurrent helper for the main experiment. The calibration
checks query sizes without reserving any permits.

```sh
l=experiments/ahti-queue
sh experiments/ahti-admit/build.sh
sh "$l/build.sh"
python3 -B "$l/workload.py"
python3 -B "$l/bench.py"
```

The two live commands create separate stores with one million rows
each. Keep the drivers alive. Each prints an output directory under
`target` and discards its temporary store and credentials on exit.
The server uses a 6 GiB cgroup with zero swap, a 256 MiB query pool,
four SQL slots, a 60-second timeout and no spill. The Rust helper shares
that cgroup. The dispatcher and load client run outside it.

To analyze a fresh benchmark separately, set `run` to the directory
printed by `bench.py`. The commands below retain the original calibration
evidence. The new benchmark must use the same release and client hashes.

```sh
out=$(mktemp -d)
mkdir "$out/ahti-queue" "$out/ahti-admit"
cp docs/evidence/ahti-admit/build.json "$out/ahti-admit/"
cp docs/evidence/ahti-queue/limit.json.gz docs/evidence/ahti-queue/range.json.gz "$out/ahti-queue/"
cp "$run/build.json" "$out/ahti-queue/"
gzip -n -c "$run/trials.jsonl" > "$out/ahti-queue/trials.jsonl.gz"
python3 -B "$l/report.py" "$out/ahti-queue" > "$out/report.json"
python3 -B "$l/plot.py" "$out/report.json" > "$out/throughput.svg"
```

## Choosing the work

The initial calibration used
`SELECT COUNT(DISTINCT payload) AS n FROM (SELECT payload FROM occurrence LIMIT N) AS batch`.
The five single-client failures are preserved in `limit.json.gz`. The
second calibration in `range.json.gz` selects the first N ordinals using
a strict upper bound on the consecutive record IDs. The payload includes
the ordinal, so the exact distinct count is N. The benchmark uses
131,072 throughout. The calibration archives each contain the build
metadata and the ordered JSON records from that run.

## Queue and reservations

Four closed-loop clients each submit four requests. They all start
together. Each outstanding client submits its next request only after
the previous response has been processed. The dispatcher appends it to
a FIFO. Each trial drains all 16 jobs and then rests for 15 seconds.
The four policies rotate through all positions in four blocks, twice.

* Immediate dispatch has four slots. Each client can run immediately.
* The one- and two-slot controls hold excess requests in the same FIFO.
* Savu uses a single shared `PressureGuard` and a permit per dispatched
  request. The dispatcher only tries the head of the queue. It retries
  after a completion or about 25 ms. A permit stays live through the
  HTTP response. Up to four clients are eligible, subject to available
  bytes and outstanding promises.

The queue deadline is 45 seconds. A timeout is recorded separately.
There are no retries of failed SQL. The dispatcher is cooperative and
can only control its own traffic. The guard checks the visible cgroup
hierarchy at each reservation. At the start of each trial the helper
sets aside all but 512 MiB of remaining room. Each request asks for
224 MiB, rounded up from one calibration measurement. The estimate
does not guarantee an upper bound. An in-flight query can contribute
both to current charge and to outstanding promises.

## Reading the trace

Each compressed JSON line is a trial except the last health record.
Job IDs are indices in enqueue order. Times are monotonic microseconds.
A job has an arrival, dispatch, and a response triple of HTTP start,
end and status, or a queue expiration. Guard events store time, action,
job ID, total outstanding bytes and, on refusal, available bytes.
Linux samples contain time, current charge, anonymous memory and file
charge in bytes. Sampling runs roughly every 5 ms, with extra boundary
readings. A short peak may escape observation.

Count only verified answers in throughput. Divide by the sum of burst
durations including waits and failures, excluding rests and setup.
Queue delay ends at dispatch. Successful latency starts at enqueue and
ends when the answer has been checked. Percentiles use nearest ranks.
Idle waiting is the time from each Savu deferral with zero permits
to the next decision, including polling and decision costs. It measures
the wait with no workload request in flight. Background work can still run.
