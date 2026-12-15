# At what input boundary do the peaks separate?

Follow the [three-size study](../../query-release-repeat-result.md)
under default glibc. Use 447 and 448 full batches. The earlier study
saw both two-step and delayed increases at these sizes and a positive
pre-release peak gap under this allocator. Explore one mixed pair at 96
on the same finite host with 95 small pairs before and 32 after.
Keep both assignments and both reply release orders. Run three passes
with matched traced and quiet services adjacent, alternating which
mode leads. This gives 48 services. Preserve each completed record.
Run one pass at a time, checking the saved prefix between passes.
No retries. Stop on invalid telemetry or failure of the initial control.

Each fresh Linux service has zero swap and 64 MiB above the rounded
logical budget (118,810,144 or 154,658,848 bytes) with a 300 s timeout.
Use the same release build, reserved trace capacity and pre-opened
counter files in both modes. Keep both workers and the host alive.
The quiet control leaves the scan unchanged. The traced probe wraps
only the checked input scan on pair 96. A separate 448-batch pilot
verified the observed count, reservation formula and sample placement.
Exclude it from all comparisons.

## Trace and checks

Record both workers with the pair's common monotonic clock. For each
one, sample at admission and after planning, before the first batch,
between adjacent batches and on end of input, then after collection,
on output, after encoding and after work release. The wrapper passes
the original batches through. Record the engine reservation at each
input boundary. Read cgroup current then cumulative peak using existing
file descriptors. They describe the entire service, including the peer.
The reads take time and are not atomic. Check batch counts, all
reservation levels, peak monotonicity and the clock interval against
the worker's SQL and request timers. Keep all checks for correct
query output, simultaneous admission, SQL overlap, held replies,
drop order, post-release balances and physical misses.

After k positive batches of b rows, expect g = k × b / 8 groups. Use
14 bytes per bucket at the next power of two covering ceil(8(g+1)/7),
8b bytes of indices and 16 bytes per slot at the next power of two
covering g for the two value buffers. Expect 15,794,176 and 7,897,088
bytes on the large and small workers at 447, then 23,134,208 and
11,567,104 at 448. This observes the engine reservation at batch
boundaries. It cannot resolve individual allocations within a batch.

## Primary comparison

Use the previous post-release classification. The increases at 96 and
97 must both reach 8 MiB for a split. A delayed rise needs an absolute
first change below 8 MiB and a second increase of at least 16 MiB.
Keep all other outcomes separate.

For each size align the traced services by completed batches on the
**large** worker. At each marker take the lowest cumulative cgroup
peak among split services minus the highest among delayed services.
Report the first marker with a gap of at least 4 MiB that persists at
every subsequent marker through work release. This is below the
previous held gaps and filters brief differences in peer progress.
Report missing classes or missing persistent gaps as inconclusive.
Repeat on the small worker as context. The workers progress at
different rates. In particular inspect 447 versus 448 on each worker
and the peer's progress at the first persistent gap. Inspect the
held peak independently. Compare timing counts, gaps, tail changes
and collection times with quiet controls. These are descriptive
checks for observer effects. Do not infer causation from a gap.
