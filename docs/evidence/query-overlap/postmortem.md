# The first model waited one group too long

The [frozen report](report.json) rejects 11 of 12 cases. All 12 allocator
peaks fit both prospective work estimates. The control matched every
comparison. Its matching pool levels did not establish the exact batch
where growth occurred. Several events can be invisible between callbacks.

## Mechanism

In DataFusion 55.2.0, aggregates/group_values/single_group_by/primitive.rs
lines 138–181 calls hashbrown's `entry` on each non-null value. In hashbrown
0.17.1, table.rs 412–424 calls `find_or_find_insert_index`. In raw.rs
1120–1135 that function reserves space for one insertion **before** it
checks whether the key exists. When no growth slots remain, even an
occupied lookup can grow the table. The insertion budget and the number
of distinct groups need separate calculations.

The first schedule hits 458,752 groups exactly at the end of batch 448.
That last new key occurs eight times, so seven further lookups follow
within the batch. The forecast put replacement in batch 449, on group
458,753. The new mechanism places it during batch 448.

In the case originally called before, the predicted COUNT capacity at
replacement was 7,335,936 bytes. The allocation linked to the returned
count column held 3,667,968 bytes. The new table appeared at allocation
ordinal 29,051, the old one was released at 29,052, and COUNT grew at
29,053. The holdout-before case also reversed the expected order.
The other nine rejected cases had the expected capacities at replacement
but different reservation sequences and therefore different callback
indices. Two table timing flags can refer to the same replacement because
the checker tests allocation and release separately.

## New hypothesis

At each full or partial batch end in this specific generator the last
key has already appeared. With g groups then visible, predict table
capacity for g+1 possible entries. Keep the actual g for key and count
vectors and response size. With only a guaranteed cap M, use M+1 to size
the table. This is a conservative replacement rule for these monotone,
insertion-only tables. An arbitrary stream can introduce its last key on
the very last row, in which case there may be no subsequent lookup.

The separate [retrospective analysis](retrospective.json) matches all
12 saved traces. The first verdicts stand. The new mechanism still needs
the [fresh cases](duplicate/plan.md). The allocator provides size, lifetime
and output lineage. The source inspection explains the inferred trigger.
No direct engine batch hook or table type tag was available.
