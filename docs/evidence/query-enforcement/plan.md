# Enforce the duplicate-aware estimate before SQL

A local prospective test after the [duplicate study](../query-overlap/duplicate/plan.md).
The earlier worker used the old grant. This Rust worker uses the corrected
estimate for the host request and enforces a separate engine sublimit.
Keep the earlier sources and measurements intact. Verify the current gate,
check the forecast against the independent Python calculation, then freeze
inputs, predictions, checker and executable digest locally before measurement.

## Decision and observations

The Rust policy sees only declared dimensions, shape and policy. It accepts
the pinned non-null Int64 COUNT shape with one partition, no spill, 2,048,
4,096 or 8,192 rows per batch, 524,288 to 16,000,000 rows, and a group cap
of at least 65,536. M is the smaller of rows and guaranteed domain, or rows
when no domain is declared. Strict mode refuses estimates. An unsupported
shape receives no grant. No key order or realized count enters the policy.

Use the [previous replacement calculation](../query-overlap/plan.md) with
one possible extra hash entry. Take q as the next power of two covering
ceil(8(M+1)/7), b = q/2, K = pow2(M), C = 2(M−1) and P = 2(7b/8−1).
The engine sublimit is 14q + 8(K+C+N) where N is batch size. Arrow buffer
capacity is estimated as 8(K+C). T(x) = 17x + 16. Work covers the larger
of T(q) + 8(K+C+N) and T(q) + T(b) + 8(b+P+N), plus owned input, batch
metadata, the 8N scratch allowance and the unchanged empirical 2 MiB.
Reserve 16M bytes for the response at the same time. Only the table
calculation uses M+1.

Use a finite GreedyMemoryPool with an independently supplied byte limit.
Require a single Savu admit_with_completion reservation before invoking
the factory. The factory must observe the full grant before creating
the runtime or input. It owns the results under the work permit. Check
the actual finite engine cap, engine peak, both Arrow capacities, all keys
and counts, work and total allocator high-water marks and response size.
At output and after encoding, the combined reservation must remain live.
Drop work, clone the admitted response, drop the original reference and
require the whole response reservation to survive through the alias.
Require zero host and engine reservations at the end. On refusal require
zero factory calls, input rows, SQL executions and encodes. The checker
treats a one-byte excess or premature release as a failure.

## Prospective comparisons

Use the ordered [predictions](predictions.json). Stop on failure of the
one-byte-short control or invalid telemetry. Keep all other misses. Run
each case once with no replacement or retries. Expect six non-executions
and nine correct completions. Two old budgets and two one-byte shortfalls
must be refused. Strict and unsupported requests must also stop before
construction. Exact and one-byte-extra grants must complete. One input
is expected to use every byte of the engine limit. A loose domain and
absent domain separately test conservative over-reservation.

Use eight copies per key, except for the last-row comparison at 229,376
groups. There, key zero occurs 15 times and the last key only once. Move
the singleton from the last row to the penultimate row by swapping with
zero. These two fixtures have identical row counts, histograms, cumulative
group counts at every batch boundary, and admission grants. Predict equal
output buffer capacities. At full table occupancy, the final duplicate
lookup should trigger a larger hash table. Expect pool peaks of 7,897,088
and 11,567,104 bytes respectively. Capacities here are predictions about
the specific fixture, independent of the order-blind admission decision.

## Scope

Run the pinned build on native x86-64 Linux. The linux-dev VM is absent.
Use a fresh user systemd service for each case with zero swap, a 300 s
timeout and 64 MiB above the rounded host limit. Observe the actual
memory.max, swap limit, kernel peak and OOM kills. Use the original
process-wide Rust allocation observer without a sampler thread. Start the
measurement window before admission, after host and forecast construction.
Reallocation internals, native memory outside the observer and kernel
charges are outside the logical cap. The test does not enforce every heap
allocation or establish a physical bound. Record raw channels, exit codes,
binary and prediction hashes. The ordinary gate tests small unmeasured
queries, policy decisions and deliberate checker faults independently.
