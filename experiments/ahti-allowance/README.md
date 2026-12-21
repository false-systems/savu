# How much space should the host leave for other growth?

[Results](../../docs/ahti-allowance-result.md) · [Earlier experiment](../ahti-materialized/README.md)

## Design

Keep the same experimental ceiling of **961.25 MiB** and the same
[writer and permit return rule](../ahti-materialized/README.md#rule-for-returning-one-writer-permit).
Vary the extra allowance across 0, 1, 4 and 16 MiB. On this service,
the guard deducts 6 GiB minus 961.25 MiB plus that extra allowance.
A request fits when its bytes plus pending promises and observed
charge fit under the resulting working limit.

The helper accepts a new budget only between trials with no live
permits. It constructs a fresh Savu PressureGuard for each trial,
including the controls. Both queues and the file writer share it.
The 6 GiB Linux limit, disabled swap, one-million-row Ahti store and
CPU layout stay fixed for the session.

Each of the eight [workloads](../ahti-margin/README.md#load-and-file-changes)
runs once per allowance before moving on. Each trial has 30 seconds
of load, a queue drain and 30 seconds of recovery. The writer attempts
four refills per trial. Each has four seconds for a sequence of
64 MiB appends. A sync that finishes after cutoff counts only toward
eventual bytes. Each allowance gets 32 targets totaling 19,456 MiB.
Every allowance occupies each position in a block twice. The order
is deterministic. Host activity and background state can change
between trials.

## What replay measures

* Replay validates the calibration, budget replies, trial order,
  raw permit balances, append lengths, confirmations, deadlines,
  queues, storage counters and final health. It pairs each setting
  with the zero allowance by workload and position. Matched byte
  differences use only appends synced by cutoff.
* As in the previous study, periodic driver and server readings
  determine peak charge. A reading must be strictly above 961.25 MiB
  to count as a crossing. Refill windows end at truncation start.
  Whole-trial peaks also include drain and recovery. Peaks from
  confirmation and diagnostic readings are reported separately.
* Each append adds two diagnostic readings, after the grant just
  before sending the command and after receiving the sync reply.
  Each records monotonic start and end in microseconds followed by
  current, anonymous, file, shmem and kernel bytes. These sequential
  reads run outside the guard lock. They add time to every setting.
  They do not determine permit return.
* The change in current charge minus 64 MiB measures service growth
  beyond the chunk. Negative values remain in the sample. Replay
  reports whether SQL or a mapping permit overlapped any part of
  the interval, including the two reads. The interval for each
  permit starts at its grant reply and ends at its release request.
  Unobserved activity can still occur without a live permit.
* An exact match means the two shmem readings equal the old and new
  file lengths. File includes shmem. Replay subtracts anonymous,
  file and kernel changes from the change in current to report a
  residual. The counters can update at different times. This
  decomposition cannot attribute bytes to a particular process.
  Spare space uses the driver's pre-write reading, which follows
  the guard's decision. The near-ceiling subset has no overlapping
  queue permit and at most 16 MiB of space beyond the next chunk.
* For each refusal, replay adds the extra allowance back to reported
  available bytes and compares with the request size. Even if
  available clipped to zero, at most 16 MiB could be recovered.
  This tests that single decision with the same charge and pending
  promises. An earlier grant could change every later decision,
  so retries do not measure lost chunks or missed deadlines.
* In the last two seconds before truncation, replay looks for three
  consecutive events. The mapping worker yields its turn, SQL gets
  refused with zero bytes pending, and the worker yields again.
  At that middle observation, 128 MiB available would have covered
  one mapping. Replay also counts sequences starting after the writer
  stopped requesting chunks. The worker did not call the guard when
  yielding. Its actual admission would require a fresh reading.

## Offline verification

From the repository root with Python 3.11+ and sha256sum, run

```sh
d=experiments/ahti-allowance
e=docs/evidence/ahti-allowance
sha256sum --check "$e/manifest.sha256"
python3 -B "$d/test_allowance.py"
python3 -B "$d/replay_allowance.py" "$e" | cmp - "$e/report.json"
python3 -B "$d/plot_allowance.py" "$e" | cmp - "$e/allowance.svg"
```

## Repeat locally

Use the [original Linux build and layout](../ahti-size/README.md#run-on-the-original-linux-layout)
and [preflight checks](../ahti-pressure/README.md#live-run). Allow
about 36 minutes for the entire sweep. Keep the driver running
through cleanup.

```sh
d=experiments/ahti-allowance
sh "$d/build.sh"
python3 -B "$d/run_allowance.py"
```

Set `run` to the printed directory. Replay into a new directory with

```sh
out=$(mktemp -d)
cp "$run/build.json" "$out/"
gzip -nc "$run/trials.jsonl" > "$out/trials.jsonl.gz"
python3 -B "$d/replay_allowance.py" "$out" > "$out/report.json"
python3 -B "$d/plot_allowance.py" "$out" > "$out/allowance.svg"
```
