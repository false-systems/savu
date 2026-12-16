# Size-only FIFO versus reuse-aware admission

[Findings](../../docs/ahti-size-result.md) · [Earlier experiment](../ahti-reuse/README.md)

## Offline replay

From the repository root with Python 3.11+ and sha256sum, run

```sh
d=experiments/ahti-size
e=docs/evidence/ahti-size
sha256sum --check "$e/manifest.sha256"
python3 -B "$d/test_size.py"
python3 -B "$d/analyze.py" "$e" | cmp - "$e/report.json"
python3 -B "$d/plot.py" "$e/report.json" | cmp - "$e/pairs.svg"
```

The previous study supplies the checked SQL client, workload, release
launcher, Savu trial, and validators for FIFO order, timestamps, responses,
permits, probes, and memory samples. In the size-only arm, the verifier
substitutes the logical budget check for the physical permit replay.
It checks each grant, deferral and release against the active jobs.
Replay also reconstructs the schedule, CPU filter and paired retries,
and reconciles outcomes with server counters. The live client checked
every successful SQL result. The archive stores HTTP statuses and query
ranges. It cannot independently re-execute the queries.

## Run on the original Linux layout

Follow the [reuse prerequisites](../ahti-reuse/README.md#run-locally)
to build the probes server, scale client and shared guard. This run
uses the same binary hashes, cgroup v2 and systemd user services. It
expects eight physical cores with SMT siblings separated by eight CPU
indices, a 100 Hz tick counter and access to the specified affinity
masks. Porting the experiment to another topology requires changing
the masks and checks and keeping the new evidence separate.

```sh
python3 -B experiments/ahti-size/bench.py
```

Keep the driver alive through the final readiness and count checks.
The first output line names a private results directory under
`target`. The transient Ahti service uses random loopback ports,
temporary credentials and a disposable one-million-row store.
The driver stops that service on exit. Set `run` to the printed
directory to analyze a completed run elsewhere.

```sh
out=$(mktemp -d)
mkdir "$out/ahti-size" "$out/ahti-reuse"
cp docs/evidence/ahti-reuse/build.json "$out/ahti-reuse/"
cp "$run/build.json" "$run/cpu.json" "$out/ahti-size/"
gzip -nc "$run/trials.jsonl" > "$out/ahti-size/trials.jsonl.gz"
python3 -B experiments/ahti-size/analyze.py "$out/ahti-size" > "$out/report.json"
python3 -B experiments/ahti-size/plot.py "$out/report.json" > "$out/pairs.svg"
```

## Decision rules

Four closed-loop clients each submit four queries per burst. Each
counts distinct payloads in the first 131,072 records. In mixed
bursts clients 1 and 3 use 32,768 records instead. The FIFO only
considers the head job. A client submits its next request after its
previous response. Queue deadlines are 45 seconds. Failed SQL is final.
Ahti allows four concurrent queries, a 256 MiB pool and no spill.

* Size-only assigns 144 MiB to a heavy request and 48 MiB to a small
  one. It dispatches when the sum of those weights including the new
  job fits 256 MiB. A job keeps its weight through the HTTP response.
  No runtime memory reading or physical permit controls this decision.
* Reuse-aware Savu uses the [earlier combined policy](../ahti-reuse/README.md#what-changes-between-policies)
  unchanged. It also checks live pool use and reserves physical growth
  through a shared guard. At idle, it can reduce the estimate by up to
  half using the increases in jemalloc held and cgroup anonymous bytes.

Both policies run with the same server instrumentation. Both record
a 512 MiB comparison threshold above each burst's initial Linux charge.
Only Savu consults that threshold at admission. Ahti and the helper
share a 6 GiB limit and zero swap. The dispatcher runs outside it.
The study measures dispatch behavior with the probes enabled. It
cannot measure the savings from removing instrumentation entirely.

## CPU controls and pairing

The driver pins itself before creating worker threads. After Ahti
starts, the driver pins all current threads of the disposable service
before seeding. New threads inherit affinity. The driver checks service
thread masks and its own mask at the CPU sampling boundaries. It
leaves unrelated processes alone. The masks in `cpu.json` are ordered
as follows.

| CPU indices | Purpose |
|---|---|
| 4–7 | Ahti and Savu helper |
| 1–2 | Driver and HTTP workers |
| 9–10, 12–15 | Monitored SMT siblings of the above |

Each CPU snapshot records monotonic microseconds, total and busy ticks
per set from the first eight fields of each CPU line in `/proc/stat`,
service cgroup and driver process CPU microseconds, service throttling
count and number of checked service threads. Busy ticks exclude idle
and I/O wait. For each set, subtract owned CPU time in ticks from busy
ticks, clamp at zero and divide by total ticks. Sibling activity counts
in full. The largest of the three percentages is the interference
estimate. This is a set average and can hide contention on one CPU.
Tick granularity and separate accounting reads introduce rounding error.

Eight blocks switch which workload runs first. Within each workload,
each policy leads four pairs. After 15 seconds of rest between bursts
the driver waits for a one-second interval with at most 10% estimated
interference in each set. It aborts after 120 failed preflight checks.
The measurement brackets each trial including instrumentation setup
and teardown. If either burst exceeds 10% or the service is throttled,
the driver reruns the entire pair in the same order, up to three
attempts total. After three misses that block has no qualifying pair
for that workload. Outcomes never enter the filter.

The [reuse trace format](../ahti-reuse/README.md#evidence-format)
adds `attempt`, `quiet` and `cpu`. Size-only events store monotonic
time, action and job ID. Each trial has its own `clean` flag in the
report and shares `included` with its partner. The main `panels`
use qualifying pairs. The `all_attempts` comparison includes every
attempt, so blocks with repeats receive extra weight there. The
`first_attempts` comparison takes the first pair from every block,
regardless of CPU interference.

Throughput counts verified answers divided by total burst time,
including queueing and errors. Queue delay ends at dispatch. Successful
latency includes queueing and SQL verification. Percentiles use nearest
ranks. Growth is the largest sampled increase over initial cgroup
charge. Per-pair differences subtract Savu from size-only.

For heavy bursts, `serial` partitions elapsed time into client call
intervals, gaps between calls within a burst, and the two outer
boundaries. For reuse-aware grants after the first, the release-to-
decision interval ends at the Linux reading used for that decision.
The next interval ends when the guard has replied. Both are contained
in the gap between HTTP calls.
