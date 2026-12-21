# Ahti with a cooperative file writer

[Results](../../docs/ahti-writer-result.md) · [Independent size sweep](../ahti-margin/README.md)

## Offline replay

Use Python 3.11+ and sha256sum at the repository root. Replay reads
both the independent and cooperative compressed traces.

```sh
d=experiments/ahti-writer
e=docs/evidence/ahti-writer
sha256sum --check "$e/manifest.sha256"
python3 -B "$d/test_writer.py"
python3 -B "$d/replay_writer.py" "$e" | cmp - "$e/report.json"
python3 -B "$d/plot_writer.py" "$e" | cmp - "$e/writer.svg"
```

## What changed

Repeat the [32 independent refill targets](../ahti-margin/README.md#load-and-file-changes)
in the same order. Four SQL clients keep one request each outstanding,
with one in flight at a time. A second queue maps, touches, holds
and releases 128 MiB of anonymous memory. Both queues use the same
Savu guard as the file writer. SQL asks for 224 MiB per distinct
count. The worker asks for 128 MiB per mapping.

The earlier run calibrated an absolute ceiling of 961.25 MiB. The
[build script](build.sh) compiles the original queue helper with the
allowance set to 6 GiB minus that ceiling. This keeps the same ceiling
despite different startup charges. The unmodified Savu library reads
the cgroup on every reservation. Linux enforces a separate 6 GiB limit
with swap disabled.

After the original 384 MiB calibration write and cleanup, the file
starts empty. The writer attempts a refill at 3, 10, 17 and 24 seconds
of each 30-second trial. It requests a **64 MiB permit** before each
append, writes one MiB at a time and syncs the memory-backed file.
It retains each permit until the scratch thread has truncated the
file to zero. This deliberately conservative lifetime keeps written
bytes in the pending total even after Linux charges them to the
service. The writer competes for admission independently of the
retry or alternating policy used between SQL and the mapping worker.
All three use one lock for guard commands. File I/O happens outside
that lock.

Each refusal sleeps up to 25 ms before retry. The writer stops asking
for grants at 7, 14, 21 and 28 seconds. An in-progress write can finish
after the deadline. The report distinguishes completion from completion
by the deadline. A grant that arrives too late to start a write is
released unused after cleanup. At each deadline the writer truncates
even a partial file and returns all of its permits. Bytes written
measure work done on the temporary file. Only a complete refill meets
the target. There is no durable output.

## What replay checks

* The [refill archive format](../ahti-refill/README.md#reading-the-evidence)
  applies. The cooperative refill record contains start time, deadline,
  target in bytes, all completed append replies with cumulative file
  lengths, and end time. The following record is the truncation.
* SQL uses permit ID 0, the mapping worker uses 1 and the file uses
  consecutive IDs from 2. Replay validates the clock order and raw
  pending total across all holders before subtracting the file permits
  for the two-queue replay. This checks FIFO arrivals, policy decisions,
  grant ownership, mapping lifetime, cutoff, drain, storage and server
  counters. The live client checked answer values.
* Each append must have a matching grant before it starts. Earlier
  chunks must finish before another reservation. Every writer release
  must follow truncation. All three sides must balance by trial end.
  The original study used a single independent write instead.
* File charge compares cgroup shmem with the file length 250 ms before
  truncation, using the median over the next 100 ms. Replay checks
  the residual starting 100 ms after truncation finishes. A deviation
  beyond 32 MiB flags the observation. The comparison retains all
  attempts. The optional diagnostic one second before truncation uses
  the last driver sample at or before that time and the recorded grant
  intervals. It approximates the room left for growth. It cannot
  reconstruct the exact cgroup observation inside a guard call.
* Refills run from the first request (independent write start in the
  earlier study) until truncation starts. A crossing needs a reading
  strictly above the ceiling. The [clock and sampling rules](../ahti-margin/README.md#interpreting-a-crossing)
  apply. The per-trial peak also includes drain and recovery.
* Progress counts release replies before cutoff. A completion inside
  a refill can come from an earlier grant. Replay counts new grants
  separately and checks the final two seconds of each refill for
  completions. Longest gaps include both boundaries of each trial.
  Resume time starts at truncation and ends when both original queues
  have permits, or is zero if both already do. An unobserved event is
  null and excluded from the corresponding distribution.

## Replaying individual refusals

The cooperative report's `audit` covers the interval after the last
append and before truncation. It counts only calls wholly inside
that interval. Each trial and refill has its own breakdown under
`pulses[].audit`. The two-queue projection is used only for the
scheduler checks. The audit reads original guard replies.

Let `R` be the kernel headroom after the configured allowance,
`P` all pending promises and `A = max(0, R - P)` the available value
returned in a refusal. If `A > 0`, removing `k` held writer permits
with everything else unchanged yields exactly `A + k * 64 MiB`.
Replay finds the smallest whole number of completed permits that
would make the request fit. At zero, the exact difference cannot be
identified. Replay does not credit those refusals.

A decision counts as `verified` when the arithmetic permits the
request and the nearest driver readings before and after the call,
plus all readings in between, show shmem equal to the completed
file length. All those readings must lie between the final write
and truncation. These samples corroborate the charge without
establishing page ownership. Repeated attempts for the same request
count separately in decision totals and only once in refill counts.
The example uses the last three consecutive qualifying refusals,
one per queue with identical available room and only file permits held.

For append deltas, the nearest driver readings strictly before write
start and after sync must exclude adjacent file operations. Of 191
appends, 171 could be isolated and 143 showed exactly one chunk of
additional shmem. Replay compares the total charge change between
those same readings. Other queues are free to allocate or release
memory during this interval.

## Run locally

Use the [original Linux build and CPU layout](../ahti-size/README.md#run-on-the-original-linux-layout)
and [preflight checks](../ahti-pressure/README.md#live-run). Keep the
driver running through cleanup.

```sh
sh experiments/ahti-writer/build.sh
python3 -B experiments/ahti-writer/run_writer.py
```

Set `run` to the directory printed on the first line. To analyze the
new run alongside the original independent sweep, use a temporary
directory.

```sh
out=$(mktemp -d)
mkdir "$out/ahti-margin" "$out/ahti-writer"
cp docs/evidence/ahti-margin/build.json docs/evidence/ahti-margin/trials.jsonl.gz "$out/ahti-margin/"
cp "$run/build.json" "$out/ahti-writer/"
gzip -nc "$run/trials.jsonl" > "$out/ahti-writer/trials.jsonl.gz"
python3 -B experiments/ahti-writer/replay_writer.py "$out/ahti-writer" > "$out/ahti-writer/report.json"
python3 -B experiments/ahti-writer/plot_writer.py "$out/ahti-writer" > "$out/writer.svg"
```
