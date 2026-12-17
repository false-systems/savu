# Chunked allocation under the shared Savu guard

[Results](../../docs/ahti-chunks-result.md) · [Earlier cooperative study](../ahti-coop/README.md)

## Replay

From the repository root with Python 3.11+ and sha256sum, run

```sh
d=experiments/ahti-chunks
e=docs/evidence/ahti-chunks
sha256sum --check "$e/manifest.sha256"
python3 -B "$d/test_chunks.py"
python3 -B "$d/replay_chunks.py" "$e" | cmp - "$e/report.json"
python3 -B "$d/plot_chunks.py" "$e" | cmp - "$e/timeline.svg"
```

The [cooperative harness](../ahti-coop/run_coop.py) supplies the fixed
SQL guard, clients, measurement loop, CPU layout and temporary service.
The worker uses the same [mapping process](../ahti-pressure/worker.py)
and guard socket as before. The [driver](run_chunks.py) substitutes the
schedule and worker loop and saves the instrumented server's probes.

## Live run

Use the [original Linux layout](../ahti-size/README.md#run-on-the-original-linux-layout)
and [host preflight](../ahti-pressure/README.md#live-run). The driver
creates a disposable one-million-row Ahti store and a systemd user
service with a 6 GiB limit and swap disabled. Keep it running through
the final readiness and row count checks.

```sh
python3 -B experiments/ahti-chunks/run_chunks.py
```

Set `run` to the printed directory. To analyze the new evidence separately, run

```sh
out=$(mktemp -d)
mkdir "$out/ahti-chunks" "$out/ahti-coop"
cp docs/evidence/ahti-coop/build.json "$out/ahti-coop/"
cp "$run/build.json" "$out/ahti-chunks/"
gzip -nc "$run/trials.jsonl" > "$out/ahti-chunks/trials.jsonl.gz"
python3 -B experiments/ahti-chunks/replay_chunks.py "$out/ahti-chunks" > "$out/report.json"
python3 -B experiments/ahti-chunks/plot_chunks.py "$out/ahti-chunks" > "$out/timeline.svg"
```

## Four treatments

Four blocks each run every combination of two arrival times and two
allocation sizes. Each treatment occupies every position once and
follows every other treatment once within blocks. There is a 15-second
rest after every burst.

* The worker becomes eligible at burst start or one second later.
  SQL and the worker retry independently after 25 ms on refusal.
  Neither gets priority. The two starting threads can reach the guard
  at different times.
* A worker gets one 384 MiB grant or three successive 128 MiB grants.
  It creates a private anonymous mapping and writes one byte per page.
  It holds each permit through unmapping and releases it before asking
  again. The total nominal hold is one second per burst, split evenly
  across the mappings. Scheduling, mapping and closing take extra time.
  The earlier study's hold through the five-second mark is removed
  from both arms. Five seconds remains a progress checkpoint.
* All 16 SQL calls count distinct payloads across 131,072 records.
  Four closed-loop clients each have four calls. The dispatcher
  requests 224 MiB per SQL call until its HTTP response. Two 144 MiB
  logical estimates would exceed the 256 MiB SQL pool, so it issues
  SQL serially. The same guard handles all physical requests using a
  512 MiB growth budget above each burst's initial Linux cgroup charge.
  New requests stop after 45 seconds. In-flight work drains.

## Reading the evidence

Each line of `trials.jsonl.gz` holds a [cooperative trial](../ahti-coop/README.md#evidence)
except the final health record. `moves` alternates load and unload, and
worker ID 16 appears once per permit lifetime plus any retries.
Replay checks grants, releases, FIFO timing, worker anonymous bytes,
storage stability, response counts, service identities and memory events.
The live client checks actual SQL results. The traces retain statuses.

* Worker wait sums the intervals from eligibility to the first grant
  reply, then from each release reply to the next grant reply. It
  includes retries, scheduling and guard communication. Worker elapsed
  time ends when the final mapping closes. SQL queue times run from
  each client's arrival until dispatch.
* `trace` samples the Linux cgroup roughly every 5 ms.
  `probes` contains [server readings](../ahti-reuse/README.md#evidence-format)
  including collector counts and cgroup charge. Peak growth uses the
  larger sampled rise across driver and in-burst server readings.
  Shorter peaks may escape both samplers.
* The driver and worker use monotonic microseconds. Server probes use
  Unix nanoseconds. Each of the two `clocks` readings brackets a Unix
  timestamp with monotonic timestamps in nanoseconds. Replay uses
  both to bound the clock offset and rejects a spread of 1 ms or more.
  This assumes no undetected mid-burst wall clock jump.
* An overlap sample requires a positive Ahti collector count, the
  complete probe interval inside both the HTTP request and the worker's
  mapping and page-touch interval, and 1 ms of margin on each side.
  The worker records start just before mmap and end after its last page
  write. Holding fully touched pages is measured separately. HTTP
  overlap alone cannot establish collection. A collector sample cannot
  establish simultaneous CPU instructions or measure progress in rows.

`interrupted.jsonl.gz` preserves an earlier interrupted run. Its first
line records build metadata and exit code 143, followed by the ten
completed bursts. It is excluded from the main report.
