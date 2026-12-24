# K3s admission comparison

Use two temporary non-root pods on the same local node. Use the same
Rust 1.97.1 executable in both. Each has a one-CPU quota, 768 MiB memory
limit and swap disabled. Test the positive one-byte PressureGuard request
first. Record any incomplete hierarchy as a separate availability result.
No physical admission policy or simulated physical grant in the comparison.

Run cycles at 14, 18 and 22 MiB logical capacity, in that order. For each
cycle run six blocks. In a block, run the three policies in sequence using
one fresh process per pair. Use all six permutations of policy order and
alternate ND and DN for the worker assignment. N and D are the original
two Int64 inputs with a new or duplicate key last. Keep the two SQL plans,
no spill, and the query output checks from the paired fixture.

- Direct uses the ordinary shared GreedyMemoryPool.
- Peak waits for worker A to finish before starting collection on B when
  the two earlier isolated peaks sum to more than the limit.
- Savu applies the two elastic consumers' ledger steps in a host adapter.
  Before committing growth, check that either query could reach its earlier
  peak in remaining room. Wait and recheck after release if needed.

Use 7,897,088 and 11,567,104 bytes for N and D throughout. Stop on any
exceeded estimate, unexpected error, timeout, invalid result or leaked
reservation. Expect all three policies to complete both queries at 22 MiB.
The smaller capacities may expose refusals under direct competition.
The waiting policies should finish given the measured peaks and independent
progress. Neither successful overlap nor an improvement in time is required.

Count successful pairs, typed refusals, observed reservation overlap, waits,
elapsed time, sampled cgroup charges and memory events. A host wait is not
a refused SQL query. Pair timing includes setup and result verification.
The two pods run different numbers of processes and retain different file
caches. These are exploratory observations on a shared node.
