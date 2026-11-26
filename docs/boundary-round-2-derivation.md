# Boundary round 2: source derivation

Draft PR #15 follows the [source audit](operator-audit-round-2.md).
DataFusion 55.2.0, Arrow 59.3.2, Rust 1.97.1, Linux aarch64. Citations
below are relative to the named crate's `src/`. No measurement informed
the coefficients. These are in-memory operator shapes, not ClickBench
queries and not a scan or file-backed bound.

## Fixture and scope

`N` is the input rows per batch, `B` the **full backing allocation**
reachable from each batch, `M=16` the scheduled batch count, and
`T=8192` the filter output target. The source stream is one partition
with unknown statistics. Physical operators are constructed directly,
so a planner cannot answer COUNT from a table statistic. No data source
scan is involved. The one non-null Int64 column contains consecutive
integers from zero. T1's stream projection is empty (row count retained);
T2 reads the key for its predicate and emits zero columns; T3/T4 pass
the column through. The all-true predicate is `k >= 0`, not a constant
predicate folded away. The sparse predicate is `k % 1024 = 0`, exactly
one row per 1,024 at both scheduled sizes. All T3/T4 batches are large
enough to bypass coalescing. The tiny checks verify this fixture
topology and zero-growth callback counts, not sampled byte values.

Inputs are fully materialized before baseline: T1–T3 each have M
distinct backings of `B=8N`; T4 has M slices of one allocation with
`B=8NM`. The maximum per-batch envelope is therefore `8NM` in either
family, but the two ownership cases use different reachable B values.
The query plan is the sole owner of the original batch Vec after setup.
Its stream clones batch/column references, not the value buffers.
Before collection a separate host reservation declares the unique
`8NM` bytes plus 1 MiB setup padding through the unchanged pressure pool.
The input declaration remains through result destruction, even when
the plan has dropped. It is not counted as operator growth.

## Common source facts and derived terms

| Read from source | Inference in this fixture |
|---|---|
| physical-plan `streaming.rs::StreamingTableExec::try_new,execute` 81–121 and 305–347; `execution_plan.rs::partition_statistics` 723–729 | The driver polls one synthetic stream. Empty projection preserves row count; no metadata shortcut executes. |
| physical-plan `aggregates/mod.rs::execute_typed` 1150–1159; `aggregate_stream.rs::new,aggregate_batch` 284–304, 342–399, 437–476; functions-aggregate `count.rs::CountAccumulator` 574–621 | Non-grouped Single uses one 8-byte counter. It registers at zero after constructing the accumulator; each received batch requests `try_grow(0)` after expression arrays leave scope. No positive grow or shrink for that consumer. At output, the counter can coexist with one newly materialized result. |
| physical-expr `expressions/literal.rs::evaluate` 106–110; physical-expr-common `utils.rs::evaluate_expressions_to_arrays_with_metrics` 411–425; common `scalar/mod.rs::to_array,build_array_from_option` 2754–2761, 1183–1195, 3494; Arrow-array `array/primitive_array.rs::from_value` 825–829 | COUNT expands the literal to a fresh `8s` byte value buffer for a received `s`-row batch; no validity. Later its one-row result has a separate 8-byte value buffer, not a view of the literal or the input. |
| physical-plan `filter.rs::execute,FilterExecStream::poll_next` 597–620, 1264–1342 | No pool consumer. Predicate then projection then Arrow filter then coalescer; predicate arrays are local to the call, not held during later COUNT update. |
| physical-expr `expressions/binary.rs::evaluate` 534–539, 603–649; physical-expr-common `datum.rs::apply,apply_cmp` 36–95; common `scalar/mod.rs::to_scalar` (2754–2800) | For an array versus Int64 scalar the scalar becomes a one-row, 8-byte buffer inside that kernel call. The remainder scalar (1,024) is gone before the comparison scalar (0) is made. |
| Arrow-ord `cmp.rs::compare_op,collect_bool,apply_op` 220–296, 512–546, 555–583 | Non-null primitive comparison uses one bits buffer `Q(N)=8ceil(N/64)` bytes, no validity. It coexists with the 8-byte scalar operand while the kernel returns. |
| Arrow-arith `numeric.rs::rem,arithmetic_op` 77–79, 220–245, 299–346; Arrow-array `primitive_array.rs::try_unary` 987–1011; Arrow-buffer `builder/mod.rs::new` 85–91 and `buffer/mutable.rs::with_capacity` 131–150 | Sparse remainder is one non-null Int64 value array, requested capacity `A(N)=64ceil(8N/64)`. It is live while the comparison allocates Q(N), then drops before the outer filter returns. |
| Arrow-select `filter.rs::filter_record_batch,filter_array` 225–243, 445–463, 531–551; physical-plan `coalesce/mod.rs::new,push_batch` 57–69, 90–120; Arrow-select `coalesce.rs::push_batch,finish_buffered_batch` 444–530, 547–569 | Zero output columns supply no Arrow column buffers. A one-column all-true filter slices/aliases the input; it does not allocate a new values buffer. The wrapper bypasses only above `floor(T/2)` with the relevant empty buffer state. A slice carries the full original allocation capacity (Arrow-buffer `buffer/immutable.rs::data_ptr,capacity,slice_with_length` 109–118, 190–194, 286–304). |

