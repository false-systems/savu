# Can the host forecast an Int64 GROUP BY before it sees the keys?

**Keep strict admission closed for this estimate.** In the original schedule,
16 of 17 completed queries fit every forecast. The remaining query finished
with correct results and zero outstanding reservations, yet exceeded its work
grant by 2,442,090 bytes. Checking only the combined grant would have missed it.

The [experiment](../experiments/query-predictor/README.md) runs DataFusion
55.2.0 with one partition, an owned in-memory input and no spilling. The host
reserves work and a binary response together before creating input. Each
case ran once in a new zero-swap Linux user cgroup. The frozen predictor
saw row count, batch size and any guaranteed key range. The runner saw the
actual number and order of synthetic keys separately.

## Original schedule

| Schedule | Completed | Expected non-executions | Forecast misses | Median excess | P95 excess |
|---|---:|---:|---:|---:|---:|
| [Main](evidence/query-predictor/report.json) | 12 | 4 | 0 | 23.29% | 991.40% |
| [Holdout](evidence/query-predictor/holdout-report.json) | 5 | 0 | 1 | 24.71% | 660.27% |

Excess is the combined grant divided by observed peak Rust allocation growth,
minus one, expressed as a percentage. Only completions count. Nearest-rank
P95 is the maximum in both small samples. The main controls refused an
estimate in strict mode, returned unknown for a string query and refused
75% and 99% budgets. The 100%, 110% and 150% runs completed. This tests the
admission decision. It does not identify the minimum memory needed to run.

- **Key range matters.** One million rows cycling through 10,000 keys peaked
  at 8,840,281 bytes both times. Knowing the guaranteed domain reduced the
  grant from 96,482,848 to 10,937,120 bytes, a factor of 8.82. A cardinality
  estimate alone cannot justify that reduction as a bound.
- **Output capacity can jump.** Moving from 1,048,576 to 1,048,577 groups
  doubled Arrow result capacity from 16 to 32 MiB. The response grew by
  16 bytes. Both runs peaked at 86,588,617 bytes before encoding.
- **The host can exceed its grant even when the pool behaves exactly as
  predicted.** On 16 million rows with 160,000 groups in 15,625 batches,
  the engine reserved a peak of 7,872,512 bytes, exactly as forecast.
  The Rust allocator peaked at 141,337,482 against 138,895,392 for work.
  Prepaying 2,560,000 bytes for the response left the combined grant only
  117,910 bytes above that peak. The response had yet to be allocated.

## Separate batch-size diagnostic

After the holdout miss, three main runs with one million distinct keys
suggested a missing cost. For 16, 123 and 977 batches, work headroom fell from 1,958,791
to 1,928,631 to 1,687,767 bytes. That works out to 281.87 and 282.04 bytes
per additional batch after accounting for the model's batch-size terms.

I froze a [follow-up prediction](evidence/query-predictor/diagnostic/plan.md)
for three new runs with 12 million rows, 40,000 cyclic keys and 100% budgets.
Only the input batch size changed. The original model and checker stayed
unchanged. Negative headroom means the observed peak exceeded the grant.

| Rows per batch | Batches | Peak bytes | Work headroom | Combined headroom |
|---:|---:|---:|---:|---:|
| 8,192 | 1,465 | 98,893,962 | 1,529,750 | 2,169,750 |
| 2,048 | 5,860 | 100,096,218 | 229,190 | 869,190 |
| 1,024 | 11,719 | 101,813,674 | −1,504,650 | −864,650 |

The [diagnostic results](evidence/query-predictor/diagnostic/report.json)
matched the predicted signs. **The numerical hypothesis failed.** The observed
changes were 295.92 and 295.93 bytes per additional batch, outside the
planned 275–290 range. Engine pool peaks and Arrow result capacities matched
their forecasts exactly in all three runs. With 1,024 rows per batch the
query exceeded even the combined grant of 100,949,024 bytes.

These results implicate batch-dependent costs beyond the modeled containers.
They do not identify the allocating call sites. Before proposing a bound,
measure live allocations during input construction, MemTable registration,
planning and aggregation separately. Account for batch metadata and copies
at each stage. A single fitted per-batch constant already failed to transfer.

The [follow-up design note](query-memory-roadmap.md) tests how spare vector
capacity and cloned batch lists could explain both rates. It proposes a
direct ownership check and keeps this experiment's verdicts unchanged.

## Audit and limits

The [environment](evidence/query-predictor/environment.txt) records the
native Linux x86-64 debug build and the original local SHA-256 manifest.
The [main](evidence/query-predictor/observations.json),
[holdout](evidence/query-predictor/holdout-observations.json) and
[diagnostic](evidence/query-predictor/diagnostic/observations.json)
observations include cgroup peaks, limits and allocator readings.
Each cgroup had 64 MiB above the rounded logical budget. No worker reported
an OOM kill. The allocator counts successful Rust allocation requests
relative to a baseline. The kernel also charges other memory. This test
establishes neither a physical limit for production nor safety under
concurrent queries. Only the two-i64 response payload has a hard size bound
under the stated domain guarantee.

From the repository root, verify the local freeze and replay the checker
without running SQL. The [ownership round](query-ownership-result.md)
added a gate task, so use the archived originals for the two v1 gate hashes.
The main check exits 0. The holdout and
diagnostic checks each exit 1 and print the preserved misses. The repository
gate runs the harness tests independently of these empirical outcomes.

```sh
d=experiments/query-predictor
e=docs/evidence/query-predictor
sed 's@  sykli\.@  docs/evidence/query-predictor-round2/baseline/sykli.@' "$e/freeze.sha256" | sha256sum --check -
sha256sum --check "$e/diagnostic/freeze.sha256"
cargo build --locked --manifest-path "$d/Cargo.toml"
bin="$d/target/debug/savu-predict"
"$bin" check "$e/predictions.json" "$e/observations.json"
"$bin" check "$e/holdout-predictions.json" "$e/holdout-observations.json"
"$bin" check "$e/diagnostic/predictions.json" "$e/diagnostic/observations.json"
```
