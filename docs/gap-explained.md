# What the memory measurements mean

**Savu is experimental cooperative admission. It is not an OOM shield.**
This session measured memory. It did not choose or implement a new design.

## The three numbers

DataFusion is a SQL engine embedded in an application process. An **operator**
is one step of a query. Examples are reading rows, sorting them and counting
groups. Operators pass data in **Arrow record batches**: groups of rows stored
as columns.

DataFusion's **memory pool** is a reservation ledger. Operators tell it how many
bytes they want to reserve. The pool can reject a fallible reservation request.
It does not intercept every allocation the process makes.

The **allocator** supplies memory to the program. We measured Rust allocation
counts in the adversarial test. In the host test, we read jemalloc's own count
of allocated bytes. jemalloc is the host's memory allocator.

The third number is the cgroup's `memory.current`. It includes more than live
program allocations. File cache, kernel memory and pages retained by an
allocator can contribute too.

These numbers overlap. Do not add them together.

## What ran

We ran 26 configurations three times each on Linux. Every run had its own
memory-limited cgroup, with swap disabled. The harnesses were test binaries.
They did not install an allocator inside the Savu library.

The host tests used Ahti's real hot store, query engine and response encoder.
They ran existing count, distinct-payload-count and sorted-output queries.
There were 10,000, 50,000 or 200,000 records. Payload padding was 32 or 512 bytes.
All 54 host runs completed and passed the harness's row-count checks. The count
queries also returned the expected count. These were not full server-load tests.

The other 24 runs used the guarded adversarial query. It groups unique integer
keys and counts each group. There were four input sizes. Each size ran both as
one large batch and as smaller batches. Fifteen runs completed with the expected
row count. Six returned a controlled pressure error. Three were OOM-killed.

The [full report](gap-report.md) contains the byte table, every configuration,
the exact versions and links to the raw evidence.

## What the numbers show

The raw allocator-minus-pool gap is not all a query bug. The host owns stored
data before the query starts. That data contributes to allocator usage even
when the query pool is empty. We therefore also kept a query-start baseline.

The count query's largest observed increase above that baseline was about
1.32 million bytes. With 512-byte padding, distinct-payload counting showed
increases of 13.5–16.6 million bytes at 10,000 rows. At 200,000 rows, the range
was 73.6–141.0 million bytes. Sorted output also showed larger increases with
more input. These observations are not a formula or a safe memory allowance.

The sixteen-million-row query in one batch was killed in all three runs.
Before death, its pool still reported only the admitted input reservation:
129,048,576 bytes. The largest observed allocator count was 537,165,476 bytes.
The largest observed gap was 408,116,900 bytes. These traces end at the kill.
They do not reveal the complete peak.

The same input in smaller batches returned a controlled error in all three
runs. That result does not establish that smaller batches prevent every OOM.

## Why the guard can be too late

The failing operator is `GroupedHashAggregateStream`. It keeps a lookup table
of groups and growable arrays of values and group indices.

In DataFusion 55.2.0, it processes a batch before updating its reservation.
The containers can grow during that processing. Savu sees the reservation
request only afterwards. In the failing runs, the process died before the
first query growth request reached Savu.

This matches the mechanism in upstream issue
[#13831](https://github.com/apache/datafusion/issues/13831). The full report
names the source files and lines. We did not capture the precise allocation
stack at the kill. No duplicate issue was posted.

## What upstream already provides

We checked DataFusion 55.2.0 and the recorded current main revision.

PR #22626 added allocator auditing for SQL logic tests. It merged on 2 June
2026. PR #22860 reverted it on 10 June. It is not an allocator API available
to this pinned release. PR #22834 proposed an `OomGuard` example. It closed
without merging. The epic #22758 and proposal #22898 remain open.

Both checked revisions have `ArrowMemoryPool`. It connects Arrow buffer
accounting to DataFusion's pool. Its growth calls are infallible. That means
it does not supply the missing checked, before-allocation request.

## What we cannot conclude

Sampling targeted five milliseconds. Short bursts can be missed. The three
readings are sequential, not simultaneous. The Rust counter has a recorded
uncertainty bound. We have no numerical error bound for the jemalloc readings.

The table keeps separate peaks. Its gap uses readings from one sample, not
unrelated peaks. Percentages divide that gap by the reservation in that sample.
A zero reservation makes the percentage undefined. A tiny reservation can make
the percentage huge without showing a similarly huge increase caused by a query.

We have not measured cold-data queries, joins, concurrent server work or release
performance here. We have not established a universal memory bound. Admission
logic, the adapter and Lean are unchanged. The claim remains experimental
cooperative admission, not OOM protection.
