# Scheduling the next permit

[Findings](../../docs/ahti-fairness-result.md) · [Earlier chunk study](../ahti-chunks/README.md)

## Offline checks

From the repository root with Python 3.11+ and sha256sum, run

```sh
d=experiments/ahti-fairness
e=docs/evidence/ahti-fairness
sha256sum --check "$e/manifest.sha256"
python3 -B "$d/test_fairness.py"
python3 -B "$d/replay_fairness.py" "$e" | cmp - "$e/report.json"
python3 -B "$d/plot_fairness.py" "$e/report.json" | cmp - "$e/fairness.svg"
```

## Experiment

This extends the [chunked worker experiment](../ahti-chunks/README.md).
The SQL workload, guard, 512 MiB growth budget, CPU layout, 6 GiB
cgroup limit, zero swap and 15-second rest stay the same. Ahti runs
16 queries in each burst against a one-million-row store. Four
closed-loop clients request four calls each. A query counts 131,072
distinct payloads. The 256 MiB logical pool fits one 144 MiB estimate.
SQL runs serially and requests a fixed 224 MiB physical permit per call.

The worker starts with SQL or one second later. It touches 384 MiB
per burst in six 64 MiB, three 128 MiB or two 192 MiB private mappings.
The [worker](worker.py) differs from its predecessor only in the set
of allowed sizes. The worker splits a nominal one-second hold across
all mappings. It closes each mapping and returns its permit before
requesting another. Scheduling and touching pages take additional time.

Three blocks each cover every combination of arrival, size and policy.
The policies run next to each other within a combination. Rotations
place each policy first, second and third once per combination. The
[plan](fairness.py) fixes the order before the run. There is one shared
guard. New attempts stop after 45 seconds. In-flight work drains.

## Who gets the next attempt

The host arbitrates between the FIFO head and the next worker chunk
only while both are eligible and neither has a live permit. When
one side is running, the other may ask the guard for space alongside
it. A turn gives permission to ask. Savu can still refuse the request.

* **Retry** lets either thread ask immediately.
* **Alternate** favors the side opposite the most recent grant. SQL
  wins the initial tie. A refusal leaves the turn unchanged.
* **Oldest** favors the request with the earlier queue entry. The first
  four SQL arrivals use burst start. A client's next turn dates from
  its previous release reply. Worker age starts at its scheduled arrival
  or the last worker release reply. SQL wins equal timestamps. Each
  chunk enters as a new request.

Losers yield for 25 ms, the same retry interval as a refusal. Both
turn policies can leave space idle when the preferred request cannot
fit. None interrupts an active query, purges memory or changes the
Savu ledger. SQL queue times use the client's completion timestamp
just after releasing its permit. The turn decision uses the release
reply under the dispatch lock, before that client timestamp is known.

## Evidence and metrics

The archive follows the [chunk trial format](../ahti-chunks/README.md#reading-the-evidence).
Each event contains monotonic start and end microseconds, requested
bytes and a reply. A host `yield` and a physical `wait` are separate
events. The verifier reconstructs each priority choice using the
release history, then runs the chunk verifier on the actual guard
commands. It checks active byte totals, grant lifetimes, worker charge,
probe clocks, client FIFO order, storage counters, build identity and
health. The client checks SQL values live. Replay compares the recorded
statuses to server counters. The final JSON line contains the readiness
and row count checks.

* SQL wait measures time from queue entry through dispatch. SQL latency
  includes the HTTP call through receipt of its response. The pooled p95
  uses the nearest rank among dispatched requests.
* A worker wait runs from eligibility through the guard's grant reply
  for a single chunk. Total permit wait sums those intervals. Worker
  elapsed time includes the holds and ends at the last unmap.
* The worst wait in each burst is the longer of the longest SQL queue
  wait and the longest single chunk wait. If admission times out, a
  pending request contributes a lower bound through cutoff. Timeouts
  and SQL errors are reported separately.
* A bypass means the other side got a permit while both were eligible
  and neither had one. The streak resets when the waiting side is
  admitted. The maximum is reported separately for each side.
* Joint throughput divides correct SQL answers by summed burst time,
  including any wait for the worker after SQL finishes. Setup and rest
  are excluded. Joint time runs through completion of both sides.
* Both samplers contribute to the peak. An overlap requires an Ahti
  collection sample inside the SQL call and worker page-touch interval,
  with the same clock margins as in the chunk study.
* Paired differences subtract retry from the candidate in the same
  block, worker size and arrival. Each policy has 18 such bursts.
  A faster run on this shared host does not establish a general ranking.

## Run locally

Use the [original Linux build and layout](../ahti-size/README.md#run-on-the-original-linux-layout)
and [preflight checks](../ahti-pressure/README.md#live-run). Keep the
driver running through readiness and cleanup.

```sh
python3 -B experiments/ahti-fairness/run_fairness.py
```

The driver prints its results directory under `target`. Set `run` to
that path. To export a fresh run without replacing the evidence, use

```sh
out=$(mktemp -d)
mkdir "$out/ahti-fairness" "$out/ahti-chunks"
cp docs/evidence/ahti-chunks/build.json "$out/ahti-chunks/"
cp "$run/build.json" "$out/ahti-fairness/"
gzip -nc "$run/trials.jsonl" > "$out/ahti-fairness/trials.jsonl.gz"
python3 -B experiments/ahti-fairness/replay_fairness.py "$out/ahti-fairness" > "$out/report.json"
python3 -B experiments/ahti-fairness/plot_fairness.py "$out/report.json" > "$out/fairness.svg"
```
