# One extra group in batch one saved 6,217,728 bytes in batch 733

Two queries had the same 6,000,123 rows, 777,777 distinct keys, per-key
frequencies, 8,192-row batches and SQL plan. Only the order of the input
changed. One saw 1,519 distinct keys in the first batch. The other saw
1,520. From batch two onward their cumulative group counts were identical.

**The first query ran out of COUNT capacity with 49 groups left.** Its
vector doubled on the last batch. The second query had enough space to
finish. We predicted and then directly measured the 6,217,728-byte
difference in Arrow's COUNT buffer. The key buffer stayed the same size.

| Measurement | 1,519 groups first | 1,520 groups first |
|---|---:|---:|
| Groups through batch two | 2,124 | 2,124 |
| COUNT slots before final batch, inferred | 777,728 | 778,240 |
| Final COUNT buffer, bytes | 12,443,648 | 6,225,920 |
| Final key buffer, bytes | 8,388,608 | 8,388,608 |
| Engine reservation peak, bytes | 35,577,856 | 29,360,128 |
| Peak live Rust request growth, bytes | 87,103,114 | 85,640,898 |
| Amount above v2 work grant, bytes | 1,529,698 | 67,482 |

The difference in work peaks was only 1,462,216 bytes. An output buffer
and the highest live allocation during a query answer different questions.

## What the frozen model got right

All **11** queries matched the two individual buffer predictions and all
**252** positive engine reservation levels in order. All 11 also fit the
separate component ceilings computed without knowing the arrival history.
The first eight used the same input histogram. The three holdouts varied
row count, batch size, cardinality and domain. Every result passed the
per-key checks. All final pool balances were zero and no worker reported
an OOM kill.

| Case | Groups after batches 1 and 2 | COUNT bytes predicted and observed | Engine peak, bytes | Growth events |
|---|---:|---:|---:|---:|
| Full first batch | 8,192 / 8,192 | 8,388,608 | 31,522,816 | 14 |
| Sorted | 1,062 / 2,124 | 8,699,904 | 31,834,112 | 26 |
| Promote 1,062 | 1,062 / 2,124 | 8,699,904 | 31,834,112 | 26 |
| Promote 1,063 | 1,063 / 2,124 | 8,708,096 | 31,842,304 | 26 |
| Promote 1,519 | 1,519 / 2,124 | 12,443,648 | 35,577,856 | 26 |
| Promote 1,520 | 1,520 / 2,124 | 6,225,920 | 29,360,128 | 25 |
| Burst after 1,062 | 1,062 / 9,254 | 9,476,096 | 32,610,304 | 21 |
| Burst after 1,519 | 1,519 / 9,711 | 9,944,064 | 33,078,272 | 21 |
| Holdout narrow | 333 / 333 | 1,363,968 | 7,139,328 | 28 |
| Holdout burst | 557 / 4,653 | 2,382,336 | 11,852,288 | 19 |
| Holdout wide | 3,126 / 3,792 | 3,201,024 | 14,866,432 | 20 |

The sorted case directly confirms the [previous explanation](evidence/query-predictor-round2/v2/postmortem.md).
It used 311,296 more bytes for counts than for keys. Moving one occurrence
of each of the first 1,062 keys to the front preserved the same cumulative
history and capacities. Introducing 8,192 new groups in the second batch
changed the final capacity despite the same first batch count. A predictor
that uses only the first and final counts would miss that difference.

## What can a host know before it reads the keys?

**With a trusted batch history**, start COUNT capacity C at zero. Each
batch with g cumulative groups keeps C if g fits. Otherwise set C to the
largest of 4, g and 2C. Key storage starts at 128 and grows by individual
pushes. These rules describe specific pinned implementations. The experiment
knows the arrival schedule by construction. A general SQL planner rarely
has that information.

**With only a guaranteed group cap M**, the previous COUNT capacity at
a growth event is at most M−1 and the new length is at most M. Under this
resize rule, at most max(4, 2 × (M−1)) slots are needed. For the shared
800,000-key domain the resulting ceilings were 12,799,984 COUNT bytes,
8,388,608 key bytes, 21,188,592 combined Arrow bytes and 35,934,192 reported
pool bytes. The buffer storage is already reflected in the pool calculation.
Adding these totals would count it twice.

**For whole-query admission**, keep strict policy closed. Two runs exceeded
the v2 work grant of 85,573,416 bytes. Both fit its combined grant of
98,373,416 bytes because the response space had been prepaid. The
[follow-up calculation](evidence/query-growth/overlap.md) examines a
missing cost during table replacement. The [next study](query-overlap-result.md)
tested that hypothesis and found a case where even a lookup of an existing
key can grow a full table.

## Evidence and limits

The [local plan](evidence/query-growth/plan.md), [predictions](evidence/query-growth/predictions.json)
and source hashes were frozen before execution. The [worker](../experiments/query-predictor-round2/examples/growth.rs)
checked the actual input history during construction, measured each full
Arrow values buffer separately and observed positive reservations. The
[checker](../experiments/query-predictor-round2/growth.py) matched histories,
buffers and ordered reservation changes. The pool interface does not expose
every allocation or its exact batch.

[Raw observations](evidence/query-growth/observations.jsonl) ·
[Checked report](evidence/query-growth/report.json) ·
[Replay instructions](../experiments/query-predictor-round2/README.md#group-arrival-experiment)

Each case ran once on native x86-64 Linux, DataFusion 55.2.0, Arrow 59.3.2,
one partition, non-null Int64 keys, no spill and one output batch. Each
worker had a zero-swap cgroup with 64 MiB above its rounded logical budget.
The allocator counts successful Rust requests above baseline and excludes
internal realloc copies. Neither counter establishes a physical safety bound.
