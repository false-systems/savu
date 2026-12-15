# Ownership round, local prospective plan

This is an experimental follow-up to the [roadmap](../../query-memory-roadmap.md).
The local source and schedule hashes precede measured runs. No commit or
publication is implied. Tiny correctness tests cover all four modes. The
checker test alters one byte and one owner count. The Linux native build
uses System, Arrow 59.3.2 and DataFusion 55.2.0. Keep the v1 single partition,
no-spill Int64 COUNT, owned batches and full-result output batch target.
Run 40,000 guaranteed groups, cyclic except for one sorted intervention.
The separate [v1 inventory](../../datasheets/int64-count.md) describes the
named aggregate containers and the limits of their model.

## Predictions

Use the roadmap's observed x86-64 layout as a hypothesis. For B full input
batches of 1,024 rows, payload is 8 × rows. Test original metadata
184B + 40C, a shared list clone 56B, and their sum 240B + 40C. C is next
power of two for push, B for exact allocation. The alternative of one
additional persistent clone adds 56B and one strong reference per array.
Test 1,023/1,024/1,025 and 2,048/2,049. Expect the combined component to
jump 41,200 and 82,160 bytes. At 1,025 batches expect exact preallocation
to save 40,920 bytes, holding an extra list to cost 57,400 bytes and
releasing it before polling to return the same amount. Sorted keys should
leave input metadata unchanged. No total allocator or kernel peak equality
is predicted. Compare work peaks for each matched intervention descriptively.

Read pinned MemTable scan, MemorySourceConfig and RecordBatch at the
[roadmap source locations](../../query-memory-roadmap.md). In physical-plan
execution_plan.rs 1752–1786, execute_stream consumes the plan and returns
one stream. In memory.rs 46–109 the stream owns its vector and clones or
projects the current batch. single_stream.rs 316–368 opens the child before
registering the aggregate. Expect the plan's list to give way to a stream
list, with the original retained by the context. No claim about temporary
clones between readings. The exact ordered array counts are in predictions.json.

## Direct checks and limits

Preallocate storage for weak witnesses and stage readings before baseline.
Weak witnesses keep allocation headers alive after array destruction, without
keeping payloads alive. Clear witnesses before encoding. With no sampler,
use consecutive successful Rust allocator events to measure net changes
across isolated build, witness clone/drop and intervention clone/drop.
Verify array identity for every clone, the registered list and planned
memory source. The witness copy drops before the intervention. Check actual
capacities, owner counts across all arrays at nine stage boundaries, every
key and count, no lost response grant and zero final pool balance.

The first/middle/last weak counts at the positive growth callback with the
largest cumulative allocator high are descriptive only. That callback may
follow the peak. The aggregate's internal table allocation is invisible here.
Positive shrinking delegates to the pool. A zero-byte free and caller
identity cannot be inferred. No unregistration inference. Whole-process
peaks cannot contradict a named component in this test. Unrelated frees,
realloc internals, thread activity and page charges are outside that claim.

## Execution

Run once in predictions.json order, no replacement. The 1,024 push control
must pass every direct check. Stop on invalid telemetry or worker failure.
Keep non-control misses. Each worker reserves the v1 work and response grant
together before input creation. Use a fresh zero-swap cgroup with memory.max
equal to the total rounded up to 64 KiB plus 64 MiB, timeout 300 seconds.
This is isolated logical admission with test headroom. It cannot certify
physical safety. Save raw stdout, stderr, status and both SHA-256 digests.
