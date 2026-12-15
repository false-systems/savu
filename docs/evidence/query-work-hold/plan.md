# Does moving small work release move the peak gap?

Follow the [execution traces](../../query-execution-phases-result.md)
under default glibc. Use three passes with 447 and 448 full batches,
both worker assignments and both reply release orders. Run fresh
adjacent normal and hold services in alternating order. Keep all 48
records. Exclude the separate 448-batch signal and clock pilot. Check
the saved prefix at each new pass. Stop on invalid telemetry or failed
initial control. No retries.

Use the same finite budgets (118,810,144 and 154,658,848 bytes) and
Linux cgroup limits (rounded budget plus 64 MiB, zero swap, 300 s).
Each service runs two persistent workers for 128 pairs, with a mixed
pair only at 96. Both requests reserve before execution. Both modes
trace both workers at 96 and allocate the same one-slot channel.
After recording 224 completed input batches the large worker signals
without waiting. In hold mode the small worker waits for the signal
after encoding and before dropping its query work. A two-second
timeout fails the attempt. In normal mode it proceeds immediately.
Both sample just before the drop and keep both replies until both
work releases complete.

## Check the intervention

Verify the previous query, reservation, host, timing, trace and
release checks. Verify the extra sample and the hold assignment.
Every hold pre-drop sample must start after the large 224 sample ends.
Count services where encoding finished before 224, both full grants
were still paid just before the small drop, and the drop finished
before 224. Report actual waits and any overlap or naturally late
controls. Keep such runs in their assigned groups.

## Primary comparison

Use the [previous definitions](../query-execution-phases/plan.md)
of two-step and delayed rises after release, and of a persistent gap
of at least 4 MiB in cumulative cgroup peak on the large worker.
Compute separately for each length and mode across all passes.
We expect normal release to reproduce separation at 224. If holding
work prevents the early separation, the gap at 224 should shrink
below threshold and first persist later or never. Missing timing
classes make that comparison inconclusive. The labels are measured
after the intervention and can themselves change.

Also compare all matched services by size, pass, assignment and reply
order regardless of label. Report median paired changes (hold minus
normal) in current and peak at 224, peak growth from 223 to 224, peak
with both replies held, final eight anonymous readings relative to
baseline and pair duration. Inspect charge across the small work drop,
timing counts and physical misses. These measurements cover both
workers. They cannot identify individual allocations or establish a
general memory safety bound.
