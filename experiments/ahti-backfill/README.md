# Can one mapping run while a larger SQL request waits?

[Study and results](../../docs/ahti-backfill-result.md) ·
[Prior observation](../../docs/ahti-allowance-result.md)

## Study design

The earlier sweep showed the clearest unused capacity at 576 MiB.
The primary outcome here is a **quiet ending** at that size, defined
as no completion by either queue during the last two seconds before
truncation. Count all scheduled refills, including those without a
bypass opportunity. Check the same outcome at 512, 640 and 704 MiB
and across the entire sweep.

A reduction can reflect a change in timing alone. Count actual
mapping completions, SQL completions and file bytes separately.
Track SQL response time, completion gaps, recovery after truncation,
queue drain and service memory. Do not select a policy on the quiet
count alone.

Run two fresh one-million-row stores in sequence. Each has six
blocks of three trials. Each block runs all three policies on the
same rotation of the four sizes. Each of the six possible policy
orders occurs once per store. Every size appears in every refill
position three times per policy across the two stores. The schedule
in `backfill.py` is fixed and counterbalanced. This is a crossover
experiment on one machine.

Reuse the [allowance workload and writer](../ahti-allowance/README.md).
The Linux service limit is 6 GiB with swap off. The experimental
ceiling is 961.25 MiB. All policies leave 1 MiB inside it, making
the guard's working limit 960.25 MiB. Each trial runs for 30 seconds,
drains and recovers for 30 seconds. Four requests keep SQL queued.
One SQL operation (224 MiB) and one mapping (128 MiB) can be in flight
together. Mappings touch the full allocation and hold it for at least
one third of a second. The writer competes for 64 MiB grants.

## Three scheduling policies

* **Strict** alternates between SQL and mapping when both queues
  have work and neither holds a permit. If one already holds a
  permit, the other may ask the guard. SQL goes first initially.
* **Once** allows one exception per fully confirmed file. The
  mapping worker can replace a yield with a fresh guard request
  if the immediately preceding event was an SQL refusal with zero
  pending promises and at least 128 MiB available. The refusal
  request must have started after the writer published completion,
  and its reply must be at most 100 ms old. The fresh call must
  start before the scheduled cutoff.
* **Timed** adds two conditions. The SQL refusal request must start
  in the final two seconds and the mapping request must start with
  at least 750 ms left. This is an experimental time budget. A slow
  mapping could still outlast the file.

The writer publishes completion under the dispatch lock only after
writing and confirming the full target and returning all writer
permits. Missing or late confirmation closes that opportunity.
Either a grant or a refusal uses the one attempt. On a grant, the
normal alternation rule gives SQL the next turn. Pending bytes are
never borrowed from another permit. Truncation does not wait for
an extra mapping.

## Measurements and checks

Replay validates the published time, full file, permit returns, shared
balances and ordering. An independent queue model checks every turn
against occupancy, arrival counts, previous grant and the immediately
preceding event. It derives the exact event indices where exceptions
were mandatory and checks the recorded indices. Only then does the
existing FIFO replay consume the actual guard calls without scheduler
yields. It checks arrivals, dispatch, mapping lifetimes, releases, SQL
answers, drain and service counters. The [file and memory checks](../ahti-allowance/README.md#what-replay-measures)
still run on all attempts.

* File progress means bytes synced by cutoff. Count queue completions
  at permit return. For each exception, record the time from the
  grant reply through release reply and whether release preceded
  actual truncation start. The blocked SQL delay runs from the
  triggering refusal reply until the next SQL grant. SQL can receive
  a grant while the mapping holds its permit if the guard allows it.
  Peak charge during the extra mapping uses periodic driver and
  server samples entirely between the grant reply and release request.
* Recovery measures the first new SQL grant and first SQL completion
  after truncation starts, ending at the next refill or load cutoff.
  Missing outcomes stay null. SQL response time runs from enqueue
  through permit return, including drain. Percentiles use nearest
  ranks. The pooled response distribution and per-trial percentiles
  weight trials differently.
* Strict controls expose where an exception could have been attempted.
  In the last two seconds, count a candidate when a qualifying SQL
  refusal is immediately followed by a mapping yield within 100 ms.
  Record how long before cutoff the first such yield occurred. Count
  how many refills retain a candidate as the minimum time remaining
  increases from zero to 1,500 ms. This is a timing sensitivity
  analysis on unchanged traces. A fresh call might still fail.
* In the same window, take the interval from the first zero-pending
  SQL refusal reply to the start of the last such request. Require
  no intervening grant, at least two driver samples, and shmem equal
  to the complete file length throughout the sampled interval.
  Compare the first and last samples for changes in charge, anonymous
  memory and file memory. The intervals vary in length. The change
  in anonymous memory cannot identify a specific allocator.
* Within those intervals, take the last sample at or up to 25 ms
  before the one-second-to-cutoff mark. Report memory outside the
  test file as current minus shmem. Split it into anonymous, file
  minus shmem, and a residual. Missing samples stay out of these
  distributions. Recompute the same diagnostics for the previous
  eight 576 MiB alternating-turn refills from the archived allowance
  study, using the writer's completion timestamp as a proxy for
  publication. That run did not publish a scheduling signal.
  Keep this historical reference separate from the paired results.
* Compare policies within the same store and workload block. Each
  difference uses all four refills together, except the separate
  576 MiB comparisons. Each of 10,000 bootstrap replicates samples
  six blocks with replacement from each store using seed 576640.
  Report the 250th and 9,750th ordered replicate means. These ranges
  describe sensitivity to the sampled blocks on these stores.
  Serial dependence, deterministic ordering and the single machine
  limit generalization. There is no independent sample per retry.
* As a negative control, compare synced bytes and elapsed writer
  time for the first file of each trial before any exception can
  affect that file. Cap the elapsed time at cutoff. A mismatch can
  expose background variation or carryover. A match in bytes can
  also reflect saturation at the requested size.

## Replay the archive

From the repository root with Python 3.11+ and sha256sum, run

```sh
d=experiments/ahti-backfill
e=docs/evidence/ahti-backfill
sha256sum --check "$e/manifest.sha256"
python3 -B "$d/test_backfill.py"
python3 -B "$d/replay_backfill.py" "$e" | cmp - "$e/report.json"
python3 -B "$d/plot_backfill.py" "$e" | cmp - "$e/backfill.svg"
```

## Repeat locally

Use the [original Linux build and layout](../ahti-size/README.md#run-on-the-original-linux-layout)
and [preflight checks](../ahti-pressure/README.md#live-run). Run both
stores sequentially. Allow about 42 minutes including setup and drain.

```sh
d=experiments/ahti-backfill
sh experiments/ahti-allowance/build.sh
python3 -B "$d/run_backfill.py" 1
python3 -B "$d/run_backfill.py" 2
```

Set `first` and `second` to the respective printed directories.
Recompute without changing the archive.

```sh
out=$(mktemp -d)
mkdir "$out/store1" "$out/store2"
cp "$first/build.json" "$out/store1/"
cp "$second/build.json" "$out/store2/"
gzip -nc "$first/trials.jsonl" > "$out/store1/trials.jsonl.gz"
gzip -nc "$second/trials.jsonl" > "$out/store2/trials.jsonl.gz"
python3 -B "$d/replay_backfill.py" "$out" > "$out/report.json"
python3 -B "$d/plot_backfill.py" "$out" > "$out/backfill.svg"
```
