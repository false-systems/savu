# Ahti refill size sweep

[Results](../../docs/ahti-margin-result.md) · [Earlier 384 MiB refills](../ahti-refill/README.md)

## Offline replay

Run at the repository root with Python 3.11+ and sha256sum.

```sh
d=experiments/ahti-margin
e=docs/evidence/ahti-margin
sha256sum --check "$e/manifest.sha256"
python3 -B "$d/test_margin.py"
python3 -B "$d/replay_margin.py" "$e" | cmp - "$e/report.json"
python3 -B "$d/plot_margin.py" "$e" | cmp - "$e/margin.svg"
```

## Load and file changes

Use the [live refill setup](../ahti-refill/README.md#one-absolute-ceiling)
with one private memory-backed file and one million-row Ahti store.
After warmup the scratch thread writes 384 MiB and syncs. One second
later the driver calibrates the shared guard to the service charge
plus 512 MiB. It empties the file and keeps that absolute ceiling
across the entire experiment. Linux limits the service to 6 GiB with
swap disabled. The driver runs outside the service.

Four clients queue identical verified SQL distinct counts, one in
flight at a time with a 224 MiB grant. The worker repeatedly maps,
touches, holds and unmaps 128 MiB of anonymous memory with a separate
grant from the same guard. A release before 30 seconds replenishes
that queue. The dispatcher tries again 25 ms after a refusal or
scheduling yield. Both sides can hold permits at the same time.
Each trial drains outstanding requests, verifies an empty scratch
file and rests for 30 seconds.

In each trial the independent thread writes the requested number of
MiB to the empty file, one MiB per write, then syncs. It starts at
3, 10, 17 and 24 seconds. It truncates the file at 7, 14, 21 and 28
seconds. These are scheduled times. Replay uses actual command clocks.
Each four-second interval includes the write. The writer bypasses
admission and shares the service CPU set with the mapping worker.

| Trial | Policy | First MiB | Second MiB | Third MiB | Fourth MiB |
|---|---|---:|---:|---:|---:|
| 1 | Retry | 384 | 448 | 512 | 576 |
| 2 | Retry | 640 | 704 | 768 | 832 |
| 3 | Alternate | 832 | 768 | 704 | 640 |
| 4 | Alternate | 576 | 512 | 448 | 384 |
| 5 | Alternate | 512 | 576 | 384 | 448 |
| 6 | Alternate | 768 | 832 | 640 | 704 |
| 7 | Retry | 704 | 640 | 832 | 768 |
| 8 | Retry | 448 | 384 | 576 | 512 |

Each size occurs once in each position and twice per scheduler.
The two size ranges run in separate trials. The four observations
per size share the same service and cannot establish a safe maximum.

## Interpreting a crossing

The [refill evidence format](../ahti-refill/README.md#reading-the-evidence)
applies. The two boundary commands in each trial only verify an empty
file. The eight intermediate commands alternate file sizes and
releases. Replay checks file lengths, timing, SQL and storage counters,
worker charges, FIFO jobs, grant balances, CPU and clock coverage.
A size check compares the median shmem reading in the 250 ms before
the write with medians in the 250 ms after sync, before truncation
and after truncation. Changes must be within 32 MiB of the expected
gain, retained gain and zero residual to count as controlled. All
observations are included.

* A pulse covers write start through the instant before truncation.
  A crossing requires at least one sample strictly above the calibrated
  ceiling. A positive `excess_mib` gives the peak overshoot. Negative
  values give the remaining margin with a minus sign.
* Driver readings use their recorded monotonic microsecond timestamp.
  Server probes use the full interval from probe start to finish,
  widened for uncertainty in the wall-to-monotonic clock conversion.
  Replay assumes no hidden clock jumps. Only readings wholly inside
  the pulse count toward that peak. `outside_over` counts other
  over-ceiling readings from dispatch through recovery, including
  probes straddling a boundary.
* `first` gives the earliest completed reading above the ceiling
  and its time span. A permit is live from its grant reply until
  the start of its release. Replay attributes it to this reading
  only when it covers the entire reading. Ambiguous overlaps appear
  under `uncertain`. A live permit need not mean active allocation.
* `held` identifies jobs at write start. `first.live` identifies
  jobs at the crossing. Their timing and FIFO positions distinguish
  existing grants from work admitted during a write. `prior_refusal`
  requires a wait reply after write start and strictly before the
  beginning of the first over-ceiling reading.
* `final_return_ms` uses the last release reply for any grant live
  during the pulse, including replacements. `over_after_returns`
  requires a reading above the ceiling strictly after that reply
  and before truncation. `last_recovery_over_ms` gives the last high
  reading wholly inside the interval from truncation start to the
  next write or cutoff, timed from truncation start.
* All event delays in a pulse start at write start except for
  `resume_ms`, `next_sql_ms` and `next_worker_ms`, which start at
  truncation. `resume_ms` times the next simultaneous permits, zero
  if already shared. `full_grants` counts grant replies from sync
  completion to truncation. `next_below_ms` gives the next separate
  reading at or below the ceiling after a crossing. Neither two high
  readings nor a gap in sampling establishes a continuous overshoot.

## Run locally

Use the [original Linux build and layout](../ahti-size/README.md#run-on-the-original-linux-layout)
and [preflight checks](../ahti-pressure/README.md#live-run). Keep
the driver running through cleanup.

```sh
python3 -B experiments/ahti-margin/run_margin.py
```

Set `run` to the directory printed on the first line. To analyze the new
data without replacing the archive, run

```sh
out=$(mktemp -d)
mkdir "$out/ahti-refill" "$out/ahti-margin"
cp docs/evidence/ahti-refill/build.json "$out/ahti-refill/"
cp "$run/build.json" "$out/ahti-margin/"
gzip -nc "$run/trials.jsonl" > "$out/ahti-margin/trials.jsonl.gz"
python3 -B experiments/ahti-margin/replay_margin.py "$out/ahti-margin" > "$out/ahti-margin/report.json"
python3 -B experiments/ahti-margin/plot_margin.py "$out/ahti-margin" > "$out/margin.svg"
```
