# How few large pairs leave extra memory behind?

Keep the [position study](../../query-burst-position-result.md) worker,
two overlapping SQL queries per pair, 384 full batches, 196,608 and
393,216 groups, eight sorted rows per key and a 106,393,600 byte host.
Use one new release build with an adjustable length. Each service runs
128 pairs. Sample after both replies drop. Keep both threads alive
and do not trim. Each of the 64 services gets a fresh zero-swap cgroup
with 64 MiB above the rounded logical budget and a 300 s timeout.
Use native x86-64 Linux because linux-dev is unavailable.

## Intervention

Run 96 minus L small pairs, L large pairs, then 32 small pairs.
L is 0, 1, 2, 4, 8, 16, 32 or 64. Pair 97 is always small. In the zero
control, 96 is small too. Retain the same two plans and host budget
even there. The 64 case repeats the earlier centered burst. Increasing
L replaces small pairs with large ones, so the amount of work and
length of the initial small run change together with L.

Run in ascending order, descending order, mixed order (4, 32, 1, 8,
64, 0, 16, 2), then reverse mixed order. Pair default glibc with
one arena at each length. Start with default on odd passes and one
arena on even passes. Run once with no retries. Use the existing
sustained checker with exact pair order. Stop on invalid telemetry
or a failed first accounting control. Retain every physical miss.

## Readout

Apply the prior 16 MiB threshold (16,777,216 bytes) separately to two
measurements of post-release process anonymous memory.

* Jump means pair 97 minus pair 96 reaches the threshold.
* Sustained means the medians of both pairs 97–104 and 121–128 exceed
  the median of pairs 25–32 by at least the threshold in the same run.
  This baseline is the last eight small pairs common to all schedules.

For each measurement and allocator, require at most one hit in four
zero controls. Report the shortest positive tested length with at least
three hits in four passes. Show all counts, including any reversals.
This is a screening rule. A gap between tested lengths cannot locate an
exact minimum. If one pair qualifies it is the shortest possible positive
intervention here. Check live Rust allocations in the tail against the
same baseline, zero host reservations after each pair, SQL overlap and
kernel budget crossings separately. These probes cannot identify the
allocator mechanism or prove a physical bound.
