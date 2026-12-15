# Does reply release order explain the two-step rise?

Repeat the mixed pairs from the [worker study](../../query-single-worker-result.md).
Use one new release build, two persistent workers and the same host for
128 concurrent pairs. Only pair 96 has a large query. A runs it in LS,
B in SL. The other query is small. A is always dispatched and collected
first. Drop A's reply first on all ordinary pairs. On pair 96 compare
A first with B first. Keep both replies until both workers have finished
and take the same post-release samples as before. No trim.

## Controls

Run both orders back to back in separate fresh services for each
worker assignment and glibc setting (default or one arena). Rotate
the four blocks across four passes. A first leads on passes 1 and 4,
B first on 2 and 3. Use 32 services on native x86-64 Linux, each in a
fresh zero-swap cgroup with 64 MiB above the rounded 106,393,600 byte
host budget and a 300 s timeout. Keep 384 full batches and eight sorted
rows per key with 196,608 or 393,216 groups. Run once with no retries.
Stop on invalid telemetry or failure of the first accounting control.
Retain any physical misses.

Use the existing checks for overlapping SQL execution, plans, worker
assignments, answers and grant balances. Check the release flag for
every pair. Verify the intervention independently using unequal reply
sizes. The mixed grants total 80,900,096 bytes. Both replies hold
9,437,184 bytes. Dropping the large reply first leaves 3,145,728
bytes, dropping the small one first leaves 6,291,456 bytes. Every
pair must return to zero host reservations.

## Decision per allocator

Measure the change in process anonymous bytes after dropping both
replies from pair 95 to 96 (early) and 96 to 97 (step). Call it split
when both increases reach 8 MiB. Call it delayed when the absolute
early change is below 8 MiB and the step reaches 16 MiB. Retain all
other outcomes as unclassified. Call the split tied to reply size order
only if the same size-first choice produces splits in at least three
of four passes for each assignment and the opposite choice in at most
one of four for each assignment. Also inspect whether A or B first
meets that rule across both assignments. Report all four pass contrasts
as large-first minus small-first within worker assignment and allocator.

Separately count sustained elevation when the medians of both 97–104
and 121–128 exceed the median for 25–32 by at least 16 MiB. Inspect
tracked live Rust bytes and cgroup peaks independently. Four passes
cannot rule out smaller or sporadic effects. No sample between the
drops, so this design cannot see transient changes within release.
