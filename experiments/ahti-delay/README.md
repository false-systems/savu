# Ahti query pairs at six delays

[Results](../../docs/ahti-delay-result.md) · [Earlier recovery test](../ahti-creep/README.md)

## Replay

From the repository root with Python 3.11+ and sha256sum, run the
following checks. They use the saved trace and require no live service.

```sh
p=experiments/ahti-delay
w=docs/evidence/ahti-delay
sha256sum --check "$w/manifest.sha256"
python3 -B "$p/report.py" "$w" | cmp - "$w/report.json"
python3 -B "$p/plot.py" "$w/report.json" | cmp - "$w/pairs.svg"
```

## Live measurement

Follow the [scale build instructions](../ahti-scale/README.md#run-on-a-fresh-store)
through the timed client build. Use the same plain Ahti and client binaries
as the previous recovery run. Start a new temporary loopback store with

```sh
python3 -B experiments/ahti-delay/pairs.py
```

The driver uses the recovery experiment's server launcher. It substitutes
the paired workload within this Python process. The launcher checks the
dedicated 6 GiB cgroup with swap disabled and the server executable,
then stops the service and discards the private store on exit.
The first output line names the measurements directory. Set `run` to
that path. To analyze the new data independently, use

```sh
p=experiments/ahti-delay
out=$(mktemp -d)
mkdir "$out/ahti-creep" "$out/ahti-delay"
cp docs/evidence/ahti-creep/build.json "$out/ahti-creep/"
cp "$run/build.json" "$out/ahti-delay/"
gzip -n -c "$run/pairs.jsonl" > "$out/ahti-delay/pairs.jsonl.gz"
python3 -B "$p/report.py" "$out/ahti-delay" > "$out/report.json"
python3 -B "$p/plot.py" "$out/report.json" > "$out/pairs.svg"
```

## Protocol

Load 1,000,000 occurrences once, verify the SQL count and wait 20 seconds.
Each pair runs the same `COUNT(DISTINCT payload)` twice with a fresh
HTTP connection per request. The pool is 256 MiB with no spill. Six
blocks each test 0, 1, 2, 5, 10 and 15 seconds. Each delay occurs once
in each position and follows every other delay once within blocks.

Time starts at the end of the first client call. Wait until the target,
scrape Ahti metrics and take the next Linux reading, then make the
second call. Zero skips the sleep. Use the observed start and end times
for actual gaps. Take a settling sample 15 seconds after the second
response and leave at least 18 seconds before the next pair. The server
stays alive through all blocks. No new rows are written during the pairs.

Each line of the compressed trace holds one pair, except for the final
count and readiness record. The snapshots include authenticated Ahti
counters, refreshed jemalloc gauges, cgroup memory, CPU and host ticks.
A second thread reads Linux counters around every 5 ms during each query.
Each numeric sample contains

1. Monotonic start and end times in microseconds from the measurement origin
2. Cgroup current, anonymous and file memory in bytes
3. Server process anonymous RSS in bytes
4. Cumulative server minor and major fault counts

The sampled maximum includes the readings immediately before and after
the call plus every background sample wholly within it. Short peaks can
fall between readings. Growth is sampled maximum minus the pre-call
reading. Peak difference is the second maximum minus the first in the
same pair. Compute each difference before taking the median. Page faults
are process-wide deltas. They do not identify individual allocations.

Replay checks the schedule and timing, build hashes, storage gauges,
query outcomes, server counters, sample coverage, cgroup events and
final health. It expects the observed memory-limit refusals. Inspect
the raw trace if a different runtime produces other outcomes.
