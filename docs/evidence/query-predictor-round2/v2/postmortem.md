# Why sorted-wide missed by 311,296 bytes

This analysis follows the [frozen holdout](plan.md). The checker verdict
stays failed. The only v2 change was to input accounting. Its engine and
result forecasts inherit v1's assumption that both output vectors reach the
same power-of-two capacity given the group cap.

| Quantity | Forecast | Measured | Excess |
|---|---:|---:|---:|
| Engine peak | 31,522,816 | 31,834,112 | 311,296 |
| Arrow result capacity | 16,777,216 | 17,088,512 | 311,296 |

The two differences refer to overlapping storage. Adding them would count
the same proposed correction twice. The output payload was 12,444,432
bytes, within its 12,800,000-byte bound. Work headroom was 1,807,559 bytes.

## Candidate mechanism

In DataFusion 55.2.0, `GroupValuesPrimitive::new` starts the key vector at
128 slots. Its `intern` pushes one value per new group. See
`physical-plan/src/aggregates/group_values/single_group_by/primitive.rs`
lines 122–178 and the full emission path at 194–216. In
`functions-aggregate/src/count.rs` lines 642–660, the count vector starts
empty and resizes once per batch to the cumulative number of groups.
Lines 700–707 move counts into the output. The [inventory](../../../datasheets/int64-count.md)
relates these same capacities to the reported pool size.

For the generated sorted fixture, key at row r is floor(r × 777,777 /
6,000,123). The first 8,192 rows contain 1,062 groups. A vector that starts
at 1,062 and doubles ten times reaches 1,087,488 slots. The pushed key
vector reaches 1,048,576. The difference is 38,912 i64 slots, or **311,296
bytes**. The domain cap of 800,000 limits distinct values but allows
unused capacity above it.

## Independent Rust vector replay

This uses realized group order after measurement. It does not feed that
information to the predictor. It compares two growth histories at identical
dimensions, without running another SQL query. Run with the recorded toolchain
from the repository root.

```sh
mkdir -p target
rustc --edition=2024 -o target/count-growth - <<'RS'
fn main() {
    let (rows, groups, batch) = (6_000_123usize, 777_777, 8_192);
    for sorted in [true, false] {
        let mut keys = Vec::<i64>::with_capacity(128);
        let mut counts = Vec::<i64>::new();
        for start in (0..rows).step_by(batch) {
            let end = (start + batch).min(rows);
            let seen = if sorted { (end-1)*groups/rows + 1 } else { end.min(groups) };
            while keys.len() < seen { keys.push(keys.len() as i64); }
            counts.resize(seen, 0);
            if start == 0 { println!("sorted={sorted} first={seen}"); }
        }
        let buffers = 8*(keys.capacity()+counts.capacity());
        println!("key={} count={} buffers={buffers} pool={}", keys.capacity(), counts.capacity(), 14*(1<<20)+buffers+8*batch);
    }
}
RS
target/count-growth
```

Recorded output on the pinned build follows.

```text
sorted=true first=1062
key=1048576 count=1087488 buffers=17088512 pool=31834112
sorted=false first=8192
key=1048576 count=1048576 buffers=16777216 pool=31522816
```

This reproduces both observed totals exactly. The SQL worker recorded only
summed buffer capacity, so the individual capacities remain an inference.
Test that inference prospectively by varying the number of groups introduced
in the first batch at fixed rows and total groups, then recording both output
capacities separately. Without a trusted growth schedule, evaluate a conservative
range for count capacity. Any exact point estimate still needs a fallback.