The exact named **transient buffer** comparison includes predicate,
scalar and literal *data buffers*, not accumulator/stream shells or
metrics. The listed counter, Vec metadata, array shells, scratch and
collector allocations are real; their capacity, overlap, compiler
layout or attribution is not reduced to an exact N/B term here.
Allocator and cgroup observations of the whole process cannot distinguish
them from background. The residual tolerance stays measured.

## Source-derived predictions by shape

`S=N/1024` for measured sparse batches. Bytes below are new above the
input baseline unless the column explicitly says **held backing**.

| Case | Between batches and during processing | Largest named simultaneous transient `C` | Query pool requests | Held result |
|---|---|---:|---|---|
| T1 | One counter plus current literal; each input has zero projected columns | `8N` | Register; M zero-byte updates; unregister; no positive growth | 8 newly allocated bytes, no input backing |
| T2 all | Predicate uses `Q(N)+8`; zero-column output has `N>T/2`, so bypasses. After mask/scalar drop, COUNT expands N literals | `max(Q(N)+8,8N)=8N` | Same M zero-byte updates; no filter callback | 8 newly allocated bytes, no input backing |
| T2 sparse | Predicate peaks at `A(N)+Q(N)+8`. Each zero-column output has `S<=T/2`; coalescer accumulates only rows, flushes full chunks and any last tail. Largest COUNT literal is `8min(T,MS)` | `max(A(N)+Q(N)+8,8min(T,MS))=A(N)+Q(N)+8` at both selected sizes | `ceil(MS/T)` zero-byte updates; no filter callback | 8 newly allocated bytes, no input backing |
| T3 | Predicate `Q(N)+8`; all-true aliases the input; bypass queues then hands off one batch per input. Collector holds M aliases | `Q(N)+8` | No registration or growth | M distinct input backings, `MB` unique bytes, zero new value bytes |
| T4 | Same predicate and bypass, but M aliased slices refer to a common input allocation | `Q(N)+8` | No registration or growth | One input allocation of `B` bytes; each slice pins all B on its own, until its last owner drops |

For T3 and T4, the driver records allocation identity, offset and full
capacity after the source plan is dropped, before the held result is
destroyed. No input data owner remains in the driver beyond the result;
the host input reservation is a separate byte grant. The predicted
T4 pin lifetime is therefore through result hold, not through the
operator reservation, which never exists. Logical slice lengths are
not added to measure capacity. No immediate physical release is claimed.

These terms are consistent with a batch-count model for the **named**
temporaries: a current predicate/remainder or COUNT literal, not one
full new array per input ever seen. The source fixture deliberately
has M preloaded input batches, and the filtered collector retains M
batch handles; its output backing is not bounded by per-batch N and B
alone as M grows. For T4 the single-backing identity is another
required assumption; a bound for an arbitrary series of slices with
different owners does not follow from the per-batch cap. Overhead of
schema, projection, stream/result Vecs, task metadata, sampling and
allocator state remains outside C. A pool observer cannot see their
lifetime, filter allocations, or a zero-sized free. These paths have
no spill; the runtime disables temporary files for the fixture and both
anchor controls use the unchanged earlier no-spill path.
