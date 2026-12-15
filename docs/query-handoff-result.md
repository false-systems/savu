# Admission while a client holds a response

**All four races admitted exactly one of two contenders.** Across 11
scheduled runs, 24 queries completed and 10 attempts were refused before
constructing any input. Every host ended with zero reservations. Linux
charged more than the logical budget in 10 of the 11 runs, with a maximum
difference of **40,770,544 bytes**.

The [worker](../experiments/query-predictor-round2/examples/enforce/handoff.rs)
uses the [same experimental admission policy](query-enforcement-result.md)
for each query. A client keeps the last reference to the first response
while one or two threads request admission from a shared finite pool.
Each admitted query has a separate finite DataFusion pool. Two contenders
start at a barrier. The winner keeps its response through both joins, so
even a late contender encounters a live charge. The threads compete for
admission. Only one SQL execution runs at a time.

## What buys a second query

At 229,376 groups the first response held 3,670,016 bytes and each new
query requested 39,777,296 bytes, including its own response.

| Host budget | First response | Contenders | Admitted immediately | Retry after first release |
|---:|---|---:|---:|---|
| 43,447,311 | Held | 1 | 0 | Completed |
| 43,447,312 | Held | 1 | 1 | Unneeded |
| 43,447,312 | Released early | 1 | 1 | Unneeded |
| 43,447,312 | Held | 2 | 1 | Completed |

In the race, the winning response held another 3,670,016 bytes. Releasing
the first client left exactly enough for the refused request to retry.
After that retry, the two clients held 7,340,032 bytes together. Dropping
their references returned the balance to 3,670,016 and then zero. The
same sequence held at 114,688 and 458,752 groups.

**A release alone cannot authorize a retry.** With a guaranteed domain of
120,000 keys and only 65,536 actual groups, the first client held 1,920,000
bytes for a 1,048,576-byte payload. Budgeting only the payload beside the
next query led to refusal. Budgeting the entire reservation let one
contender in. Its larger response held 3,670,016 bytes, so releasing the
first client still left the retry 1,750,016 bytes short. The pool refused
it before construction. Another control remained one byte short even
with no clients left. Six of eight explicit retries completed.

## Physical memory during the handoff

All measured peaks of live Rust allocation growth stayed within the host
budget. These cumulative cgroup peaks include startup and other charges
outside the Rust observer. All figures are bytes.

| Run | Host budget | Live Rust growth | Linux after first query | Linux after contenders | Final Linux peak |
|---|---:|---:|---:|---:|---:|
| Exact, response held | 43,447,312 | 36,240,728 | 40,730,624 | 62,644,224 | 62,644,224 |
| Exact, released early | 43,447,312 | 32,570,573 | 40,849,408 | 62,959,616 | 62,959,616 |
| Two contenders | 43,447,312 | 36,241,360 | 40,857,600 | 62,672,896 | 66,338,816 |
| Largest race | 84,669,456 | 72,220,624 | 74,403,840 | 118,984,704 | 125,440,000 |

Releasing the first response early reduced measured live Rust growth by
3,670,155 bytes. The Linux peak was 315,392 bytes higher in that run.
Each schedule ran once. This comparison cannot identify the cause of the
gap or establish a safe physical margin. Each process had a fresh zero-swap
cgroup with 64 MiB above the rounded host budget. No OOM kills occurred.

The next experiment should compare reuse of one execution thread with a
fresh thread per request. Hold the grants and release order fixed. Sample
current cgroup charges and anonymous memory after each drop alongside live
Rust bytes, so retained pages can be distinguished from earlier peaks.

The [thread placement study](query-retention-result.md) ran that comparison.
The largest increase came when execution moved from the main thread to
workers. Anonymous memory stayed flat during the half-second idle window
after all reservations dropped.

## Evidence

We used native x86-64 Linux because the linux-dev VM was unavailable.
Queries used sorted, non-null Int64 keys, one partition, COUNT and no spill.
The [predictions](evidence/query-handoff/predictions.json) allowed either
thread to win. All 11 runs matched the predeclared balances, engine peaks,
output buffer capacities and outcomes. The worker checked keys and counts
before delivery. The host policy remains experimental.

[Plan](evidence/query-handoff/plan.md) ·
[Raw observations](evidence/query-handoff/observations.jsonl) ·
[Checked results](evidence/query-handoff/report.json) ·
[Replay instructions](../experiments/query-predictor-round2/README.md#sharing-a-host-with-a-live-response)
