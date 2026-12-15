# Does one glibc arena reduce the cost of switching threads?

The [placement study](../../query-retention-result.md) found a 20.5–40.2 MB
peak increase when the first query ran on the controller and later ones
ran on fresh workers. Compare the glibc default and an explicit one-arena
cap using fresh controls built from the same executable.

## Intervention

Use the [retention protocol](../query-retention/plan.md) for all 32 cases.
Each case runs three successful SQL queries with identical response
lifetimes. Each size and repetition covers main, reuse, fresh and mixed
placements under both settings. Pair the settings adjacently for each
placement. Run one arena first on pass one and default first on pass two.
Reverse the placement order on the second pass. Keep the two sizes in
the same order. Freeze the [schedule](predictions.json), code, executable
digest and gate inputs before measurement. Preserve the earlier worker
and gate files under baseline.

The launcher replaces itself inside the same cgroup in both arms. Clear
GLIBC_TUNABLES and MALLOC_* from the child's environment. Only in the
one-arena arm set [glibc.malloc.arena_max](https://sourceware.org/glibc/manual/latest/html_node/Memory-Allocation-Tunables.html)
to 1 before exec. Check the selected environment in the worker. After the
final settled and cgroup peak samples, capture the glibc
[malloc_info](https://man7.org/linux/man-pages/man3/malloc_info.3.html)
XML. Require one numbered heap in the capped arm. Record the observed
default counts. This is a snapshot at the end of each run.

## Decisions

Retain every query correctness, thread, accounting and telemetry check
from the placement study. These are separate from physical hypotheses.
For each size and pass calculate the mixed cgroup peak minus the fresh
peak under each setting. Score these four hypotheses separately.

* The default gap reproduces at 4 MiB or more.
* The absolute capped gap is below 4 MiB.
* The capped mixed peak drops by 4 MiB or more against its default.
* The main-only control moves by less than 4 MiB in absolute value.

Subtract the capped gap from the default gap. Also report each individual
placement's default peak minus its capped peak. A smaller gap alone could
reflect worse fresh-worker peaks. Record current cgroup charges and
anonymous growth relative to process startup before and after the same
post-release trim probe. Count physical peaks above each host budget.
A peak reduction cannot establish a safe physical limit or measure
allocator contention under parallel SQL.

Use native x86-64 Linux with glibc. The linux-dev VM is unavailable.
Use a fresh zero-swap service per case, a 300 s timeout, and 64 MiB above
the rounded host budget. Run serially in the prescribed order, once per
case. Stop for invalid telemetry or a failed first accounting control.
Keep all other outcomes including failed hypotheses. Local digests
provide consistency checks without authenticating the evidence.
