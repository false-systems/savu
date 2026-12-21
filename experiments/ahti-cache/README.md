# Ahti scheduling and file cache

[Results](../../docs/ahti-cache-result.md) · [Earlier sustained load](../ahti-sustained/README.md)

## Offline replay

Run from the repository root with Python 3.11+ and sha256sum.

```sh
d=experiments/ahti-cache
e=docs/evidence/ahti-cache
sha256sum --check "$e/manifest.sha256"
python3 -B "$d/test_cache.py"
python3 -B "$d/replay_cache.py" "$e" | cmp - "$e/report.json"
python3 -B "$d/plot_cache.py" "$e/report.json" | cmp - "$e/cache.svg"
```

## What varies

In the [five-minute comparison](../../docs/ahti-sustained-result.md)
the alternating scheduler ran while Linux was releasing file cache.
Here each of four fresh Ahti stores runs all four combinations of
scheduling and release timing. A balanced order puts each combination
in each position once and every ordered pair next to each other once.

| Store | First | Second | Third | Fourth |
|---|---|---|---|---|
| 1 | Retry before | Alternate before | Alternate after | Retry after |
| 2 | Alternate before | Retry after | Retry before | Alternate after |
| 3 | Retry after | Alternate after | Alternate before | Retry before |
| 4 | Alternate after | Retry before | Retry after | Alternate before |

Each store starts with one million rows. To reduce cache left over
from seeding, the driver syncs regular files under the temporary data
directory and issues POSIX_FADV_DONTNEED once per file. It records
the file charge before and two seconds later, warms the query once
and waits 18 seconds. Advice can leave pages resident. There is no
system-wide cache flush.

Before every trial, the worker writes and syncs a 384 MiB temporary
file in the service cgroup. It truncates the file to zero either
**before** or **after** the guard reads its initial cgroup charge.
The guard sets its ceiling to this reading plus 512 MiB. The driver
waits one second after both operations and samples the actual charge
just before starting load. In both cases the scratch file is empty
throughout load. With stable other charges, the available room should
be 512 MiB before and 896 MiB after. The kernel limit stays at 6 GiB
with swap disabled.

We use the [sustained dispatcher](../ahti-sustained/README.md#load-and-drain)
with a 30-second cutoff. Four SQL clients keep one request each
outstanding, served in FIFO order one at a time. Each verified distinct
count asks for 224 MiB. A single worker asks for 128 MiB, touches every
page, holds the mapping for at least 333,333 microseconds and unmaps it.
Both sides request permits from the same guard. Retry allows either side
to try first. Alternate gives the next attempt to the other side when
both are waiting and neither holds a permit. SQL goes first on the
initial tie. Either policy permits overlap. Both sides pause 25 ms
after a refusal or a yield.

A release before cutoff generates another request. The driver drains
outstanding work and observes 30 seconds of recovery before the next
trial. Only releases strictly before cutoff contribute to throughput.

## What replay checks

Each compressed block contains one setup line, four trial lines and
one final readiness and count record. Replay checks the build against
the earlier study, worker source hashes, trial order, storage counters,
[queues, permit balances, clocks and sampling](../ahti-sustained/README.md#measurement).
The live SQL client checks the answer. Replay reconciles the recorded
outcomes with Ahti counters.

The extra `cache` record contains the timing choice and two commands.
Each command gives the operation, start and end in monotonic microseconds
and resulting length in bytes. Readings give time, current, anonymous
and file bytes. The driver reads before priming, immediately after
sync, just before load and after recovery. The first `trace` reading
comes immediately after the guard records its baseline.

* `headroom_mib` subtracts the pre-load charge from the guard ceiling.
  `released_mib` measures file bytes lost between the first trace
  reading and the pre-load reading. `median_release_mib` uses the
  median file charge during load in place of the pre-load reading.
* `file_errors_mib` checks the gain on priming, residual at baseline,
  loss by dispatch, worst deviation during load and residual after
  recovery. Each must be within 32 MiB of its target. These are aggregate
  cgroup counters. Other files can contribute and readings can lag.
* `peak_mib` is sampled growth above the guard baseline through recovery.
  `peak_nonfile_growth_mib` uses just the driver's load samples. It
  measures growth in current minus file bytes relative to the first
  trace reading. This includes anonymous and kernel charges.
* `shared_pct` is time with both permits live as a percentage of load.
  Longest waits include time spent waiting up to cutoff for requests
  still queued then. Completion gaps include both endpoints.

`all_trials` includes every store. `controlled_only` repeats the analysis
using only complete stores where all four trials met the tolerance.
Within a store we subtract retry from alternate at each timing, and
before from after at each policy. The interaction is the change in
the scheduling difference from before to after. Averaging each factor's
two differences shares the interaction equally. Those two averages
sum to alternate after minus retry before. They describe this design
and cannot apportion the earlier five-minute result.

The separate `pilot.jsonl.gz` starts with build metadata and the
original driver, plan and worker sources. It records one block with
a different treatment. The pilot's keep-file controls lost substantial
file charge. Replay reports these diagnostics separately and excludes
all four pilot trials from both estimates.

## Run locally

Use the [original Linux build and CPU layout](../ahti-size/README.md#run-on-the-original-linux-layout)
and [preflight checks](../ahti-pressure/README.md#live-run). The service
needs space for the disposable store and a further 384 MiB scratch file.
Keep the driver running through cleanup.

```sh
python3 -B experiments/ahti-cache/run_cache.py
```

Set `run` to the directory printed on the first line. To analyze the new
blocks alongside the archived pilot and reference build, use a temporary
output directory.

```sh
out=$(mktemp -d)
mkdir "$out/ahti-sustained" "$out/ahti-cache"
cp docs/evidence/ahti-sustained/build.json "$out/ahti-sustained/"
cp docs/evidence/ahti-cache/pilot.jsonl.gz "$out/ahti-cache/"
for i in 1 2 3 4
do
    cp "$run/$i/build.json" "$out/ahti-cache/$i-build.json"
    gzip -nc "$run/$i/trials.jsonl" > "$out/ahti-cache/$i-trials.jsonl.gz"
done
python3 -B experiments/ahti-cache/replay_cache.py "$out/ahti-cache" > "$out/report.json"
python3 -B experiments/ahti-cache/plot_cache.py "$out/report.json" > "$out/cache.svg"
```
