# What would make a query safe to admit?

The [ownership results and v2 holdouts](query-ownership-result.md) follow
up on the experiment proposed below. The original predictions remain here.

**A host can reserve enough memory to finish a query and still guess the
amount wrong.** Savu can already reserve work and response capacity in one
operation. The [execution test](../crates/savu/tests/execution_contract/concurrent.rs)
shows why that matters when two queries finish together. The
[predictor experiment](query-predictor-result.md) exposes the next problem.
A query used 864,650 bytes more than its entire grant, even though DataFusion
reported exactly the predicted peak reservation and returned the right answer.

Keep the predictor advisory. The first useful target for strict admission is
one inspectable path from input construction through the last response owner.
For each allocation the host and engine must be able to answer three questions.

1. What limits its size **before** it grows?
2. Which other allocations can still be live when it grows?
3. Who keeps the grant until the last owner releases the memory?

## A clue in the two different batch costs

The first cases suggested about 282 extra bytes per batch. A separate
diagnostic found about 296. There is a reason to expect the rate to change
even with identical Rust types. A vector pays for every slot it has capacity
for. An individual batch pays for its contents only when it exists.

A small [layout probe](#reproduce-the-layout-observation) built
one-column Arrow batches, cloned the list twice and dropped all three lists.
It used the same allocator observer as the predictor. It ran after the SQL
experiments and did no SQL itself. On the pinned x86-64 build, with **B**
batches and **C** slots in the original vector, the observed live bytes above
the Int64 payload were as follows.

| Live objects | Bytes above payload |
|---|---:|
| Original list with its batches | 184 × B + 40 × C |
| Original and one clone | 240 × B + 40 × C |
| Original and two clones | 296 × B + 40 × C |
| After all three dropped | 0 |

A RecordBatch slot was 40 bytes. Each clone added 56 bytes per populated
batch, consistent with a slot plus one 16-byte column reference. Its values
were shared. Going from 1,024 to 1,025 batches doubled C from 1,024 to 2,048.
The original plus one clone grew by **41,200 bytes** above payload for that
one extra batch. A flat per-batch rate misses that step.

There are concrete places to look in the pinned source. The
[runner](../experiments/query-predictor/src/runner.rs) pushes onto a new
vector. In DataFusion 55.2.0, `MemTable::scan` clones partition contents
(`datafusion-catalog/src/memory/table.rs`, lines 194–201).
`MemorySourceConfig::try_new` copies the partitions and `open` clones a
partition for the stream (`datafusion-datasource/src/memory.rs`, lines
325–331 and 79–90). Arrow 59.3.2 derives Clone for a RecordBatch containing
a vector of shared array references (`arrow-array/src/record_batch.rs`,
lines 223–232). These operations occur at different times. Their existence
alone cannot tell us how many copies survived to the allocation peak.

## How well does one live clone explain the old runs?

This is a retrospective calculation. Take the observed work peak, subtract
the v1 work forecast **excluding** its fixed 2 MiB allowance, then subtract
240 × B + 40 × C. Infer C from the next power of two for these runs. The
original SQL workers did not record C or the number of live clones.

| Saved run | B | Inferred C | One-clone model, bytes | Remaining bytes |
|---|---:|---:|---:|---:|
| unique-big-batch | 16 | 16 | 4,480 | 133,881 |
| unique | 123 | 128 | 34,640 | 133,881 |
| unique-small-batch | 977 | 1,024 | 275,440 | 133,945 |
| fixed-8192 | 1,465 | 2,048 | 433,520 | 133,882 |
| fixed-2048 | 5,860 | 8,192 | 1,734,080 | 133,882 |
| fixed-1024 | 11,719 | 16,384 | 3,467,920 | 133,882 |
| many-batches | 15,625 | 16,384 | 4,405,360 | 133,882 |
| sorted-tight | 123 | 128 | 34,640 | 449,273 |

The three diagnostic rows leave **exactly the same remainder**. That is a
reason to test the ownership explanation. It gives no license to budget
133,882 bytes for everything else. The sorted case already leaves a larger
remainder. The blind cases overestimate group storage so heavily that this
subtraction gives negative numbers. The [original verdicts](query-predictor-result.md)
stand. The [counter comparison rules](contract-procedure.md#whole-process-counter-comparisons)
explain why whole-process readings alone cannot identify live objects.

## The next experiment

Keep the original v1 files intact. Before another measured run, freeze the
new code, schedule, expected outcomes and checker separately. Start with
the same one-partition, no-spill Int64 COUNT and a guaranteed 40,000-key
domain. Check every output key and count. Vary one thing at a time.

| Test | Prediction to check | What would change our mind |
|---|---|---|
| Push 1,023, 1,024 and 1,025 full batches of 1,024 rows | With one live clone, metadata above payload grows by 240 bytes, then 41,200 | Different vector capacities, a different live owner count or a different directly observed delta |
| Preallocate exactly 1,025 slots in the last case | If capacity is exactly 1,025, the original list saves 40,920 bytes at equal population | An unchanged live list cost or spare capacity in another owner |
| Hold and release an extra batch-list clone at a fixed point | Live requests change by 56 × B in each direction while the values buffer addresses stay the same | Different backing identities or a different live delta |
| Switch cyclic keys to sorted keys at equal dimensions | Input metadata stays constant | A difference before execution sends us back to input construction |

Use direct capacity and buffer-identity checks at construction, registration,
plan creation, stream open, table growth and teardown. Keep the event log
preallocated outside the measurement window. Record which stage owned the
peak. A peak in a different stage can hide a real saving. Report that case
separately. Keep the sorted discrepancy open until a witness explains it.

## Where to take Savu

1. **Make input ownership explicit.** Compare retaining the MemTable with a
   source that produces a bounded number of batches on demand. Count queued,
   in-flight and retained batches, including any result slice pinning a full
   backing. Stop the producer when its permits run out. Test a stalled reader
   and cancellation. The [earlier input experiment](input-consumer-result.md)
   used a different construction path and left metadata costs open.
2. **Require a decision before growth.** For the audited aggregate, cover
   table replacement while both tables coexist. Either prepay a derived
   maximum or make growth fallible before allocation. Inject refusal at each
   growth point and check that the rejected allocation never starts. A pool
   callback after allocation is too late, as the [pressure audit](pressure-audit.md)
   demonstrates.
3. **Carry ownership through delivery.** Repeat the two-query test with the
   derived grants. Hold a slow response, cancel the other query and retry.
   Verify that encoding needs no second admission, every alias retains its
   charge and every grant eventually returns. Separately test physical
   headroom with allocator retention and other cgroup charges present.
4. **Give Ahti a useful decision even when strict admission is unavailable.**
   Report the plan, assumptions, work estimate, response bound and missing
   guarantees. Estimates can inform queue order. Strict execution should
   require verified input limits, covered growth paths and an applicable
   local pressure policy. Keep unsupported plans explicit. Recheck all
   assumptions after a plan, engine version or target change.

The milestone is a host that can explain **why it admitted one query and
where it would refuse the next one**. Widen the supported plan set only
after that explanation survives the [host acceptance tests](memory-admission.md).

## Reproduce the layout observation

Run the example below from the repository root on the recorded Linux
x86-64 toolchain. It expects one
build of each dependency in the predictor's debug target directory. Set
`CARGO_TARGET_DIR` to a fresh directory if several builds coexist. The
[recorded rows](evidence/query-predictor/layout/observations.txt) give B,
C, original, one clone, two clones and after-drop bytes. The first three
byte counts exclude the eight Int64 values per batch. The shared schema
predates the baseline. This is a local layout check, separate from the
frozen SQL schedules and the repository gate.

```bash
(
set -euo pipefail
d=experiments/query-predictor
cargo build --locked --manifest-path "$d/Cargo.toml"
deps="${CARGO_TARGET_DIR:-$d/target}/debug/deps"
args=()
shopt -s nullglob
for name in arrow_array arrow_schema serde savu; do
    libs=("$deps"/lib"${name}"-*.rlib)
    if [[ ${#libs[@]} != 1 ]]; then
        echo "Expected one $name build in $deps. Use a fresh CARGO_TARGET_DIR." >&2
        exit 1
    fi
    args+=(--extern "$name=${libs[0]}")
done
rustc --edition=2024 -L "dependency=$deps" "${args[@]}" -o "$deps/layout-probe" - <<'RUST'
use arrow_array::{ArrayRef, Int64Array, RecordBatch};
use arrow_schema::{DataType, Field, Schema};
use std::sync::Arc;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
#[path = "experiments/query-predictor/src/observer.rs"]
#[allow(dead_code)]
mod observer;

fn main() {
    println!(
        "RecordBatch {} ArrayRef {} Int64Array {}",
        size_of::<RecordBatch>(),
        size_of::<ArrayRef>(),
        size_of::<Int64Array>()
    );
    let schema = Arc::new(Schema::new(vec![Field::new("key", DataType::Int64, false)]));
    for n in [1, 16, 123, 1024, 1025, 1465, 5860, 11719, 15625] {
        let w = observer::Window::start();
        let mut batches = Vec::new();
        for _ in 0..n {
            let keys = vec![0i64; 8];
            batches.push(
                RecordBatch::try_new(schema.clone(), vec![Arc::new(Int64Array::from(keys))])
                    .unwrap(),
            );
        }
        let built = w.live() - 64 * n;
        let a = batches.clone();
        let one = w.live() - 64 * n;
        let b = batches.clone();
        let two = w.live() - 64 * n;
        let cap = batches.capacity() as i64;
        drop((batches, a, b));
        let end = w.live();
        println!("{n} {cap} {built} {one} {two} {end}");
    }
}
RUST
"$deps/layout-probe"
)
```
