# Plain Ahti at 1M, 10M and 100M occurrences

[Results](../../docs/ahti-scale-result.md) · [Release build](../ahti-release/README.md)

## Replay the measurements

Run from the Savu root with Python 3.11+ and sha256sum. Replay works
offline without Ahti, systemd or a Rust build.

```sh
q=experiments/ahti-scale
v=docs/evidence/ahti-scale
sha256sum --check "$v/manifest.sha256"
python3 -B "$q/report.py" "$v" | cmp - "$v/report.json"
python3 -B "$q/plot.py" "$v" | cmp - "$v/scale.svg"
```

## Run on a fresh store

Use the [local prerequisites](../ahti-local/README.md). Prepare the plain
binary using the [release build steps](../ahti-release/README.md#build)
through `study.py prepare`. Skip that build if the plain executable is
already available. The client builder uses the pinned Ahti Git object
and the existing release dependency cache. It copies the local Rust load
fixture into a disposable archive, doubles the batch size and prints
timings for acknowledged batches. It disables LTO for the client only.

```sh
q=experiments/ahti-scale
python3 -B "$q/client.py" ../ahti
python3 -B "$q/scale.py" pilot
python3 -B "$q/scale.py" full
```

The pilot uses 100,000 rows and three seconds of concurrent reads.
The full run may take hours. Keep the driver alive and budget disk
space for a growing identity index, Parquet, checkpoints and the WAL.
The server has a six-hour runtime limit. Each launch creates a separate
private store, random tokens and ephemeral loopback ports under the
ignored target directory. The driver stops its own transient user unit
and removes that store on normal exit. The first output line names
a separate directory holding the measurements. Only export the files
below from a completed full run. Set `run` to the directory printed by
the full run.

```sh
out=$(mktemp -d)
cp "$run/build.json" "$out/"
for n in 1000000 10000000 100000000
do
  gzip -n -c "$run/$n.json" > "$out/$n.json.gz"
done
python3 -B "$q/report.py" "$out" > "$out/report.json"
python3 -B "$q/plot.py" "$out" > "$out/scale.svg"
```

Each compressed JSON file covers one increment and its subsequent
read tests. The published folder also contains the [earlier
driver](../../docs/evidence/ahti-scale/no-retry.py.txt) and
`no-retry.json.gz`. That archive holds the original build hashes, two
completed stages, all four writer logs up to refusal, the last stage's
server samples and the four gRPC errors. Replay includes that earlier
attempt only when the file is present.

## Measurement protocol

* Use one plain release process for the whole run. The server has four
  Tokio workers, a 6 GiB cgroup with zero swap, a 256 MiB query pool,
  four query slots, no spill and a 60-second SQL timeout. Set a 512 MiB
  hot limit, 64 MiB rollover target, two-second flush interval and
  120-second checkpoint interval. Leave WAL sync behavior unchanged.
* Seed 512 occurrences after creating the namespace and schema. Four
  single-flight gRPC clients then write disjoint contiguous ID ranges,
  each in batches of up to 1,024. The payload has 256 repeated letters
  and a distinct integer. Batch latency includes the RPC through
  acceptance and excludes record generation. Throughput includes client
  startup, generation and retries through the last observed acknowledgement.
  Only an explicit hot-tier capacity refusal starts a retry of the
  unacknowledged range. Each writer starts at 250 ms, doubles the delay
  up to five seconds and gives up after five minutes without progress.
  Reconnects use the same timed gRPC client. Successful RPC latencies
  exclude refused attempts and backoff. The longest gap between observed
  acknowledgements across all four writers includes both.
* While writing, one HTTP client issues at most one lookup per second.
  It selects a random writer and one of its acknowledged batches,
  falling back to previously loaded rows before that writer's first ACK.
* At each milestone, stop writing and check the count and first, middle
  and last IDs. Start three random point readers and one count reader
  at a barrier. Each sends a new query immediately after its previous
  response, using a fresh loopback connection. Stop issuing work after
  60 seconds and drain in-flight requests. Then try an isolated
  `COUNT(DISTINCT payload)` once and check readiness and the last ID.
* Check every successful response against the expected result live.
  Preserve errors separately, including HTTP status (zero for a
  transport failure). Replay checks coverage of each writer range, the
  server's accepted totals, read windows and the HTTP counters. It
  cannot recheck the SQL rows themselves since payloads are discarded.
* Each batch row stores acknowledgement time, starting ordinal, size and
  RPC duration. Each HTTP row stores start time, duration and status.
  Times use microseconds relative to the stage's monotonic clock.
  Latency percentiles use nearest ranks. A percentile appears only
  when at least one observation fits in the upper tail. Successful
  queries per second include drain time. Host busy time includes
  other work on the machine. Cgroup peaks accumulate from process start.
* Sample Ahti and the cgroup roughly every 20 seconds during ingestion
  and at phase boundaries. Assign each gap between acknowledgements to
  the interval in which the next acknowledgement arrives. Classify that
  interval by whether Ahti's successful checkpoint counter increased.
  The counter records completion only. It cannot give the start time or
  identify which operation was waiting.
