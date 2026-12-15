# Does one large query leave memory behind?

Repeat the [one-pair experiment](../../query-burst-length-result.md).
Use one new release build to run 95 small pairs, the intervention at
pair 96, and 32 more small pairs. Assign a small (S) or large (L) query
independently to workers A and B at 96. SS and LL are fresh controls.
LS and SL change one worker each. Keep dispatch and reply release in
A then B order. They are part of the role under test.

Use 384 full batches, 196,608 or 393,216 groups, and eight sorted rows
per key. The 106,393,600 byte host admits both queries before SQL starts.
A mixed pair costs 27,703,296 + 53,196,800 = 80,900,096 bytes. Both
replies together hold 9,437,184 bytes. After A drops, B still holds
3,145,728 bytes for LS or 6,291,456 for SL. Check both plans, thread
identity, overlapping execution, grant balances, answers, and zero host
reservations after each pair. Keep the host and workers alive. No trim.

Use four passes with each arm once in each order position. At each arm
pair default glibc and one arena, reversing allocator order on even
passes. Use native x86-64 Linux because linux-dev is unavailable. Each
of 32 services gets a fresh zero-swap cgroup with 64 MiB above the
rounded budget and 300 s to finish. Run once with no retries. Stop on
invalid telemetry or a failed initial control. Retain all physical misses.

## Readout

Use the previous process anonymous memory measurements after release.
Jump is pair 97 minus 96. Sustained elevation requires both medians
(97–104 and 121–128) to reach the threshold above the 25–32 median
in the same service. Keep the 16 MiB threshold for an effect comparable
to the two-large study and add 8 MiB for a possible half-sized effect.
Score the two measurements independently for each allocator. A repeatable
result requires at least three hits in four passes and at most one in
the SS control. Require both LS and SL to meet this rule to claim it
repeats across roles. Show LL separately to check replication.

Report magnitudes and paired LS minus SL differences in each pass.
Compare each mixed arm with the halfway point between SS and LL.
A difference between roles could include dispatch or reply order.
These process-wide samples cannot locate pages in a particular arena.
Check live Rust allocations and cgroup peaks independently of the
thresholds. No change to production admission.
