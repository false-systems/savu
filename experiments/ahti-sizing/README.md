# Mapping size under controlled file pressure

[Results](../../docs/ahti-sizing-result.md) · [Scheduling baseline](../ahti-backfill/README.md)

## What is the unit of work?

One job creates a private anonymous mapping, touches one byte in
every page, holds the mapping for at least one third of a second
and closes it. The main measure is the sum of **completed mapping
sizes** in each 30-second load interval. Replay matches each grant
to the actual worker command, checks the process's anonymous memory
before and after touching and unmapping, and counts the bytes once
at permit return. This measures a synthetic memory footprint.
It does not measure storage or scan throughput. In particular,
two 64 MiB jobs pay the minimum hold time twice.

Report the same measure during the four refill windows and in their
last two seconds. A mapping may have started before a window. Separate
the bytes from extra jobs that actually finished before truncation.
Count SQL answers during load, pooled SQL response times including
drain, file bytes synced by cutoff and peak service charge. Occupancy
is the fraction of load time between guard grant replies and release
requests. Shared occupancy requires both SQL and mapping permits.

## Policies

Reuse the [timed exception](../ahti-backfill/README.md#three-scheduling-policies).
One SQL request can hold 224 MiB and one mapping can hold its
granted size. Four clients keep SQL queued. The 64 MiB file writer,
memory checks and CPU layout are unchanged.

| Name in archive | Ordinary mapping | Timed exception |
|---|---:|---|
| large | 128 MiB | Ask only when 128 MiB fits |
| small_extra | 128 MiB | Ask for 64 MiB when it fits |
| adaptive | 128 MiB | Ask for 128 MiB if it fits, otherwise 64 MiB if it fits |
| small_all | 64 MiB | Ask for 64 MiB when it fits |

An exception can replace a worker yield only after the writer
finishes, confirms all charge and returns all its permits. The last
event must be a refusal of SQL with no pending bytes. The refusal
request must start in the final two seconds, its reply must be at
most 100 ms old and the worker request must start with at least
750 ms left. A fresh call to Savu decides whether the job may run.
A refused attempt also consumes the one exception. The adaptive
policy acts on the first eligible opportunity. It cannot know
whether 128 MiB will fit later.

## Two kinds of background memory

Each disposable service has a fresh million-row Ahti store, a
6 GiB Linux limit, disabled swap, a 961.25 MiB experimental ceiling
and a 1 MiB extra allowance. The working limit is 960.25 MiB.
A background file is created before load, held through drain and
recovery and truncated before the next trial. Its pages are already
charged when admission starts.

### Two stores with reclaimable file pages

Before each trial, sample file minus shmem and add enough whole
MiB of ordinary file data to approach 128, 192 or 256 MiB, rounding
to the nearest MiB and adding zero if already above target. Write
and sync a private temporary file. Use mincore to count its resident
pages at setup and again before truncation. Clean pages may be
reclaimed. Keep partial residency in the assigned group.

During each refill, report the median and range of service file
bytes minus shmem. The only intentional shmem is the scratch file.
The two counters are read together but may reflect different update
times. The sensitivity comparison retains a matched size only if
all four policies have median background within 8 MiB of target.
For the whole-trial sensitivity comparison all four refills must
pass for all four policies. This diagnostic was added after observing
reclaim. The primary comparison includes every attempt.

Each store has six blocks, two per background. Each block runs all
four policies in a balanced order with the same four file requests.
Each background sees all four rotations of 384, 448, 512 and 576 MiB
and all four policy positions across the stores. Each policy has 12
trials and 48 refills. The schedule is deterministic.

Compare totals and matched per-trial differences. For each of six
store-by-background combinations, take the two complete four-policy
blocks and draw two with replacement. Enumerate all 4,096 combinations
of these ordered draws. Report the nearest-rank 2.5th and 97.5th
percentiles of the mean changes across the 12 draws. These ranges
measure sensitivity to these blocks. The two stores share a host and
trial order can matter. The ranges cannot describe variation across
an independent fleet.

### Separate store with fixed resident increments

After observing reclaim we added a check on a third store. Repeat
three four-policy blocks with a separate memory-backed file holding
exactly 64, 128 or 192 MiB in addition to the service's own file
memory. These are fixed increments. Total background can still vary.
Require full residency at both checks and verify the shmem baseline
before each trial and after removal.

The writer subtracts the known increment only from its shmem checks.
Total service charge and file bytes always include the increment.
Raw counters are restored in the archive. Replay verifies the
baseline and repeats that subtraction. Thus reported file minus
scratch includes the extra file. The guard sees the original cgroup
in all three stores. Keep this check separate from the primary
comparison. There is only one matched block at each increment.

## Validation

Replay checks the order, targets, residency readings, shared guard
balance, exact scheduling decisions, FIFO jobs, publication time,
exception log, file confirmations, clocks, query outcomes, storage
counters, recovery and health. Only the queue audit is replaced
to handle variable grants. Python 3.11+ and sha256sum suffice for
offline verification from the repository root.

```sh
d=experiments/ahti-sizing
e=docs/evidence/ahti-sizing
sha256sum --check "$e/manifest.sha256"
python3 -B "$d/test_sizing.py"
python3 -B "$d/replay_sizing.py" "$e" | cmp - "$e/report.json"
python3 -B "$d/plot_sizing.py" "$e" | cmp - "$e/sizing.svg"
```

## Repeat locally

Use the [original Linux build and layout](../ahti-size/README.md#run-on-the-original-linux-layout)
and [preflight checks](../ahti-pressure/README.md#live-run). Use the
workspace filesystem for the ordinary files. Allow about 70 minutes
for the three sequential runs including cleanup.

```sh
d=experiments/ahti-sizing
sh experiments/ahti-allowance/build.sh
python3 -B "$d/run_sizing.py" 1
python3 -B "$d/run_sizing.py" 2
python3 -B "$d/run_stable.py"
```

Set `first`, `second` and `third` to the respective printed directories.

```sh
out=$(mktemp -d)
i=0
for run in "$first" "$second" "$third"
do
    i=$((i+1))
    mkdir "$out/store$i"
    cp "$run/build.json" "$out/store$i/"
    gzip -nc "$run/trials.jsonl" > "$out/store$i/trials.jsonl.gz"
done
python3 -B "$d/replay_sizing.py" "$out" > "$out/report.json"
python3 -B "$d/plot_sizing.py" "$out" > "$out/sizing.svg"
```
