# Sustained Ahti scheduling

[Results](../../docs/ahti-sustained-result.md) · [Earlier finite bursts](../ahti-fairness/README.md)

## Offline replay

Use Python 3.11+ and sha256sum at the repository root.

```sh
d=experiments/ahti-sustained
e=docs/evidence/ahti-sustained
sha256sum --check "$e/manifest.sha256"
python3 -B "$d/test_sustained.py"
python3 -B "$d/replay_sustained.py" "$e" | cmp - "$e/report.json"
python3 -B "$d/plot_sustained.py" "$e/report.json" | cmp - "$e/sustained.svg"
```

## Load and drain

Run the [three scheduling policies](../ahti-fairness/README.md#who-gets-the-next-attempt)
once each in the order retry, alternate, oldest. A single instrumented
Ahti service hosts a fixed one-million-record store. Each trial sets a
fresh 512 MiB allowance above its initial Linux cgroup charge. The
6 GiB kernel limit is separate and swap is disabled.

Each trial starts with four SQL requests and one worker request. SQL
runs one call at a time in FIFO order. Each call counts 131,072 distinct
payloads and requests a fixed 224 MiB physical permit. A worker operation
requests 128 MiB, maps private anonymous pages, writes a byte per page,
holds them for at least 333,333 microseconds and closes the mapping.
Both retain their permits until the operation ends. The same guard
process handles both sides. A refusal or a host yield sleeps 25 ms.

A release reply strictly before 300 seconds creates a new request on
the same side at the tail of its queue. A SQL client therefore always
has one outstanding request. The worker always has one as well.
Service speed determines the number of offers. This is a closed-loop
saturation test with bounded queues. It does not measure a growing
backlog from an external arrival stream.

At 300 seconds the driver stops replacing requests. It keeps trying
the remaining requests for up to 45 seconds. In-flight operations
finish even if their grants arrive after this deadline. After the
drain the driver takes a server snapshot, samples at idle for another
30 seconds and starts the next trial with the same store. Only the
final health query runs after the last idle interval.

## Measurement

Each trial in `trials.jsonl.gz` has the following records. A final
line records readiness, row count and counters. Times are monotonic
microseconds and sizes are bytes unless indicated otherwise.

* `jobs` contains SQL and worker arrays in that order. Each entry
  gives arrival, dispatch, result and release reply. SQL results are
  HTTP start, end and status. The live client checked answer values.
  Worker results contain map and unmap records with target MiB, start,
  end and anonymous charge before and after the operation.
* `events` gives command start, end, requested bytes and reply. The
  driver uses ID 0 for SQL and 1 for the worker. Each side can have
  only one live permit. A host yield does not contact the guard.
  Replay reconstructs FIFO arrivals from releases, priority, submitted
  requests, guard balances, operation intervals and byte transitions.
  It reconciles status counts against server metrics and checks the
  build against the fairness study. Array indices in `decisions`
  follow the same SQL and worker order. `shared_pct` counts the share
  of load time for which the dispatcher held both grants. Each grant
  runs from the admission reply to the start of release. This measures
  simultaneous permits, including time holding pages idle.
* A **completion** is a permit release reply. The load interval is
  half-open. A release exactly at 300 seconds counts toward drain.
  Longest completion gaps include both boundaries, so even a queue
  with no completions has a measurable gap. A bypass counts a grant
  to the other side while both were eligible and neither held a permit.
* Wait runs from queue entry until dispatch. Each 30-second p95 uses
  nearest rank for dispatches in that interval. Pending ages at the
  boundary and the longest observed wait include unfinished waits
  clipped at cutoff. Live requests are counted separately from those
  awaiting dispatch. Drain duration ends when both dispatch threads
  have returned. Remaining queued requests are counted as unfinished.
* `trace` records time, current cgroup charge, anonymous bytes and file
  bytes about every 5 ms. `probes` retains server start and end in
  Unix nanoseconds, cgroup charge, jemalloc held bytes, pool reservation
  and occupied SQL slots. The driver brackets Unix time with monotonic
  nanoseconds twice in `clocks`. Replay rejects an offset spread of
  1 ms or more and includes server samples wholly inside each interval.
  It assumes no hidden wall clock jumps. Both samplers contribute to
  the overall peak through recovery. Thirty-second medians come from
  driver readings. A sampled crossing means growth strictly above
  512 MiB. Short spikes can escape observation.
* `cpu` contains [CPU tick readings](../ahti-size/README.md#cpu-controls-and-pairing)
  around 30-second boundaries. These describe concurrent host activity.
  The live progress file is a monitoring aid. Replay uses event clocks
  for exact boundaries.
* The recovery series gives the median charge in the one second ending
  at each listed time after drain. `idle_growth_mib` uses the last
  reading. Initial charge is specific to each trial. The charge includes
  file cache, server, guard, worker and instrumentation. A decline cannot
  by itself establish which allocator released pages.

## Run locally

Use the [original Linux build and layout](../ahti-size/README.md#run-on-the-original-linux-layout)
and [preflight checks](../ahti-pressure/README.md#live-run). Keep the
driver running through readiness and cleanup.

```sh
python3 -B experiments/ahti-sustained/run_sustained.py
```

Set `run` to the directory printed on the first line. To analyze a
fresh measurement without replacing the archived evidence, run

```sh
out=$(mktemp -d)
mkdir "$out/ahti-sustained" "$out/ahti-fairness"
cp docs/evidence/ahti-fairness/build.json "$out/ahti-fairness/"
cp "$run/build.json" "$out/ahti-sustained/"
gzip -nc "$run/trials.jsonl" > "$out/ahti-sustained/trials.jsonl.gz"
python3 -B experiments/ahti-sustained/replay_sustained.py "$out/ahti-sustained" > "$out/report.json"
python3 -B experiments/ahti-sustained/plot_sustained.py "$out/report.json" > "$out/sustained.svg"
```
