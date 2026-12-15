# Enforcing the estimate before SQL

**All 15 decisions matched the frozen predictions.** Six requests stopped
before the worker built any rows. All nine admitted queries returned the
expected keys and counts, stayed within the measured work and total grants,
and released every reservation. Linux charged more than the logical host
limit in five of those nine runs.

The [experimental Rust policy](../experiments/query-predictor-round2/examples/enforce/policy.rs)
uses the [duplicate lookup finding](query-overlap-result.md) to allow for
one extra hash entry. It computes the estimate from declared constraints
alone. Savu reserves work and response bytes together before the worker
creates the runtime, constructs input or runs SQL. DataFusion gets a
finite pool within the work estimate. Production admission is unchanged.

## One byte at the host boundary

At 1,835,008 rows, 4,096 rows per batch and a guaranteed limit of 229,376
groups, the request was 36,107,280 bytes for work and 3,670,016 for the
response. The worker used eight consecutive copies of each key.

| Available host bytes | Outcome | Rows constructed | SQL executions | Responses encoded |
|---:|---|---:|---:|---:|
| 30,864,384 (previous estimate) | Refused | 0 | 0 | 0 |
| 39,777,295 | Refused | 0 | 0 | 0 |
| 39,777,296 | Completed | 1,835,008 | 1 | 1 |

The one-byte cutoff also held at 458,752 groups. At 114,688 groups the
previous budget failed and both the exact and one-byte-extra budgets
succeeded. Strict mode and the unsupported string key request stopped
before construction. In a separate case with 131,073 groups, DataFusion
used every byte of its 7,897,088-byte pool and completed.

The full host reservation was present at factory entry, at output and
after encoding. Once work dropped, the response charge stayed live through
the last client reference. A missing domain showed the cost of caution.
The host held 8,388,608 bytes for a 1,048,576-byte response because the
only guaranteed group bound was the row count.

## The final two rows matter

In a matched pair, key zero occurred 15 times and the last key occurred
once. All other keys occurred eight times. We swapped only the last two
rows, preserving every key frequency and the cumulative group count at
every batch boundary. Both received the same 39,777,296-byte grant.

| Final two keys | Peak engine reservation | Peak live Rust growth | Linux cgroup peak |
|---|---:|---:|---:|
| 0, 229375 | 7,897,088 | 23,788,381 | 31,891,456 |
| 229375, 0 | 11,567,104 | 32,570,205 | 40,845,312 |

The final duplicate increased peak engine reservations by **3,670,016
bytes** and peak live Rust growth by **8,781,824 bytes**. Both output
buffers retained the same capacity of 2,097,152 bytes each. The engine
difference matches the predicted table growth when a lookup follows the
insertion that fills the table. An admission policy that only knows the
group limit must allow for that lookup.

## What remains open

The smallest measured work margin was 2,750,643 bytes. The fixed 2 MiB
allowance remains empirical. The engine can allocate before reporting
growth, and the Rust observer measures changes in live allocations during
the query. The cgroup includes the worker and other kernel charges. Its
peak exceeded the host budget by up to 3,734,512 bytes. Each service had
64 MiB above the rounded host limit and zero swap. No OOM kills occurred.
Using the logical grant directly as a physical limit remains unsafe.

These are single runs of a pinned non-null Int64 COUNT, one partition,
no spill, on native x86-64 Linux. The next test should hold a response
open while a second query competes for the same host budget, then measure
how much physical headroom both queries need during the handoff.

The [shared host experiment](query-handoff-result.md) ran that test.
Releasing the first response let six of eight retries proceed. Two still
lacked enough capacity and stopped before construction.

[Plan](evidence/query-enforcement/plan.md) ·
[Frozen predictions](evidence/query-enforcement/predictions.json) ·
[Raw observations](evidence/query-enforcement/observations.jsonl) ·
[Checked results](evidence/query-enforcement/report.json) ·
[Replay instructions](../experiments/query-predictor-round2/README.md#enforcing-the-estimate)
