# Follow-up after the v1 holdout miss

This is a new diagnostic, separate from the original schedule. Leave v1
unchanged. Hold 12,000,000 rows, 40,000 cyclic keys, a tight domain and
100% budget fixed. Run each new case once in order under the same isolation.
Only the input batch size changes.

From the main million-unique cases, predict work headroom in bytes as
1,928,631 − 282 × (batch count − 123). If the work peak is the overall
peak, add 640,000 for total headroom. Expect the following signs and check
whether the observed work residual changes by 275 to 290 bytes per batch
on both intervals. A negative headroom means the forecast is too small.

| Rows per batch | Batches | Expected work headroom | Expected total headroom |
|---:|---:|---:|---:|
| 8,192 | 1,465 | 1,550,187 | 2,190,187 |
| 2,048 | 5,860 | 310,797 | 950,797 |
| 1,024 | 11,719 | −1,341,441 | −701,441 |

These diagnostic predictions do not change the grants or checker.
