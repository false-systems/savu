# Table replacement and COUNT growth, prospective plan

This is a new local SHA-256 freeze following the [earlier calculation](../query-growth/overlap.md).
Do not change the previous predictions or evidence. Use the same single
partition, owned Int64 MemTable, COUNT, no spill, no nulls and one output
batch as in the [group arrival study](../query-growth/plan.md). The code
uses the pinned x86-64 Linux layout, DataFusion 55.2.0, Arrow 59.3.2,
hashbrown 0.17.1 and System. The input constructor and allocator observer
are specific to this round.

## Schedule and alternatives

All rows occur in groups of eight copies of each key. Replace the first D
runs of eight equal keys by eight repetitions of keys 0 through D−1.
D is between one eighth and one quarter of batch size N. The original
histogram is unchanged. For the first batch, distinct groups equal D.
From the second batch onward the count through batch i is min(G,iN/8).

The first seven cases have 800,001 groups, 6,400,008 rows and 8,192
rows per batch. The last table doubling is expected in batch 449 when
the 458,753rd group arrives. D = 1,791, 1,792 and 1,796 place the
nearby COUNT resize in batches 448, 449 and 450 respectively. D = 1,795
also places it in batch 449 with a different prior capacity. D = 1,562
and 1,563 test whether an additional late COUNT doubling changes which
term dominates. The last five holdouts vary scale, batch size, domain
tightness and the table threshold. See [predictions](predictions.json)
for all numbers. The final loose cap permits a larger table than the
fixture will fill.

## Two forecasts

Let b be the old bucket count at the largest doubling. For g groups, take
b = pow2(ceil(8g/7))/2. Table requests T(x) are 17x + 16 bytes.
The [prior component derivation](../query-growth/plan.md) applies to the
key capacity K and COUNT capacity C in slots. COUNT starts empty, keeps
its capacity when g fits, and otherwise grows to max(4,g,2C).
The model takes the larger of two amounts in bytes.

- Final storage is T(2b) + 8K + 8C + 8N.
- Replacement storage is T(b) + T(2b) + 8b + 8P + 8N. P is the COUNT
  capacity immediately before the batch that crosses 7b/8 groups.

The history model uses the scheduled cumulative group sequence and
realized cardinality implied by the fixture. The dimensions-only model
takes g = min(rows, guaranteed domain), or rows if no domain is given.
It uses K = pow2(g), C = 2(g−1), P = 2(7b/8−1) in this large-table
regime. At a growth, the previous count capacity is strictly below the
new required length, which gives these ceilings under the stated rule.
Both retain the v2 allowances for input, indices, scratch, batch lists,
runtime and response. The 2 MiB fixed term remains a hypothesis.

Admit the **dimensions-only** grant, computed by the Rust worker without
access to the fixture. The history forecast and the original v2 estimates
are comparisons on the same recorded trace. Do not rerun with different
grants. A work or total peak above either new estimate fails that forecast.
Preserve v2 shortfalls separately. As a secondary check, expect the new
table allocation event to equal the work high-water mark in every case
except late-double, where the final storage term is larger. Report this
comparison separately. It is not a criterion for the component checker.

## Event witness

Use the [source inventory](dependencies.sha256). In hashbrown raw.rs
201–235 the layout includes 16 bytes per entry, one control byte per
bucket and a 16-byte control group. In resize_inner at 2885–2956 the new
table is allocated, entries are copied, tables are swapped and the old
allocation is released. In physical-plan aggregates/aggregate_hash_table/
common.rs 188–213, interning precedes count updates. single_stream.rs
438–466 resizes the reservation after aggregating the batch.

The current-thread worker logs successful Rust global allocation requests
from admission through response drop. Use a fixed 256-entry atomic log
for events crossing or above 128 KiB and count all sizes toward live bytes.
No sampler thread. Log exhaustion, mismatched lifetimes, retained large
allocations and missing identities are invalid evidence. Use the actual
unsliced output addresses to identify the key and COUNT requests, following
successful reallocations across moves. Reused freed addresses start new
identities. Raw pointers never enter the saved trace.

Require unique allocation births with the two layout sizes. Check both
requests and both output lineages are simultaneously live at new-table
allocation. Check the key and COUNT capacities at that instant, the new
allocation and old free within their predicted positive growth callback
interval, and the nearby COUNT resize within its predicted interval. If
COUNT grows in the same batch, expect the old table free before COUNT
growth. Require the exact ordered pool levels, both final buffer capacities,
the actual input history, correct output and zero remaining reservations.
The last allocation ordinal visible to a callback defines its upper
endpoint. Batch attribution uses the forecast pool sequence. No engine
type tag, direct batch number, exact caller identity or zero-byte free is
visible. Table identity is conditional on the pinned layout. Internal
realloc copies and page residency remain outside the request counter.

Run once in order, preserving failures. Stop on failure of the first control
or invalid evidence. No retries, replacement cases or fitting. Record raw
worker stdout, stderr, status, binary digest, cgroup peak and limits. Use
a fresh zero-swap service per worker, limit the runtime to 300 seconds and
round the combined logical grant up to 64 KiB before adding 64 MiB physical
test headroom. There is no physical safety claim. The tiny correctness
test runs with event collection disabled. The synthetic tests check
address reuse, moves, missing drops, incorrect timing and event order.
