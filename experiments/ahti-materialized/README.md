# Returning a file growth permit after materialization

[Results](../../docs/ahti-materialized-result.md) · [Earlier lifetime policy](../ahti-writer/README.md)

## Offline replay

Use Python 3.11+ and sha256sum at the repository root. Replay reads
all three compressed traces.

```sh
d=experiments/ahti-materialized
e=docs/evidence/ahti-materialized
sha256sum --check "$e/manifest.sha256"
python3 -B "$d/test_materialized.py"
python3 -B "$d/replay_materialized.py" "$e" | cmp - "$e/report.json"
python3 -B "$d/plot_materialized.py" "$e" | cmp - "$e/materialized.svg"
```

## Experiment

Repeat the [same 32 refill targets](../ahti-margin/README.md#load-and-file-changes)
and the [same cooperative workload](../ahti-writer/README.md#what-changed).
One instrumented Ahti service with a million records hosts a mapping
worker, one private memory-backed file and a shared Savu guard.
The two cooperative runs use matching binaries, worker source,
CPU layout, 961.25 MiB guard ceiling, 6 GiB Linux limit and disabled
swap. They run at different times on fresh stores.

Four clients keep SQL work queued, with at most one 224 MiB grant
live. Another worker repeatedly maps, touches, holds and unmaps
128 MiB of anonymous memory. SQL and mapping use either retry or
alternating turns. The writer competes separately under the same
guard lock. It tries at 3, 10, 17 and 24 seconds of each 30-second
trial and truncates at 7, 14, 21 and 28 seconds. No new request
starts after the corresponding deadline. A synchronous append already
underway may finish. Failed reservations back off for up to 25 ms.

### Rule for returning one writer permit

1. Require zero reported shmem before the refill. Request 64 MiB from
   Savu for the next chunk.
2. Use the existing worker to write every byte, sync the file and
   report the exact cumulative length. The command completes before
   the driver polls. There is no deferred append.
3. Require two consecutive service readings at least 5 ms apart
   before the cutoff. In both, shmem must equal the cumulative file
   length and both file and current charge must cover that length.
   A change in total charge alone cannot establish this.
4. Return only that chunk's permit, then ask for the next chunk.
   Keep the file resident until the original truncation time.
   If a grant arrives too late or the charge stays unconfirmed,
   stop asking and keep the permit through truncation.

This is a host policy for a known synchronous writer with no other
intentional shmem consumer in the test service. The readings check
consistency with an expected length. They cannot establish page
ownership, exclude all future growth or serve as a generic release
rule for other operators. The guard implementation is unchanged.

## Measurements and checks

* The archive uses the [writer record layout](../ahti-writer/README.md#what-replay-checks).
  Each refill adds a baseline and an array of observation sequences,
  one per append. Each reading contains monotonic microseconds,
  cgroup current, anonymous, file and shmem bytes. Reads are sequential.
  Confirmation runs on the driver thread, outside the guard lock.
* Replay checks the raw shared balance on every reply, then verifies
  the two original queues and the writer separately. It checks each
  grant ID, file length, append interval, observation order, earliest
  confirming pair and return before the next request. Late grants
  and unconfirmed writes require cleanup before permit return.
* The confirmation delay runs from the worker's append completion
  timestamp through the second matching observation. Return delay
  ends at the guard's release reply. A refill meets the deadline
  when the target length has been written and synced by cutoff.
  Confirmation is checked separately.
* For comparability, peak and crossing summaries use the original
  periodic driver and server streams. Each refill runs from first
  request to truncation start. Trial peaks include drain and recovery.
  The maximum from the extra confirmation readings is reported
  separately. A crossing requires charge strictly above the ceiling.
* The independent driver samples also check the achieved file charge.
  Replay compares maximum shmem after the final append and before
  truncation with the final length. It checks the maximum residual
  100 to 200 ms after truncation. Missing stable samples or a deviation
  above 32 MiB flag that refill. All attempts remain in the comparison.
* Queue progress counts completions and new permits separately.
  The last two seconds of a refill measure progress after the initial
  burst. The count after six chunks starts at completion of the sixth
  append and ends at truncation. Gaps include trial boundaries.
  Recovery is time to simultaneous SQL and worker permits after
  truncation begins. The report retains missing outcomes as null.
* Earlier runs are replayed from their own raw traces. For the two
  cooperative runs, pairs use trial number and position. Policies
  were not randomly interleaved. The confirmation reads add time and
  CPU work. This comparison cannot isolate those costs from the
  effect of the shorter permit lifetime.

## Run locally

Use the [original Linux build and layout](../ahti-size/README.md#run-on-the-original-linux-layout)
and [preflight checks](../ahti-pressure/README.md#live-run). Use the
same guard build as the earlier cooperative study. Keep the driver
running through cleanup.

```sh
sh experiments/ahti-writer/build.sh
python3 -B experiments/ahti-materialized/run_materialized.py
```

Set `run` to the directory printed on the first line. To analyze the new
data alongside the archived runs without replacing them, use

```sh
out=$(mktemp -d)
mkdir "$out/ahti-materialized"
for name in ahti-margin ahti-writer
do
    mkdir "$out/$name"
    cp "docs/evidence/$name/build.json" "docs/evidence/$name/trials.jsonl.gz" "$out/$name/"
done
cp "$run/build.json" "$out/ahti-materialized/"
gzip -nc "$run/trials.jsonl" > "$out/ahti-materialized/trials.jsonl.gz"
python3 -B experiments/ahti-materialized/replay_materialized.py "$out/ahti-materialized" > "$out/ahti-materialized/report.json"
python3 -B experiments/ahti-materialized/plot_materialized.py "$out/ahti-materialized" > "$out/materialized.svg"
```
