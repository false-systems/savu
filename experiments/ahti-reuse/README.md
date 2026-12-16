# Can Ahti use memory left by a previous query?

[Results](../../docs/ahti-reuse-result.md) · [Earlier queue study](../ahti-queue/README.md)

## Offline replay

Use Python 3.11+ and sha256sum from the Savu root.

```sh
k=experiments/ahti-reuse
e=docs/evidence/ahti-reuse
sha256sum --check "$e/manifest.sha256"
python3 -B "$k/test_reuse.py"
python3 -B "$k/evaluate.py" "$e" | cmp - "$e/report.json"
python3 -B "$k/plot.py" "$e/report.json" | cmp - "$e/performance.svg"
```

Replay checks the release, client and guard hashes against earlier runs,
the schedule, storage, client quotas, class assignments, FIFO order,
sample freshness, decision inputs, grant amounts, outstanding permits,
HTTP outcomes against server counters and final health. It uses the
earlier queue study's timing and counter checks. The live client checked
every HTTP 200 against the expected SQL result. The trace contains the
status code and range, so replay relies on that client for correctness.
The guard observes the cgroup hierarchy inside the service. Replay
checks the available bytes reported on a refusal. It cannot reconstruct
the kernel read at the instant of a grant.

## Run locally

Use Linux with a systemd user manager, cgroup v2 memory controls and the
[local prerequisites](../ahti-local/README.md). Prepare the instrumented
`probes` executable using the [release build](../ahti-release/README.md#build).
Reuse the [scale client](../ahti-scale/README.md#run-on-a-fresh-store) and
[queue helper](../ahti-queue/README.md#run-locally) or build them as below.
There is no need to run the earlier benchmarks.

```sh
python3 -B experiments/ahti-scale/client.py ../ahti
sh experiments/ahti-queue/build.sh
python3 -B experiments/ahti-reuse/study.py
```

The driver creates a private directory, generates credentials, selects
ephemeral loopback ports and starts a disposable user service. The helper
shares Ahti's 6 GiB memory limit and zero swap. The dispatcher runs
outside that cgroup. The driver seeds one million occurrences and checks
one heavy query before measurement. Ahti has four SQL slots, a 256 MiB
DataFusion pool and no spill. Every policy runs on the same instrumented
release with the same sampler enabled. Keep the driver alive through its
final count and shutdown. Its first output line names a directory under
`target`. Set `run` to that directory after a successful exit.

```sh
out=$(mktemp -d)
mkdir "$out/ahti-queue" "$out/ahti-release" "$out/ahti-reuse"
cp docs/evidence/ahti-queue/build.json "$out/ahti-queue/"
cp docs/evidence/ahti-release/build.json "$out/ahti-release/"
cp "$run/build.json" "$out/ahti-reuse/"
gzip -n -c "$run/trials.jsonl" > "$out/ahti-reuse/trials.jsonl.gz"
python3 -B experiments/ahti-reuse/evaluate.py "$out/ahti-reuse" > "$out/report.json"
python3 -B experiments/ahti-reuse/plot.py "$out/report.json" > "$out/performance.svg"
```

The replay expects byte-identical binaries. A different build needs
its own provenance and reference hashes.

## What changes between policies

Four clients each send four requests, one outstanding per client. A
client rejoins the FIFO after its response. Heavy queries count distinct
payloads in the first 131,072 records. In mixed bursts, clients 1 and 3
use the first 32,768 records instead. Each policy appears once at each
position within six blocks per workload. The mixed schedule reverses
the heavy order within a block. Workloads alternate which runs first.
Bursts rest for 15 seconds. The driver retries a deferred admission
after a completion or about 25 ms. Queue expiry is 45 seconds. SQL
errors are final.

One and two slots are fixed concurrency controls. The other four policies
use the same Savu `PressureGuard`, with 512 MiB of growth room over
the initial cgroup charge in each burst. Each dispatched job holds
a permit until the HTTP response. Two switches give the four variants.

| Policy | Physical estimate | Logical check |
|---|---|---|
| Original | Fixed by query size | Off |
| Credit | Discount at idle | Off |
| Logical | Fixed by query size | On |
| Reuse | Discount at idle | On |

* The physical estimates are 224 MiB heavy and 64 MiB small, rounded
  up from [single-query measurements](../../docs/evidence/ahti-queue/report.json).
  Both are estimates of growth.
* Credit requires no outstanding permit, occupied SQL slot or reserved
  pool byte. The decision sample must start after the last release.
  Subtract half the smallest of the physical estimate, the increase in
  jemalloc held bytes and the increase in cgroup anonymous bytes.
  Clamp negative credit to zero. Both increases use the start of this
  burst as baseline. Held bytes are resident minus active and can
  include metadata. Reusability depends on allocation size and arena.
* The logical check budgets 144 MiB heavy and 48 MiB small. These
  are experimental choices. Two heavy promises exceed the pool, while
  one heavy and two small fit. Add the new estimate to the larger of
  sampled pool use and the sum of outstanding logical promises. Defer
  if this would exceed the pool. The dispatcher cannot reserve inside
  DataFusion. A waiting heavy job can hold up smaller jobs behind it.

## Evidence format

The gzip file contains one JSON line per burst and a final health record.
Job IDs index the FIFO arrival list. Times are monotonic microseconds
except probe timestamps, decision wall times and release wall times,
which are Unix nanoseconds. Sizes are bytes.

* `trace` records time, Linux current, anonymous and file charge.
  `probes` contains [server samples](../ahti-local/sampler.rs) spanning
  each burst. Each sample records beginning and end, occupied slots,
  collectors, appends, reserved and limit, allocator in-use and threshold,
  jemalloc allocated, resident and held, Linux current and peak, and
  Savu charge and debt. The sampler sleeps 5 ms between reads.
* `baseline` contains held and anonymous bytes. `decisions` records
  monotonic time, wall time, the latest complete probe, current and
  anonymous bytes, and requested bytes. Zero means logical deferral.
  The dispatcher accepts probes up to 100 ms old and aborts if none
  qualify within a second.
* `events` gives time, kind and job ID. Guard replies add pending
  bytes and, for waits, available bytes. Releases also add wall time.
  Each non-release consumes one decision.
* `above_static` counts discounted grants where the preceding client
  charge plus the full estimate exceeded the experimental threshold.
  This approximates when credit mattered. `solo_over` counts discounted
  calls with no overlapping dispatch whose sampled charge rose above
  their estimate from the client reading. Neither measure establishes
  which pages a query reused. `probe_only_waits` counts logical deferrals
  that outstanding estimates alone would have allowed.

Rates divide verified answers by total burst time. Latencies include
queueing. Percentiles use nearest ranks. Idle wait totals the time
from each deferral with zero permits to the next decision. It includes
polling. Peak growth is sampled relative to the guard's starting charge.
Sampling can miss short spikes. The live experiment does not change
Savu's ledger or Ahti's production admission behavior.

Host busy time uses the change in the first eight aggregate CPU tick
counters in `/proc/stat`, excluding idle and I/O wait from busy ticks.
Each `leave_one_out_qps_delta` entry subtracts the second policy's
aggregate rate from the first after removing the corresponding matched
block, ordered from 1 to 6.
