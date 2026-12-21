# Selective waiting for an extra mapping

[Results](../../docs/ahti-selective-result.md) · [Earlier wait study](../ahti-patience/README.md)

## Question

Can the worker spend less time waiting for a 128 MiB mapping while
preserving completed bytes and SQL progress? The earlier study suggested
that a 96 MiB cutoff might distinguish stalls worth waiting through.
We fixed that cutoff before running two new stores. The main comparison
is selective versus fixed waiting. Immediate sizing is a reference for
the cost of both rules.

## What changes

All three policies ask for 128 MiB immediately if it fits. When only
64 MiB fits at the first eligible turn, the policies diverge.

| Initial available bytes | Immediate | Fixed | Selective |
|---|---|---|---|
| 64 MiB to below 96 MiB | Ask for 64 | Wait | Ask for 64 |
| 96 MiB to below 128 MiB | Ask for 64 | Wait | Wait |

The worker uses the exact byte count at the first eligible turn of
each refill. Once it chooses to wait, a later drop below 96 MiB does
not change that decision. Ask for 128 MiB as soon as it fits. Accept
64 MiB on the next eligible turn after 600 ms or with 850 ms or less
remaining. A new refill starts a new decision.

The [timing and eligibility rules](../ahti-patience/README.md#decision-under-test)
are unchanged. Only a worker about to yield after a confirmed file
refill can try the exception. Require a zero-pending SQL refusal
no more than 100 ms old in the final two seconds, at least 64 MiB
available and at least 750 ms left. A grant to another job ends the
stall. Each refill permits one fresh attempt. No permit is held
while waiting and only a fresh grant can start work.

## Workload and analysis

Use the [same matched trial design](../ahti-patience/README.md#matched-trials),
replacing the 900 ms policy with selective waiting. Each of two
disposable million-row Ahti stores runs all six policy orders. A
block holds file order and the target background of 128 or 192 MiB
constant for its three trials. Each trial has four refills of 384,
448, 512 and 576 MiB in a rotating order over 30 seconds. The client
has four SQL requests in circulation. The guard sees the full charge
from Ahti, the 64 MiB file appends and the mapping worker.

Measure all 12 blocks. As a sensitivity check, keep only complete
blocks where all twelve refill medians are within 8 MiB of the
assigned background. Report the two stores and target levels
separately. Compare paired changes per trial using the
[earlier block resampling procedure](../ahti-patience/README.md#measures-and-checks).
These ranges describe variation across the observed blocks on one host.
An interval spanning zero cannot establish equivalence.
For waiting, mapped bytes and SQL count, also report the total
difference after omitting each block in turn, in execution order.

* Sum the time from the first eligible worker turn to its actual
  extra request. Count signals with no subsequent attempt separately.
  The dispatcher continues checking the queue during this time.
  This metric does not measure CPU time or time saved by SQL.
* Count extra mappings that returned their permits before actual
  truncation, all completed mapped MiB during refills and all mapped
  MiB during load. Each job touches every page and holds the mapping
  for at least one third of a second. Mapping bytes measure the
  footprint of completed synthetic jobs.
* Count SQL answers during load. Measure response time from enqueue
  to permit return including drain. Track the next SQL grant after
  the first eligible turn and the first SQL grant after truncation
  separately.
* Replay the queues from raw events, recomputing the selective timer
  from the first eligible observation for each deadline. Reuse the
  earlier checks for FIFO, actual sizes, grant coverage, publication,
  background calibration, store health and memory samples.

## What happened after the extra job?

After inspecting store 1, we added an exploratory check for both
stores. Measure the gap from the extra mapping's permit return to
the earlier of actual truncation and the next SQL grant. Use zero
when SQL resumed during the mapping or the mapping finished late.
Separately, look for the first worker yield after that return
preceded directly by a fresh SQL refusal with zero pending, at
least 64 MiB free and at least 750 ms to scheduled truncation.
Stop at any intervening grant. This describes the observed schedule.
The one-attempt rule stayed in force. No second request was made.

## Verify the archived results

The first attempt at store 2 failed the inherited clock check.
Its sixth trial had a 27.993 s change in the offset between wall
and monotonic time. The limit is 1 ms. We excluded that entire
store and repeated its full order on a fresh one. The archived
failing trial under `excluded/` is a regression test. The report
reads only `store1/` and `store2/`.

Run from the repository root with Python 3.11+ and sha256sum.

```sh
d=experiments/ahti-selective
e=docs/evidence/ahti-selective
sha256sum --check "$e/manifest.sha256"
python3 -B "$d/test_selective.py"
python3 -B "$d/replay_selective.py" "$e" | cmp - "$e/report.json"
python3 -B "$d/plot_selective.py" "$e" | cmp - "$e/selective.svg"
```

## Repeat locally

Use the [original Linux build and layout](../ahti-size/README.md#run-on-the-original-linux-layout)
and [preflight checks](../ahti-pressure/README.md#live-run).
Allow about 40 minutes for both stores including cleanup.

```sh
d=experiments/ahti-selective
sh experiments/ahti-allowance/build.sh
python3 -B "$d/run_selective.py" 1
python3 -B "$d/run_selective.py" 2
```

Set `first` and `second` to the respective printed directories.

```sh
out=$(mktemp -d)
i=0
for run in "$first" "$second"
do
    i=$((i+1))
    mkdir "$out/store$i"
    cp "$run/build.json" "$out/store$i/"
    gzip -nc "$run/trials.jsonl" > "$out/store$i/trials.jsonl.gz"
done
python3 -B "$d/replay_selective.py" "$out" > "$out/report.json"
python3 -B "$d/plot_selective.py" "$out" > "$out/selective.svg"
```
