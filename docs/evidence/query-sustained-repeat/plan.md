# Three sustained passes below the table growth boundary

Repeat the [two-worker study](../query-sustained/plan.md) with one more
pass and different group counts. Use the same release executable, eight
sorted rows per group, batch sizes, response order, concurrent admission,
physical limits relative to the grant, and idle sampling. Verify the
executable digest matches the previous study. Preserve its original
Python sources in baseline. Run all 24 services once, in the frozen
order, with no retries. Stop for invalid telemetry or failure of the first
accounting control. Keep all physical misses.

## Inputs and matching

Each query now has 384 full batches, down from 448. At 4,096 rows per
batch that gives 196,608 groups. At 8,192 it gives 393,216. This keeps
the same two-to-one size ratio. Both new counts fall below the previous
[full-table boundary](../../query-overlap-result.md). The last duplicate
should no longer trigger the final table expansion. Expect the same
output buffer capacities as before and lower engine peaks of 7,897,088
and 15,794,176 bytes. The paired logical budgets fall to 55,406,592
and 106,393,600 bytes. These are computed before measurement.

Keep 128 pairs per service on the same host and two persistent threads.
Use small, large, alternating and burst schedules with the same 32/64/32
burst boundaries. Pass one starts with the default allocator. Pass two
reverses both placement and allocator order. Pass three starts with
alternating, then burst, small and large, reversing allocator order on
every second pattern. Use a fresh zero-swap cgroup per service with
64 MiB above the rounded host limit and a 300 s timeout. The linux-dev
VM is unavailable. Use native x86-64 Linux.

## Readout

Retain the original checker and 4 MiB thresholds for late peak growth
and anonymous memory drift. Count the following separately in each
allocator setting and workload.

* First-pair, later and post-release crossings of each service's own
  budget. Also compare absolute peaks with the old sizes. Do not equate
  a smaller peak with lower risk when the grant is smaller.
* Peak growth after pair 64 and change in the post-release anonymous
  medians from pairs 17–32 to 113–128. In the burst case these windows
  contain identical small requests. Compare them to the small-only runs.
* Matched peak savings and throughput costs of one arena versus default.
  Keep all three results visible. Check whether each previously observed
  ordering holds in all three passes.

Use the previous study as a historical comparison. Both grant and data
size change, so the comparison cannot isolate a single causal mechanism.
Local hashes record consistency of the inputs and prior study.
