# Sustained execution on two workers

The [parallel study](../../query-parallel-result.md) measured one pair
per process. Now keep the same two threads, shared host and allocator
alive for 128 consecutive pairs. Test whether a cold pair predicts the
later peak and whether released memory returns to the earlier level
when large queries stop. No heap trimming, sleeping between pairs or
restarting workers during the sequence.

## Matched workloads

Every pair uses two concurrent copies of the release-build Int64 COUNT
path with eight sorted copies of each key, one partition and no spill.
Each request still builds its own runtime, input and finite engine pool.
Small uses 229,376 groups and 4,096 rows per batch. Large uses 458,752
groups and 8,192 rows per batch. Use four sequences.

* Small throughout.
* Large throughout.
* Alternating small then large, repeated 64 times.
* A burst of 64 large pairs between two stretches of 32 small pairs.

The last two use equal amounts of work in different orders. Keep the
host limit fixed at twice the largest grant in each sequence. This is
79,554,592 bytes in small-only services and 154,658,848 elsewhere.
Admit each pair according to its own dimensions. Never reset the host.
Run all patterns with default glibc and one arena, twice. Reverse both
orders on pass two. Each service runs 256 queries under one setting.

## Measurements

Before creating workers, allocate fixed-size trace storage and start
one cumulative Rust allocation window. The controller dispatches a pair
and waits for both results. Preserve the previous admission rendezvous,
physical-plan overlap, engine, result, balance and timing checks. Require
the same two thread IDs on every pair. Drop both responses in order on
the controller and require zero host reservations before the next pair.

After every release take one sample of live Rust growth, cumulative Rust
peak, cgroup current, cgroup peak, cgroup anonymous memory and anonymous
bytes from /proc/self/smaps_rollup. Sample again after 250 ms idle with
workers alive and after joining them. Build the JSON tree afterwards.
Use the final pair's cumulative peak for the workload comparison. Retain
the enclosing service reading separately as an isolation check.
Throughput includes dispatch, release and sampling across 128 pairs.
Service latency runs from admission through response construction.

## Decisions fixed before measurement

Treat each of the following as a separate observation.

* Does the first pair stay below the logical budget while a later
  cumulative Linux peak exceeds it? Record the first crossing pair.
* Does any post-release memory.current sample exceed that same budget?
* Does the cumulative peak grow by less than 4 MiB from pair 64 through
  pair 128? This tests for late peaks inside the observed window.
* Is the absolute change in median post-release process anonymous memory
  below 4 MiB between pairs 17–32 and 113–128? Both windows use small
  queries in the burst case. Record signed changes in cgroup charges and
  live Rust growth as well. Compare the burst to the small-only control.

The 4 MiB thresholds are experimental choices. Neither a flat interval
nor a finite peak establishes a long-run bound. Physical misses are
results and must remain visible alongside the logical checks.

## Reproduction

Use native x86-64 Linux because the linux-dev VM is unavailable. Use
one fresh systemd service per sequence with zero swap, a 300 s timeout
and 64 MiB above the rounded host limit. Verify the gate and compare
the Rust and Python grants before freezing code, predictions and the
executable digest. Run once in the saved order without retries. Stop
on invalid telemetry or failure of the first accounting control. Local
hashes do not authenticate the evidence.
