# Waiting for a larger mapping while SQL stalls

[Results](../../docs/ahti-patience-result.md) · [Sizing baseline](../ahti-sizing/README.md)

## Decision under test

Keep alternating four SQL clients and one mapping worker. Each SQL
permit covers 224 MiB and each ordinary mapping covers 128 MiB.
A writer requests 64 MiB at a time to fill a memory-backed file.
After the writer finishes, confirms the charge and returns all permits,
the worker can make one extra request in place of yielding to SQL.

1. Look only in the final two seconds before scheduled truncation.
   The immediately preceding call must be a SQL refusal that began
   in this interval after publication. Require zero pending bytes,
   at least 64 MiB available and a reply at most 100 ms old.
2. Start the clock at the first eligible worker turn. If 128 MiB fits,
   request it immediately. Otherwise keep yielding until 0, 600 or
   900 ms have elapsed, depending on policy. On any eligible turn
   with 850 ms or less left, accept the smaller size if needed.
3. Recheck all conditions at each turn. No worker permit is held while
   waiting. Any intervening grant ends the opportunity. There must
   still be at least 750 ms left to request either size. Even a refused
   attempt consumes the one exception. Only a fresh grant from Savu
   authorizes work.

The dispatcher sleeps 25 ms between retries. Eligibility and scheduling
can push an actual request past the nominal wait. The 100 ms between
the fallback trigger and the last permitted start gives retries time.
Neither bound guarantees a timely finish.

We chose the delays by replaying the earlier 128 MiB policy across all
three [sizing archives](../../docs/evidence/ahti-sizing). For each refill
we follow the first eligible stall until a grant, an attempt or the
latest permitted start. We count the first size each policy would ask
for on that sequence. These observations informed the live experiment.
They cannot predict the queue after changing a request.

## Matched trials

Each of two disposable stores starts with a million rows. The Linux
service has a 6 GiB limit and swap disabled. Savu uses a 960.25 MiB
working limit inside a 961.25 MiB experimental ceiling. After shmem
returns to zero, round existing file memory to the nearest MiB and
add enough whole MiB to reach the assigned 128 or 192 MiB target,
with a minimum increment of zero. Hold this separate memory-backed
file through recovery. Require full residency at setup and removal.
The guard sees the full charge. The writer accounts separately for
the known background shmem when checking its own scratch file.

Each store has six blocks. A block runs all three policies against
the same background target and the same rotation of 384, 448, 512
and 576 MiB file requests. Refills start at seconds 3, 10, 17 and
24 of each 30-second load and last four seconds each. Each store
sees all six orders of the policies. Across the two stores, each
target sees each order once and each file size occurs three times
in each position per policy. The order is deterministic.

Other file memory can change during load. Compute the median of
file bytes minus scratch shmem during each refill, retaining the
background increment. Include all trials in the main comparison.
For a sensitivity check, keep a given refill position only if all
three policies are within 8 MiB of their common target.
For whole-trial totals, keep a block only if all four positions pass.

## Measures and checks

Count the size of an extra mapping only if its permit returned before
actual truncation. Also count all mapping sizes at permit return
during refills and across the full load. Each mapping touches one
byte per page and holds the memory for at least one third of a second.
The bytes measure the footprint of completed synthetic jobs. Count
SQL completions during load and response times from enqueue through
permit return including drain. A quiet ending has no SQL or mapping
completion in the two seconds before truncation.

Replay reconstructs the FIFO queues, first eligible turn, intervening
grants, elapsed wait, selected size and one-attempt limit. It reuses
the sizing checks for the guard balance, worker commands and memory,
writer coverage, clocks, responses, recovery and health. Changes in
anonymous and file memory use the first and last driver samples
between the initial turn and the attempt, excluding the attempt.
For Ahti, use only server probes wholly inside the same interval
under both clock offset bounds. With at least two samples from
each source, compare the change in jemalloc resident minus active
bytes with the change in anonymous bytes. Check SQL slot occupancy
and pool reservations in those probes. Sampling alone cannot
attribute a particular page release to the allocator.

We added a split at 96 MiB of initial room after inspecting part
of store 1 and before running store 2. Compare the stores separately.
Also check the subset with enough time at the first opportunity
for the entire nominal wait before the 850 ms fallback trigger.

For each paired difference, resample three complete blocks with
replacement within each of the four store and target combinations.
Repeat 10,000 times with seed 600900. Report the mean difference
across the twelve blocks and the nearest-rank 2.5th and 97.5th
percentiles of resampled means. Report missing values if any pair
is incomplete. These ranges describe sensitivity to the observed
blocks on this host.

## Verify the archived results

Run from the repository root with Python 3.11+ and sha256sum.

```sh
d=experiments/ahti-patience
e=docs/evidence/ahti-patience
sha256sum --check "$e/manifest.sha256"
python3 -B "$d/test_patience.py"
python3 -B "$d/replay_patience.py" "$e" | cmp - "$e/report.json"
python3 -B "$d/plot_patience.py" "$e" | cmp - "$e/patience.svg"
```

## Repeat locally

Use the [original Linux build and layout](../ahti-size/README.md#run-on-the-original-linux-layout)
and [preflight checks](../ahti-pressure/README.md#live-run).
Allow about 40 minutes for both stores including cleanup.

```sh
d=experiments/ahti-patience
sh experiments/ahti-allowance/build.sh
python3 -B "$d/run_patience.py" 1
python3 -B "$d/run_patience.py" 2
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
python3 -B "$d/replay_patience.py" "$out" > "$out/report.json"
python3 -B "$d/plot_patience.py" "$out" > "$out/patience.svg"
```
