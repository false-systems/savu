# How much disposable scratch should a writer release?

This experiment compares three host decisions on the same
[progressive release workload](../ahti-progressive/README.md).
The guard, admission order, 224 MiB SQL request, mapping sizes,
file growth, budget and original cutoff stay unchanged.

## Decisions

One second before cutoff, a writer with a fully published synthetic
file takes a snapshot of the dispatcher event prefix under its lock.
The latest SQL refusal must be at most 100 ms old with zero pending
bytes and no subsequent grant to any party. The gap is 224 MiB
minus the available bytes in that refusal.

| Policy | Disposable suffix released |
|---|---|
| Fixed | 128 MiB at every ready file, regardless of demand |
| Chunk | Round the gap up to the nearest 64 MiB |
| Page | Round the gap up to the nearest 4 KiB |

The two adaptive policies retain the entire file when the signal is
missing or the gap exceeds 128 MiB. A zero-byte trim still checks the
retained boundary. A late publication skips the command in every arm.
Only the private synthetic memfd can shrink. The worker checks its
length and last retained page against the original repeating block.

The dispatcher unlocks before the command. A concurrent grant can
change demand while the worker is trimming. No advance credit goes
to the queue. A new request must still pass the ordinary Savu check.
Replay reconstructs the choice from the exact prefix, then uses
the [same grant and completion clocks](../ahti-progressive/README.md)
as the preceding study. All assigned refills count, including no-ops
and late publications. The first grant can arrive after cutoff.

## CPU controls and measurements

Run two fresh million-row stores sequentially. In each store, exercise
all six policy orders in six blocks. A block comprises three 30-second
loads with the same background target and order of four refill sizes.
Across stores each target sees every policy order once.

* Pin the service to CPUs 4–7 and the driver to 0 and 3. Monitor those
  groups and their SMT siblings (8, 11, 12–15). Verify the masks at
  sampling time. Subtract service and driver CPU time from busy ticks
  on their respective masks using the existing size experiment method.
* Before each trial, wait for a one-second interval with at most 15%
  competing use in every group. Record each attempt. After 30 attempts
  retain the trial and flag a busy start. Check for service throttling
  over each load. Affinity does not reserve the cores exclusively.
* Keep all trials. Separately report whole blocks where every start
  passed, the busiest group averaged at most 15% for each load and
  those three percentages spanned at most five points. Count answers
  in the opening six seconds as a check for baseline imbalance.
* Compare total discarded MiB, new SQL finishes before cutoff,
  time to grant, full-load SQL answers and mapped MiB. Resample
  whole blocks within each store and target 10,000 times using
  the preceding study's seed and paired mean estimator.
* Inspect the first SQL reservation starting after trim and ending
  before cutoff with no intervening grant. Compare remaining deficits
  after page and chunk rounding. This diagnostic can miss grants during
  truncation. Also compare refill positions where all three decisions
  had a fresh gap within the cap. These subsets depend on prior work.

## Verify the archive

From the repository root with Python 3.11+ and sha256sum, run

```sh
d=experiments/ahti-deficit
e=docs/evidence/ahti-deficit
sha256sum --check "$e/manifest.sha256"
python3 -B "$d/test_deficit.py"
python3 -B "$d/replay_deficit.py" "$e" | cmp - "$e/report.json"
python3 -B "$d/plot_deficit.py" "$e" | cmp - "$e/deficit.svg"
```

## Repeat locally

Use the [original Linux build](../ahti-size/README.md#run-on-the-original-linux-layout)
and [service preflight](../ahti-pressure/README.md#live-run). The live
worker requires 4 KiB pages. Allow about 45–65 minutes for both stores.

```sh
d=experiments/ahti-deficit
sh experiments/ahti-allowance/build.sh
python3 -B "$d/run_deficit.py" 1
python3 -B "$d/run_deficit.py" 2
```

Set `first` and `second` to the respective completed output directories.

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
python3 -B "$d/replay_deficit.py" "$out" > "$out/report.json"
python3 -B "$d/plot_deficit.py" "$out" > "$out/deficit.svg"
```

## Exploratory check with identical observations

We added this diagnostic after seeing widely varying CPU use in the
first block. For each ready file, take the last two SQL refusals in
the 100 ms before the decision. Both must start after publication,
show zero pending bytes and have no intervening or subsequent grant.
Keep the pair when the first shortage fits the cap. Calculate each
policy's size on the first observation. Test whether that amount
would cover the second shortage if every byte were returned immediately
and everything else stayed fixed. Also add 64 KiB through 16 MiB to
the page policy, always capped at 128 MiB. A zero available reading
can hide deeper pressure, but the cap cannot cover 224 MiB anyway.

This measures sensitivity to changing charge on identical observations.
It cannot predict actual reclamation, CPU scheduling, new grants or
finished work. It uses no information from after the live command.

After store 1 had no qualifying three-way block, we also compared
each adaptive policy to fixed within its original block using the
same CPU limits for just those two trials. Report these pairs
separately. Their sample sizes can differ.
