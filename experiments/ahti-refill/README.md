# Ahti under live file release and refill

[Findings](../../docs/ahti-refill-result.md) · [Earlier baseline comparison](../ahti-cache/README.md)

## Offline replay

Use Python 3.11+ and sha256sum at the repository root.

```sh
d=experiments/ahti-refill
e=docs/evidence/ahti-refill
sha256sum --check "$e/manifest.sha256"
python3 -B "$d/test_refill.py"
python3 -B "$d/replay_refill.py" "$e" | cmp - "$e/report.json"
python3 -B "$d/plot_refill.py" "$e" | cmp - "$e/refill.svg"
```

## One absolute ceiling

A single temporary Linux service runs instrumented Ahti, a Savu guard
and a Python worker. It has a 6 GiB kernel limit with swap disabled.
The driver seeds a million rows, advises away disposable store cache
as in the [previous experiment](../ahti-cache/README.md#what-varies),
warms the query once and waits 18 seconds.

After the service startup check, the driver writes and syncs a 384 MiB
memory-backed file and waits one second. It sends the guard one
calibration command. The ceiling is this cgroup charge plus 512 MiB.
It truncates the file. The same guard and ceiling serve all eight trials.

Each trial uses either this memory-backed file (Linux memfd) or an
ordinary temporary file in the service directory. Before dispatch the
worker writes 384 MiB, syncs and waits for the driver. The driver
allows one second to settle. At 5 and 17 seconds it requests truncation
to zero. At 10 and 22 seconds it requests a full rewrite and sync.
The scratch thread uses a dedicated socket and runs independently of
the permit protocol. It shares a process and CPU set with the mapping
worker. The file changes have no permits.

| Trial | Scheduling | File |
|---|---|---|
| 1 and 8 | Retry | Memory |
| 2 and 7 | Alternate | Memory |
| 3 and 6 | Alternate | Disk |
| 4 and 5 | Retry | Disk |

The second half reverses the order. The design balances linear time
trends. File type and time in the middle of the run remain confounded.
All 16 cycles share one store and machine.

The [sustained dispatcher](../ahti-sustained/README.md#load-and-drain)
keeps four SQL requests and one mapping request outstanding. One SQL
call at a time counts 131,072 distinct payloads with a 224 MiB grant.
The worker touches 128 MiB of anonymous memory, holds it for at least
333,333 microseconds and unmaps it. The two sides can overlap.
Retry permits either side to try first. Alternate prioritizes the
other side when both are eligible and neither has a live grant.
A refusal or yield incurs a 25 ms pause. At 30 seconds the driver
stops replenishing queues, drains outstanding work, empties the file
and observes 30 seconds of recovery.

## Reading the evidence

The archive contains a calibration record, eight trial records and a
final readiness, row count and counter check. The replay verifies the
build, calibration and command order, storage and SQL counters, and
[queue and permit histories](../ahti-sustained/README.md#measurement).
The client verifies values live. The archive records the HTTP status
of each call. Cgroup counters are service-wide. Clock units are
monotonic microseconds apart from server probes and clock brackets
in nanoseconds. Sizes are bytes unless indicated otherwise.

* Scratch commands give backing type, action, start, end and resulting
  file length. In the report `drop` means release and `prime` means
  refill. The phase runs from command start to the next command start
  or cutoff, excluding the right boundary. The two release phases
  each last about five seconds. The refill phases last about seven
  and eight seconds. `settled` starts at command completion instead.
* Driver samples give time, current, anonymous, file and shmem bytes.
  The memory-backed proxy uses shmem and the disk proxy uses file
  minus shmem. `change_mib` compares the median in the 250 ms before
  command start with the median in the 250 ms after completion.
  `on_target` allows 32 MiB on either side of the expected change.
  Counter lag, reclaim and unrelated files may affect this measure.
  All observations remain in the main summaries.
* `first_grant_ms` times the next new admission reply on that side.
  `first_shared_ms` times the first instant both permits are held.
  It is zero if both were already held. Permits run from the grant
  reply to the start of release. Missing responses are null and
  excluded from distributions, which report their sample counts.
* `first_wait_ms` times the first insufficient-headroom reply.
  `attempts` uses reservation calls started during the phase and
  excludes host yields. The first refused round trip measures the
  interval from sending that reservation to its reply, including
  local socket and scheduling time. `after_command` applies the
  same rule starting at the end of the scratch command.
* `refusals` counts all wait replies. `deferred` counts queue entries
  receiving one or more such replies in a phase, keyed by side and
  FIFO position. A request can appear in more than one phase.
  `active` identifies HTTP calls and mapping operations in progress
  at command start. It records their status and time to permit return.
* The per-trial peak combines driver readings and server samples
  through recovery. A crossing is strictly above the calibrated
  ceiling. Per-transition peaks and the plot use driver samples.
  The plot takes one peak per 50 ms interval. Short spikes can
  escape observation.

## Run locally

Use the [original Linux build and CPU layout](../ahti-size/README.md#run-on-the-original-linux-layout)
and [preflight checks](../ahti-pressure/README.md#live-run).
Keep the driver running through cleanup.

```sh
python3 -B experiments/ahti-refill/run_refill.py
```

Set `run` to the directory printed on the first line. To analyze the new
data without replacing the archive, use a temporary directory.

```sh
out=$(mktemp -d)
mkdir "$out/ahti-cache" "$out/ahti-refill"
cp docs/evidence/ahti-cache/1-build.json "$out/ahti-cache/"
cp "$run/build.json" "$out/ahti-refill/"
gzip -nc "$run/trials.jsonl" > "$out/ahti-refill/trials.jsonl.gz"
python3 -B experiments/ahti-refill/replay_refill.py "$out/ahti-refill" > "$out/ahti-refill/report.json"
python3 -B experiments/ahti-refill/plot_refill.py "$out/ahti-refill" > "$out/refill.svg"
```
