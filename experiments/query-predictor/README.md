# Predicting Int64 GROUP BY memory

This standalone experiment asks whether a forecast made **without seeing the
keys** covers observed Rust allocation requests for a complete query and its
binary response. It uses DataFusion 55.2.0, Arrow 59.3.2 and hashbrown 0.17.1.
It does not enable automatic admission in Savu or Ahti.

## Reproduce

From this directory, with the repository Rust toolchain, run

```sh
cargo build --locked
bin=target/debug/savu-predict
"$bin" predict workload.json > predictions.json
"$bin" predict holdout-workload.json > holdout-predictions.json
"$bin" run predictions.json fixtures.json --isolated > observations.json
"$bin" check predictions.json observations.json > report.json
"$bin" run holdout-predictions.json holdout-fixtures.json --isolated > holdout-observations.json
"$bin" check holdout-predictions.json holdout-observations.json > holdout-report.json
```

The optional `--isolated` flag requires a Linux user systemd instance with
cgroup v2 memory accounting. Each case gets a fresh service, no swap, a
300-second runtime limit and a physical limit of the logical pool budget
rounded up to 64 KiB plus 64 MiB for unmanaged costs. An unsupported case
gets just the margin. The worker checks its limits before execution and
records the absolute cgroup peak and OOM kills before exit. The 64 MiB is
a test setting. Without the flag the worker inherits its caller's memory
limits and has no dedicated physical limit or timeout. Use the small cases
first. The default schedule includes 16 million rows.

All commands write JSON to stdout. Progress goes to stderr. `run` preserves
worker failures in the output and exits unsuccessfully if any worker fails.
`check` returns nonzero for unexpected outcomes or misses. Read the report
even on failure. No command updates the model from the measurements.

## What is frozen

- The workload contains case IDs, shape, row count, batch size, optional
  guaranteed nonnegative key domain size, logical budget percent and strict
  policy. The separate fixture gives actual distinct count and order. The
  runner validates that each fixture fits its promise before starting workers.
  A planner's estimated distinct count would not be a domain guarantee.
- The predictor takes the smaller of rows and domain size, or rows alone
  if no domain is known. A supported query receives an **estimate** with a
  **bounded response payload**. An unsupported shape, architecture or
  dimension receives **unknown**. Strict mode refuses all whole-query
  estimates. The other cases explicitly test experimental admission.
- Before a measured run, freeze both prediction files, input lists, the
  model and checker. The checker recomputes the frozen forecast, checks its
  raw SHA-256 against the observation file, validates the canonical fixture
  hash, and checks schedule length, order and IDs. Hashes detect drift.
  They do not authenticate results.
- Run the main list once in order, then the separate holdout list once.
  No tuning, replacement or retries. Preserve failures and evaluate each
  case separately. The holdout changes order, row counts, domain tightness
  and batch count. It is synthetic and designed in advance.

## Model v1

The fixed query is `SELECT key, COUNT(*) AS n FROM t GROUP BY key`.
One partition, non-null Int64, owned input batches, no spill, output batch
target equal to total rows. The runner constructs a MemTable and checks the
physical plan and positive reservation consumer. The generated inputs cycle
through all keys, spread sorted keys across the rows, or put all repeats on
key zero. The result encoder verifies every count, rejects duplicates and
writes two little-endian i64 values per group at the key's offset.

The [component inventory](../../docs/datasheets/int64-count.md) describes the
underlying container sizes. Here R is rows, G the declared group cap, N the
smaller of batch rows and R, and pow2 rounds up to a power of two. Use q =
max(8, pow2(ceil(8G/7))) buckets and b = q/2. Table storage T(q) = 17q + W
includes 16-byte entries plus control bytes. W is 16 on SSE2 x86-64 and 8 on
little-endian NEON AArch64. The minimum sizes approximate tiny tables.

| Component | Forecast in bytes |
|---|---:|
| Owned input | 8R |
| Batch group indices I | 8 × pow2(max(4,N)) |
| Key and count capacities C | 16 × pow2(max(4,G)) |
| Reported engine peak | 14q + C + I |
| Stable containers | T(q) + C + I |
| Last table replacement | T(b) + T(q) + 16b + I |
| Work | 8R + max(stable, replacement) + 8N + 2 MiB |
| Output | 16G |
| Total grant | Work + output |

The extra 8N models a literal array. The fixed 2 MiB is a hypothesis for
runtime, planner, sampler and metadata. Key order, initial count allocation,
batch boundaries and vector growth may invalidate the capacity approximations.
The replacement term models simultaneous old and new storage. It is not a
general bound on every transient. The test deliberately includes the
1,048,576 to 1,048,577 group transition and many small batches.

## Acceptance and measurement

The host asks Savu for the work and output together before input creation.
The engine pool is a sublimit inside work. A separate pool request during
encoding would invalidate this experiment. Below 100% a budget refusal is
expected, and at or above 100% the estimated policy expects full completion.
The 75/99/100/110/150% cases test that admission decision. No refusal counts
as coverage of an executed query.

Each worker starts a fresh process. The Rust global allocator observer tracks
net requested bytes and the high-water mark at successful allocation events
relative to the pre-admission baseline. The work peak ends before encoding.
The total peak includes encoding, teardown and sampler shutdown. Reallocations
count the change in request size. Internal copies, native allocations outside
the global allocator, page residency and allocator retention are outside this
counter. Cgroup sampling targets 5 ms, and missing samples are reported as
null. Signed live deltas cover the held result, response after work release
and final teardown. They are whole-process readings. Elapsed time spans
admission through response release and includes runtime and input setup.

The offline checker flags any excess in work, total, engine pool peak, output
capacity or wire size. It also checks group count, final pool balance and
the required isolation records. Excess percent is 100 × (estimated total /
observed allocator peak − 1). A positive number means unused forecast
capacity. A passed case describes that run only. The test makes no claim
about arbitrary SQL, file decoding, concurrency or production OOM safety.
