# Progressive release of disposable scratch memory

[Live results](../../docs/ahti-progressive-result.md) · [Earlier replay](../../docs/ahti-headroom-result.md)

## What changes

The worker owns a private synthetic scratch file backed by a Linux
memfd. No database rows, logs or persistent files are truncated.
The writer still requests 64 MiB from the shared Savu guard for
each append. It writes, syncs and confirms the charge twice before
returning that permit. An unconfirmed append keeps its permit until
final truncation. No request receives credit for an expected release.

One second before the usual four-second cutoff, run one of these
commands only if the entire requested file has already been published.

| Policy | Action on the private file |
|---|---|
| 0 MiB | Keep the full file until cutoff |
| 64 MiB | Drop the last 64 MiB now |
| 128 MiB | Drop the last 128 MiB now |

The control takes the same local socket round trip. All commands
verify the last page of the retained prefix and report file length.
The writer keeps the rest until the original cutoff and empties
the file then. An incomplete or late publication skips the command.
The writer never takes the dispatch lock while shrinking the file.
The other queues continue serving requests through the same guard.

Use [immediate adaptive sizing](../ahti-patience/README.md) for all
arms. Ordinary mappings cover 128 MiB each. At most one extra
attempt per refill can replace a worker yield following a fresh SQL
refusal, for 128 MiB if available or 64 MiB otherwise. Each mapping
touches every page and holds the memory for at least one third of
a second. Four clients keep 224 MiB SQL requests queued. The 6 GiB
service has swap disabled. The working limit is 960.25 MiB, leaving
1 MiB inside the 961.25 MiB experimental ceiling.

## Matched trials

Each of two sequential disposable Ahti stores begins with a million
rows. Use six blocks per store and all six orders of the three policies.
Within a block, run three 30-second trials with the same refill order
and background target. Rotate 384, 448, 512 and 576 MiB scratch files
across seconds 3, 10, 17 and 24. Across stores each policy sees each
size three times at each position. The two background targets are
128 and 192 MiB. Keep a separate resident increment through recovery
as in the [wait study](../ahti-patience/README.md#matched-trials).
The guard sees the original charge. Only the writer's checks subtract
this background from shmem. Replay uses raw counters.

## Outcomes and replay

* The main comparison uses all assigned refills. Count a new SQL
  grant if both request start and grant reply fall in the final
  scheduled second. Check whether that same job returns its permit
  before cutoff. A job already granted at the start of the second
  cannot count. Measure delay to the first new grant from the
  scheduled step time even if it arrives after cutoff.
* Separately, keep issued commands whose latest SQL refusal in
  the preceding 100 ms had zero pending bytes and no intervening
  grant. Group those observations by the additional bytes needed
  to fit 224 MiB. An event straddling the step time is ambiguous.
  After seeing late publications in the first block, we added
  comparisons that require all three policies to have a ready
  file at the same position, then a recent refusal for all three.
  The low-room comparison follows first eligible worker turns
  with 64 to below 96 MiB available before the step.
* The [server overlap check](../ahti-headroom/README.md) finds
  occupied SQL slots and positive pool reservations wholly inside
  the first new HTTP request before scheduled cutoff. Check the
  independent shmem samples before and after each command, the
  command's own returned length, full sync by cutoff and peak
  sampled service charge.
* In an exploratory check, take a zero-pending refusal within
  100 ms and a fully charged file within 25 ms before the command.
  Require no intervening grant. Look for an independent sample
  at or below 736.25 MiB after the step starts and before SQL
  asks again. Add back just the drop in shmem while holding the
  other counters fixed to see whether that sample would still fit.
* Report SQL completions and the total size of completed mappings
  during load. SQL response time includes queueing and drain. Keep
  whole blocks with all twelve background medians within 8 MiB
  of target for a sensitivity comparison. After seeing unequal
  CPU contention, also compare completions in each trial's first
  six seconds, before the first scheduled step.
* Resample three complete blocks with replacement in each store
  and target combination. Repeat 10,000 times with seed 600900.
  Compare mean paired trial differences and the nearest-rank
  2.5th and 97.5th percentiles. Also omit each block in turn
  for the four count and work totals. Both checks describe this
  host and workload. Competing CPU use can vary within a block.

## Verify the archived results

Run from the repository root with Python 3.11+ and sha256sum.

```sh
d=experiments/ahti-progressive
e=docs/evidence/ahti-progressive
sha256sum --check "$e/manifest.sha256"
python3 -B "$d/test_progressive.py"
python3 -B "$d/replay_progressive.py" "$e" | cmp - "$e/report.json"
python3 -B "$d/plot_progressive.py" "$e" | cmp - "$e/progressive.svg"
```

## Repeat locally

Use the [original Linux build and layout](../ahti-size/README.md#run-on-the-original-linux-layout)
and [preflight checks](../ahti-pressure/README.md#live-run).
Allow about 40 minutes for both stores including cleanup.

```sh
d=experiments/ahti-progressive
sh experiments/ahti-allowance/build.sh
python3 -B "$d/run_progressive.py" 1
python3 -B "$d/run_progressive.py" 2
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
python3 -B "$d/replay_progressive.py" "$out" > "$out/report.json"
python3 -B "$d/plot_progressive.py" "$out" > "$out/progressive.svg"
```
