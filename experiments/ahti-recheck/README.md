# Should a permit return trigger a new scratch decision?

This narrows the [deficit experiment](../ahti-deficit/README.md)
to a single SQL waiter, a disposable 512 MiB file and at most one
64 MiB competing mapping. It tests a one-second deadline. It does
not measure throughput under continuous arrivals.

## Two independent choices

Every policy makes ordinary SQL reservation calls, including a
fresh call as soon as the mapping's permit returns. Only the
decision to discard scratch changes.

| Policy | When scratch can shrink | Size |
|---|---|---|
| `once` | Initial refusal only | Page ceiling of the shortage |
| `once_pad` | Initial refusal only | Same plus 256 KiB |
| `return` | Initial refusal or first refusal after return | Page ceiling |
| `return_pad` | Initial refusal or first refusal after return | Same plus 256 KiB |

A positive amount requires the just-completed SQL refusal to have
zero pending bytes, a shortage at most 128 MiB and at least 100 ms
remaining. The total including padding is capped at 128 MiB. A
pending refusal never causes a trim. A zero-byte command exercises
the same control socket and retained-page check. The worker accepts
at most one trim before the original file release. No discarded
bytes are credited to the queue. Each SQL job must independently
receive a 224 MiB grant.

## Live sequence

1. Seed each of two fresh million-row stores. Keep the existing 6 GiB
   service limit, disabled swap, 960.25 MiB working limit and 961.25
   MiB experimental ceiling. Verify the service build, guard response
   and initial calibration. Use the existing synthetic scratch worker.
2. Within each store run twelve blocks of four windows. Each block
   tries all four policies in a balanced order. Each combination of
   target shortage and hold time occurs four times across stores,
   with every policy in every position once.
3. Before each window measure current charge. Add up to 256 MiB of
   memory-backed background to target a shortage after the file is
   full. This setup precedes the measured SQL race. It can only add
   charge. Prior query memory and ongoing reclamation can move the
   actual shortage away from target. Use the observed refusal for
   every sizing decision.
4. Publish eight 64 MiB chunks. Each needs its own grant, synchronous
   append and two matching shmem readings at least 5 ms apart before
   returning the grant. Where scheduled, reserve, map and touch an
   additional 64 MiB before the first SQL attempt.
5. Start the one-second clock. For an outstanding mapping, verify
   the first SQL attempt waits. Request unmapping after 200 or 450 ms,
   return its permit and retry immediately. The no-mapping windows
   exercise the initial decision alone. Try SQL again at 25 ms
   intervals after refusals. Keep one waiter until success or a
   bounded drain timeout. Check the distinct-count answer against
   131,072 fixture rows and release the SQL permit.
6. A separate thread starts truncating the remainder at cutoff even
   if SQL is active. Count a finish only if SQL returned its permit
   before the scheduled cutoff. Keep grants and replies after it.
   Reconcile server counters with client successes after each block.

The (target MiB, mapping hold ms) combinations are (32, 0), (80, 200),
(112, 450), (80, 0), (112, 200) and (32, 450). Both hold times include
two targets. This is a partial grid, so contrasts between hold times
can also reflect different target shortages.

## Host contention and analysis

Pin service threads to CPUs 4–7 and the driver to 0 and 3. Measure
competing CPU time on those groups and their SMT siblings using
the [same accounting](../ahti-deficit/README.md). Screen up to eight
one-second intervals before each block. Keep all blocks and separately
flag those that started quiet, had at most 15% competition in every
window and a spread of no more than five percentage points across
the four busiest-group averages. Check throttling over the measured
window. Affinity cannot reserve CPU capacity exclusively.

Replay all guard calls, mappings, confirmations, commands, timers and
SQL completions. Compare timing within each pending block at the same
padding. Compare padding within the return policy where both trials
had a shortage within the cap. Also report all positive trims by
padding across both timing policies. Following observed memory
retention in the first store, separately keep entire blocks where
all four measured shortages were positive and within the cap.
These subsets are descriptive. A qualified block can still have
unequal shortages or CPU competition.

After a control query finished before cutoff without a trim, we added
a diagnostic for early grants. Use the last sample after the command
and strictly before the SQL call, at most 25 ms old. Require the
expected shmem reading. Add the released bytes back to sampled total
charge with all other terms fixed. Count cases where a 224 MiB grant
fits the observed sample but would exceed 960.25 MiB with the bytes
restored. This arithmetic cannot establish the exact guard reading
or predict the subsequent behavior of a different trial.

## Verify the archived results

From the repository root with Python 3.11+ and sha256sum, run

```sh
x=experiments/ahti-recheck
y=docs/evidence/ahti-recheck
sha256sum --check "$y/manifest.sha256"
python3 -B "$x/test_recheck.py"
python3 -B "$x/replay_recheck.py" "$y" | cmp - "$y/report.json"
python3 -B "$x/plot_recheck.py" "$y" | cmp - "$y/recheck.svg"
```

## Repeat locally

Use the [original Linux build](../ahti-size/README.md#run-on-the-original-linux-layout)
and [service preflight](../ahti-pressure/README.md#live-run) on a
4 KiB page host. Allow about 10–15 minutes on the original hardware.

```sh
x=experiments/ahti-recheck
sh experiments/ahti-allowance/build.sh
python3 -B "$x/run_recheck.py" 1
python3 -B "$x/run_recheck.py" 2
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
python3 -B "$x/replay_recheck.py" "$out" > "$out/report.json"
python3 -B "$x/plot_recheck.py" "$out" > "$out/recheck.svg"
```
