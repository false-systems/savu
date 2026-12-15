# Three sizes with both replies still held

Repeat the [release-order experiment](../query-release-order/plan.md)
at three new sizes. Keep both mixed assignments, both drop orders,
both allocator settings and four passes per size. Each assignment
still runs A-first and B-first in separate consecutive processes.
Interleave the three studies a matched pair of processes at a time,
rotating the leading size. Use one release executable for all 96
services. Run once with no retries. Stop on invalid telemetry or
failure of the initial accounting control. Retain all physical misses.

| Full batches | Small groups | Large groups | Host bytes | Held reply bytes |
|---:|---:|---:|---:|---:|
| 320 | 163,840 | 327,680 | 95,352,864 | 7,864,320 |
| 447 | 228,864 | 457,728 | 118,810,144 | 10,985,472 |
| 448 | 229,376 | 458,752 | 154,658,848 | 11,010,048 |

Keep eight sorted rows per key and batches of 4,096 or 8,192 rows.
320 is below the earlier 384. The other sizes straddle the full-table
[duplicate lookup](../../query-overlap-result.md). The predicted large
engine peaks are 15,794,176, 15,794,176 and 23,134,208 bytes. Grants
and physical limits vary with the plans. Use native x86-64 Linux, a
fresh zero-swap cgroup per service, 64 MiB above the rounded host
budget, and a 300 s timeout. Keep the two workers and host alive for
128 concurrent pairs. Only pair 96 includes a large query.

## Added sample

At pair 96, after both workers finish and before either reply drops,
read the usual memory counters once. Check that the host still holds
both response grants and that the cumulative peaks fit between the
surrounding samples. This extra read can affect timing. Compare the
three new studies to each other. Use the earlier build as history.
The intervening balance must still identify the remaining reply, and
after both releases the host must return to zero.

## Readout within each size and allocator

Use the prior rules unchanged. A split needs at least 8 MiB increases
in post-release process anonymous memory at both 96 and 97. A delayed
rise needs an absolute first change below 8 MiB and a second increase
of at least 16 MiB. Keep all other cases separate. A sustained rise
needs both medians (97–104 and 121–128) to be at least 16 MiB above
the median for 25–32. A consistent order effect requires at least
three splits in four for one order and at most one for the opposite
order under both worker assignments. Check reply size and worker
identity separately. Record paired contrasts within each pass.

The new primary comparison is the smallest split cgroup peak minus
the largest delayed peak **before either reply drops**. Require both
classes and a strictly positive gap for separation. Missing classes
are inconclusive. Apply the same range check to held process anonymous
bytes, held cgroup current, the peak at the end of 96 and the final
cumulative peak. Show counts and all unclassified services. Do not
pool across sizes or change the cutoffs. This test can locate a
difference in time without identifying the causal allocation.
