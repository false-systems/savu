# Ahti with a competing memory user

[Findings](../../docs/ahti-pressure-result.md) · [Earlier size-only comparison](../ahti-size/README.md)

## Offline replay

From the repository root with Python 3.11+ and sha256sum, run

```sh
p=experiments/ahti-pressure
e=docs/evidence/ahti-pressure
sha256sum --check "$e/manifest.sha256"
python3 -B "$p/test_pressure.py"
python3 -B "$p/replay.py" "$e" | cmp - "$e/report.json"
python3 -B "$p/plot.py" "$e/report.json" | cmp - "$e/pressure.svg"
```

Replay compares the instrumented Ahti executable, guard, load client,
revision and memory limits to the earlier size study. It checks the
background worker source hash, memory transitions, trial schedule,
grant amounts, release records, probe freshness, client order, rest
periods, storage counters and final health. SQL status counts must
agree with Ahti metrics. The live client checked each successful
answer against its expected value. Replay cannot independently recover
that value or the kernel reading at the instant a permit was granted.

## Live run

Use the [size study prerequisites](../ahti-size/README.md#run-on-the-original-linux-layout)
and the same host CPU layout. Linux pressure stall information must be
available under `/proc/pressure`. Keep the foreground driver alive until
it finishes.

```sh
python3 -B experiments/ahti-pressure/run_pressure.py
```

The driver waits for host pressure to settle before starting a new
service and before each burst. It requires at least 4 GiB available and
10-second memory `full` pressure at most 3%. It records CPU `some` pressure
for context. A single wait times out after 15 minutes. These checks
reduce the risk of a host stall. They cannot exclude other work
during a burst. The driver records all completed trials, including
those with busy CPUs.

The transient systemd service includes three processes. Ahti runs on
ephemeral loopback ports with temporary credentials. The Savu helper
and allocation worker each use a private Unix socket. All three share
the same 6 GiB cgroup and zero swap. The driver pins service threads
to CPUs 4–7, with the driver on CPUs 1–2. CPU telemetry uses the
[same tick accounting](../ahti-size/README.md#cpu-controls-and-pairing)
as the earlier study. The driver stops the service and removes its
temporary store on exit. Export the results from the directory printed on
the first line after the final count and readiness checks succeed.

```sh
out=$(mktemp -d)
mkdir "$out/ahti-pressure" "$out/ahti-size"
cp docs/evidence/ahti-size/build.json "$out/ahti-size/"
cp "$run/build.json" "$out/ahti-pressure/"
gzip -nc "$run/trials.jsonl" > "$out/ahti-pressure/trials.jsonl.gz"
python3 -B experiments/ahti-pressure/replay.py "$out/ahti-pressure" > "$out/report.json"
python3 -B experiments/ahti-pressure/plot.py "$out/report.json" > "$out/pressure.svg"
```

Set `run` to the printed directory before using these commands.
The archive `pilot.jsonl.gz` preserves an interrupted earlier attempt.
Its first line contains the build and interruption marker. The following
lines are the completed bursts. The main report excludes this file.

## What changes between bursts

Ahti serves a fixed one-million-record store. Each request counts
distinct payloads in the first 131,072 records. Four closed-loop
clients each have a quota of four calls. They join in order, and a
client rejoins the tail after its reply. At 144 MiB per heavy call,
only one estimate fits in the 256 MiB logical pool. The dispatcher
therefore runs one request at a time for all three policies.

* **Size only** dispatches whenever the previous response has returned.
* **Fixed guard** also asks the shared Savu guard for 224 MiB of
  physical growth per request.
* **Reuse-aware** uses the [earlier reuse rule](../ahti-reuse/README.md#what-changes-between-policies).
  After a release it waits for a new complete sample. When the pool
  and SQL slots are idle, it subtracts half the smallest of the fixed
  estimate and the nonnegative increases in jemalloc held and cgroup
  anonymous bytes since the burst baseline. A live pool check can
  also defer admission.

At the start of **every** burst the helper sets aside all but 512 MiB
of remaining physical headroom. It takes that reading before the worker
maps pages. Size-only records the same threshold for comparison. The
worker writes one byte per page in a private anonymous mapping. Its
own anonymous charge is read before and after the operation. Closing
the mapping releases the pages. A separate driver thread triggers the
mid-burst changes independently of the query loop.

| Scenario | Initially held | Change at one second |
|---|---:|---|
| Baseline | 0 MiB | None |
| Light | 128 MiB | None |
| Moderate | 256 MiB | None |
| Heavy | 384 MiB | None |
| Sudden | 0 MiB | Allocate 384 MiB |
| Recovery | 384 MiB | Release 384 MiB |

The initial mapping finishes before clients start. Later changes take
time. Reported timings use the worker's actual start and end times.
Static pressure remains until the burst drains. There are three blocks
of six scenarios, each with all three policies. Policy order rotates
so each leads once for each scenario. Each burst rests for 15 seconds.

## Reading the evidence

Each line in `trials.jsonl.gz` is a burst except the final health record.
Times are monotonic microseconds apart from server probes, wall-clock
reads and release timestamps, which use Unix nanoseconds. Sizes are
bytes apart from the first field of each worker move, in MiB.

* `moves` and `unload` store requested MiB, start, end and anonymous
  bytes before and after. `loaded` is a cgroup reading after initial
  setup. `trace` records time, current, anonymous and file charge
  every 5 ms plus sampling cost. `probes` uses the
  [server format](../ahti-reuse/README.md#evidence-format).
* `attempts` records job index, decision time, reply time, estimate,
  optional probe with wall time and anonymous bytes, and guard reply.
  A refusal retries after roughly 25 ms. Each physical permit stays
  live until HTTP completion. A failed SQL request is final.
* No new admission attempt starts after five seconds. An attempt
  already underway can finish and the resulting query drains. The
  driver stops earlier when all 16 calls finish. Throughput divides
  correct answers by total burst time, including waits and drain,
  excluding setup, cooldown and unloading.
* `unstarted` includes both clients waiting at cutoff and later
  requests they never offered. These are separate from SQL errors.
  Queue p95 covers only dispatched jobs. `oldest_pending_ms` is a
  lower bound on the longest wait still in progress at cutoff.
* Growth is the maximum sampled rise over the initial guard reading.
  A crossing is strictly above 512 MiB. Short spikes can escape
  sampling. The Linux limit remains 6 GiB throughout.
* `dispatch_from_start_ms` measures time from the worker starting
  a change to the first subsequent dispatch. `dispatch_from_end_ms`
  is negative if that dispatch occurred while the mapping was changing.
  Neither measures the precise instant when the kernel freed a page.
