# Stage 1: pool-effect readings and teardown derivation

The user accepted pool-effect coverage after the initial Stage 1a stop.
The governor's exposed pool effects are the intended measurement boundary.
This file is frozen with the prediction and checker before sampled execution.

Freeze this file before sampled execution. Corrections belong in a separate
post-hoc report. Base: PR #10 at `6c29b301d23997558d14fb433578a561045e8ccb`.
Diagnostic changes do not change library admission, the adapter or Lean.

## Conditions and source

DataFusion 55.2.0, Arrow 59.3.2, hashbrown 0.17.1, Rust 1.97.1.
Linux aarch64, little endian, NEON. One partition. Non-null keys.
Sixteen million input rows. Owned batches of 8,192 rows. Output batch target
16 million. Temporary files disabled. COUNT, COUNT+SUM(key), fixed Utf8
COUNT and varying Utf8 COUNT have the meanings in the previous derivations.
The lockfile also contains datafusion-common-runtime 55.3.0; the audited
aggregate and reservation code is 55.2.0.

**S** denotes source. **I** denotes inference or arithmetic. **J** denotes
a judgment made before execution. This index specifies pinned functions and
lines. The linked earlier derivations retain their detailed buffer inventories.

| ID | Pinned file, function and lines | Fact |
|---|---|---|
| S1 | [datafusion-execution 55.2.0, memory_pool/mod.rs](https://docs.rs/crate/datafusion-execution/55.2.0/source/src/memory_pool/mod.rs), MemoryPool 188–228; MemoryConsumer::register 341–350; SharedRegistration::drop 363–367; free 393–399; shrink 406–417; resize/try_resize 442–462; grow/try_grow 465–477; Drop 518–522 | Pool callbacks expose register, unregister, grow, try_grow and shrink. Grow changes the reservation's own size after the callback. Shrink changes it before the callback. Free swaps to zero and calls shrink only for a nonzero release. |
| S2 | [physical-plan 55.2.0, aggregates/single_stream.rs](https://docs.rs/crate/datafusion-physical-plan/55.2.0/source/src/aggregates/single_stream.rs), fields 87–102, state 136–158, handle_reading_input 438–479, handle_producing_output 665–697 | Batch aggregation precedes reservation resize. Successful final output drops the table and resizes to zero while the output batch is alive. Reservation is declared before state. |
| S3 | [physical-plan, aggregate_hash_table/common.rs](https://docs.rs/crate/datafusion-physical-plan/55.2.0/source/src/aggregates/aggregate_hash_table/common.rs), aggregate_batch_inner 188–213, next_output_batch_inner 225–268, memory_size 271–287, start_output 341–349 | Intern keys, update accumulators, then report key store, accumulators and index capacity. Full output moves state. |
| S4 | [COUNT+SUM derivation](count-sum-derivation.md#pinned-source-index), S1–S13 | Primitive key, count and sum Vec layouts, null-state exclusion, table layout and pinned Vec growth rule. Reused source arithmetic, not a fit to prior runs. |
| S5 | [Utf8 derivation](string-key-derivation.md#pinned-source-index), S1–S12 | ArrowBytesMap layout, offsets, bytes, hashes, group indexes, COUNT and full-output movement. |
| S6 | [Arrow buffer 59.3.2, buffer/immutable.rs](https://docs.rs/crate/arrow-buffer/59.3.2/source/src/buffer/immutable.rs), Buffer::from_vec 128–132; [bytes.rs](https://docs.rs/crate/arrow-buffer/59.3.2/source/src/bytes.rs), Bytes::drop 200–210 | Moving Vec into Arrow preserves its allocation. The last standard buffer owner deallocates its original layout. |
| S7 | [Rust 1.97.1, std/sys/alloc/unix.rs](https://github.com/rust-lang/rust/blob/1.97.1/library/std/src/sys/alloc/unix.rs), System::alloc 8–27, dealloc 47–48, realloc 52–58 | System uses libc malloc/aligned allocation, free and realloc. A Rust deallocation does not specify when physical pages leave the cgroup. |
| S8 | Savu base, crates/savu/src/admission.rs, Admitted fields 19–31; pressure.rs, reserve_with 177–195, observe_status 198–219, PressurePool 285–322 | Admitted value drops before its reservation. Guard deducts margin and pending promises from observed remaining room. Promises remain charged until shrink. |
| S9 | [Rust destruction rules](https://doc.rust-lang.org/reference/destructors.html#destructors) and S2 field declarations | Struct fields drop in declaration order. Cancellation releases the aggregate reservation before destroying its state. This is a language-rule inference, not a time measurement. |

## What the diagnostic can observe

S/I: `PoolEffectPool` wraps the unchanged PressurePool and GreedyMemoryPool.
It records every delegated grow, try_grow, refused try_grow and shrink in
order. It reads the allocator after the delegated call. It records the pool
total and the reservation size visible inside that callback. The trace has
4,096 preallocated entries. Overflow and failed output are explicit errors.
Records named `pool_effect_reading` are written before callback return, not
buffered until process exit. Register and unregister are recorded too, with
the allocator count and bound at that instant. S1 calls register before creating
the shared registration. Its Drop calls unregister after the last reservation
sharing it is destroyed. This observes registered-consumer lifetime, not a proof
that all associated memory has gone. A lifecycle unit test checks split/drop.

The three accepted limits are mandatory in reports and derived datasheets:

1. A nonzero free effect is recorded as shrink, not a separately identified free.
2. A zero-byte free is **not observable**. It is never inferred from silence.
3. Caller identity is **not observable**. Free, explicit shrink, smaller resize
   and drop can produce the same effect.

Run configuration names its intended path: completion or cancellation. An error
outcome is labelled error. Attribution to a release code path comes from that
experiment design and outcome, never from a callback-name guess. A killed trace
without an outcome has no inferred completed release path. No DataFusion
instrumentation is added. Registration and unregistration remain distinct
observable lifetime events, even when their byte effect is zero.

The parity test compares the same operation sequence with and without the
wrapper. It includes refusal, infallible over-limit growth, shrinking resize,
free, zero free, split and drop. A deliberate one-byte delegation mutation
made it fail. Restoring delegation passed. This is a test of that sequence,
not a proof that diagnostic overhead cannot affect physical admission.

The existing CountingAllocator<System> reports requested live Rust bytes.
Its recorded unsettled-byte bound is retained at every reading. A synchronous
read does not remove that uncertainty. H denotes whole-process allocator
growth from the run's query-start baseline. It is not aggregate-only memory.
Pool, allocator and cgroup reads are sequential, not an atomic triple.
Pool-event, phase and ordinary-sample elapsed clocks have distinct origins.
Use event sequence and log order across streams; subtract timestamps only
within the same clock family.

## Arithmetic at completed batch boundaries

I from S3–S5: let q be buckets, K key capacity, C count capacity, S sum
capacity, and n group-index capacity. Capacities count elements unless stated.
For primitive keys, report `14q + 8K + 8C + 8n`, plus `8S` for SUM.
Stable named storage is `17q + 8 + 8K + 8C + 8n`, plus `8S` for SUM.
At full 8,192-row batches n=8192. Key Vec starts at 128 and doubles.
COUNT and SUM resize at batch end to max(required groups, twice old capacity).
The table starts at 256 buckets and doubles when groups exceed `7q/8`.
The checker derives the entire Int64 reservation sequence from these rules.

For Utf8, reported size is `28q - 7168 + D + 4O + 8C + 8h + 8n + 160`.
Named stable storage is `33q + 8 + D + 4O + 8C + 8h + 8n`.
D is byte capacity, O offset capacity, h hash capacity. Both h and n are
8192. D doubles from 8192; offsets include a terminal offset and grow by the
pinned Vec rule. S5 explains the constant terms and each reported estimate.

At the final table doubling, b becomes 2b. For the scheduled 1M and 8M
cases b is respectively 1,048,576 and 8,388,608. The following are derived
named-container values, not whole-process counters.

| Shape | Reservation before growth | Reservation after batch | Stable state after batch | Overlap during rehash | Retained output |
|---|---|---|---|---|---|
| Int64 COUNT | 30b+65536 | 44b+65536 | 50b+65544 | 67b+65552 | 16b |
| Int64 COUNT+SUM | 38b+65536 | 52b+65536 | 58b+65544 | 75b+65552 | 24b |
| Fixed Utf8 COUNT | 56b+124064 | 84b+124064 | 94b+131080 | 127b+131088 | 28b |
| Varying Utf8 COUNT | 72b+124064 | 100b+124064 | 110b+131080 | 143b+131088 | 44b |

## Drops and cancellation

I from S2–S6: completed output owns its value buffers, including spare
capacity. The query future is dropped before the held-result reading.
Dropping the collected result returns those named allocations. It also frees
some metadata. The exact whole-process change is not derived: unrelated
runtime, sampler and formatting work can change during the interval.

Input drop first removes the registered table, then drops the admitted owned
batches. The query future no longer owns an input stream. Named input payload
is 128,000,000 bytes for Int64; Utf8 also has one terminal offset per batch.
The source formula is `V + 4*(16000000 + 1954)`, where
`V = floor(16000000/G)*bytes(G) + bytes(16000000 mod G)` and
`bytes(g)=16g` for fixed keys, or `16g+136*floor(g/17)+r*(r-1)/2` for varying
keys, r=g mod17. Reservation P0 adds 1,048,576 bytes to the named input bytes.
Other input object allocations are not included in that named payload.

**J:** end of process scope means end of the *workload* scope: after context,
runtime and schema drop. The observer, pool and trace remain alive so a reading
can be made. No in-process reading after process death is claimed. Absolute
allocator bytes after each drop, and the workload-scope metadata delta, are
not predictable from the audited engine source alone.

**J:** cancellation uses a diagnostic StreamingTable instead of MemTable.
Its partition yields the same owned batches. After a successful reservation
reaches the final-growth batch value, the next input poll returns Pending.
The driver then drops the collection future. No timer decides the trigger.
The actual plan and consumer name must establish one Single aggregate.
S: datafusion-catalog 55.2.0 `src/streaming.rs`, StreamingTable::try_new 50–72,
sets `infinite: false`. The diagnostic does not enable infinite-table mode.
The trigger values are `44*8388608+65536` for COUNT and
`100*8388608+124064` for varying Utf8. Before dropping the future, the last
batch update is complete. No output has been produced.

I from S2/S9: on cancellation, input and metrics fields drop first. The
reservation's Drop then calls free/shrink. The state still owns its table,
keys and accumulator buffers at that callback. They survive through callback
return and reservation-field destruction, until the next state-field drop.
This is the lifetime in code terms; no duration in milliseconds is derived.
Named state at the release call is `50b+65544` or `110b+131080`. Whole-process
H at that instant also contains excluded metadata and process growth.

## Capacity boundary

I from S4: for 1,048,576 groups the key and count capacities are each 1,048,576.
For 1,048,577 they each become 2,097,152. Table capacity is unchanged across
this boundary. Full output moves both vectors without shrinking.
Output buffer capacity is therefore **16,777,216** versus **33,554,432** bytes:
exactly twice, despite only 16 additional logical value bytes. The prediction
concerns buffers, not doubling of the entire process or cgroup.

## Allocator and physical-charge uncertainty

S7 plus the recorded native environment: CountingAllocator<System>, glibc
2.39-0ubuntu8.12. No LD_PRELOAD, GLIBC_TUNABLES or listed MALLOC overrides are
set in the launch environment. The environment file records loader-reported
malloc tunables. Zero there is not claimed to be an effective runtime
threshold; adaptive policy and arena state are not inspected.

The fall in memory.current and its timing are **not predictable** from these
sources. Page residency, allocator retention, kernel accounting and other
charges differ from requested allocations. No malloc trim or allocator tuning
is performed. A fixed 400-reading window after each drop observes this only.

Judgments: named buffers exclude metadata (alternative: inventory all process
objects, currently not derived); event-driven cancellation changes the source
node (alternative: wall-clock cancellation, rejected as nondeterministic);
workload-scope end leaves the observer alive (alternative: external observer,
which cannot read the in-process counter after exit); finite settlement uses
a 64 KiB band and 200 ms minimum (alternative: longer windows, not run here).
None of these choices turns an unknown absolute counter into an exact value.
