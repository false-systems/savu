# Does the jump follow the return to small pairs?

The [three-pass study](../../query-sustained-repeat-result.md) saw a
roughly 23 MB step at pair 97 with default glibc. Move that boundary
while holding the amount of work fixed. Use a single new release build
with adjustable burst placement for all 32 fresh services, including the
centered schedule. Treat previous results as historical only.

## Design

Keep the previous 384 batches, 196,608 or 393,216 groups, eight sorted
rows per key, 106,393,600 byte host budget and two concurrent workers.
Keep both threads and the host alive for 128 pairs. Drop both replies
before each sample. No explicit trimming. Use native x86-64 Linux
(linux-dev unavailable), zero swap and a fresh cgroup per process with
64 MiB above the rounded host limit and a 300 s timeout.

| Initial small pairs | Large pairs | Final small pairs | First small pair after burst |
|---:|---:|---:|---:|
| 16 | 17–80 | 48 | 81 |
| 32 | 33–96 | 32 | 97 |
| 48 | 49–112 | 16 | 113 |
| 64 | 65–128 | 0 | None |

Use four passes with each schedule appearing once in each order position.
Run default glibc and one arena back to back, reversing their order on
even passes. Execute the frozen schedule once, no retries. Stop for
invalid telemetry or a failed first accounting control. Require the
sustained checker to validate the plans, exact order, concurrency,
answers, budget and released reservations. Retain all physical misses.

## Decision per allocator

At pairs 81, 97 and 113 measure the increase in process anonymous bytes
over the immediately preceding post-release sample. Count a jump at
16 MiB or more (16,777,216 bytes), below the historic step and well
above the earlier 4 MiB drift threshold.

Call the jump tied to the return only if all three return positions
hit at least three times in four AND each of the other nine cells hits
at most once in four. Count the 12 return probes and 36 other probes
separately. A fixed effect at 97 should also appear when 97 falls
inside the large burst or later in the small tail. The last schedule
has no return and tests all three probes inside the burst.

Separately, compare the median over the first eight and last eight small
pairs after the burst with the median over the eight small pairs just
before it. Count elevations of at least 16 MiB. Omit these comparisons
for the no-return control. Inspect live allocation and cgroup readings
independently. The timing test cannot identify allocator internals
or establish a physical memory bound.
