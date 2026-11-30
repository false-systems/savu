# Owned buffers and group state — 2026-11-20

**Later follow-up:** a separately authorized [rerun](group-count-rerun.md)
produced a valid third high-cardinality observation. This original report and
its damaged-run warning describe the original matrix; the original records
remain unchanged. The new attempt is separate evidence, not a recovered record.

**Experimental cooperative admission, not OOM protection.** Evidence only:
no admission design, library, adapter or Lean changes. DataFusion was not patched.
No upstream issue or PR was opened or drafted.

**Partial completion:** all 21 requested processes ran. Twenty traces have valid
summaries. The third 16-million-group cardinality trace contains interleaved JSON
records that the strict reporter rejects. Its raw outcome is a cooperative refusal;
its summary metrics are unknown. Experiment work stopped at this reporting block.
No record reconstruction, replacement run or imputation was performed.

## 1. Upstream reasons

These statements come from the previous session's
[linked upstream assessment](batch-bound-report.md#2-why-upstream-changed-course)
and its retained GitHub responses. This session did not independently refresh
their current statuses.

### Maintainers' and author's statements

- Revert [#22860](https://github.com/apache/datafusion/pull/22860) called the
  #22626 accounting checks “overly strict”. It said contributors should not face
  stricter standards in SQL logic tests than in the contributor guide.
- 2010YOUY01
  [explained](https://github.com/apache/datafusion/issues/22723#issuecomment-4632466216)
  that DataFusion intentionally accounts for selected operator-managed memory,
  not every allocation. The proposed check enforced an invariant absent from
  the documented accounting model.
- Andrew Lamb
  [requested the revert](https://github.com/apache/datafusion/issues/22723#issuecomment-4651736346),
  warning that imposing desired invariants through the test suite would leave
  maintainers chasing discrepancies rather than establishing a coherent design.
- On [#22834](https://github.com/apache/datafusion/pull/22834), Andrew Lamb
  [asked whether the wrapper was DataFusion-specific](https://github.com/apache/datafusion/pull/22834#pullrequestreview-4460752118)
  because it operated at the allocator rather than through the memory pool.
  He suggested a standalone crate. The author
  [acknowledged](https://github.com/apache/datafusion/pull/22834#issuecomment-4663443727)
  that suggestion. The recorded status was closed, unmerged.

### Interpretation, not a maintainer claim

The revert concerned an accounting-contract mismatch. It did not establish
that gaps are harmless or bounded by one batch. The visible #22834 discussion
supports a placement/scope concern. It does not establish a technical safety
verdict or a performance rejection. The unstable allocation-error hook is a
caveat in that PR's body, not an evidenced closing reason.

## Method and unchanged conditions

Measured harness commit: `af6580e3c2b8b0895cf62a257580a1c2e89c8fb3`.
Report-only parser follow-up: `69333d0`. Native Linux build before execution;
no measurement was rerun after observing its result.

- DataFusion 55.2.0, Arrow 59.3.2.
- Exactly 16,000,000 rows, one non-null Int64 column named `key`, eight value
  bytes per row. SQL remains
  `SELECT key, COUNT(*) AS n FROM input GROUP BY key`.
- Dedicated single-process 512 MiB cgroup: `memory.max=536870912`,
  `memory.swap.max=0`. Greedy pool 448 MiB under the unchanged PressurePool;
  allowance 32 MiB, observation age 250 ms, one partition.
- Execution batch setting stays **16,000,000**, as in the previous controlled
  experiment. Only input batching varies in task 2; only key cardinality varies
  in task 3. No additional execution setting is changed to 8,192.
- Each run has a fresh process/cgroup. Query-time input reservation is always
  **129,048,576 bytes**. All copied input batches remain resident in the MemTable;
  this experiment does not introduce streaming.
- Linux 6.8.0-149-generic aarch64, Lima `linux-dev`, four vCPUs, Rust 1.97.1.
  Debug/test profiles without debug info. Runs are sequential; no concurrent
  Savu build during measurement. Host scheduling is not performance-controlled.
- CountingAllocator<System> is installed in the test binary, not the library.
  The sampler targets 5 ms, reading pool, allocator, then cgroup sequentially.
  Samples cover query planning/execution/collection, not fixture construction.
  Collected results remain alive through the end sample.
- Success requires every output key exactly once and its expected COUNT.
  Validation occurs after final sampling so its `seen` vector is not included
  in the query-time peaks. A refusal requires the typed physical-pressure
  error, not an arbitrary failure.

**Metric definitions:** peaks are independent sampled maxima, not simultaneous.
Gap is the largest signed `allocator - pool` within a sequential sample.
Percentage is `100 × gap / pool` at that same sample, not at peak pool.
A zero denominator would be undefined; none of the valid maxima here has one.
Negative gaps are retained, not clamped to zero. The counter's unsettled bound
at the maxima is 131,072 bytes. This is not an atomic or continuous-peak claim.

No OOM kill was reported in these 21 runs. Had a kill occurred, its trace would
be partial, not a full peak. The damaged trace below is partial evidence for
a different reason: serialization interleaving.

## 2. Owned-buffer batch experiment

All keys are unique: values 0 through 15,999,999, in the original order.
The new `owned ROWS GROUPS` diagnostic mode first creates the original array.
Each chunk is deep-copied through `chunk.to_vec()` into a new Int64Array.

Before query registration, the harness checks and records:

1. Every copied buffer has one buffer owner and capacity exactly rows × 8.
2. Every allocation address range is disjoint from the still-live original.
3. Sorting copied address ranges shows no pairwise overlap.
4. Every copied value equals its corresponding original value; total rows match.
5. The original buffer has one owner before drop. After dropping its admitted
   owner, a weak reference to its array no longer upgrades.
6. The original reservation has been released: the remaining pool reservation
   is 129,048,576 bytes.

The original and copies each have their own reservation while coexisting.
This does not pretend that deep-copy construction fits in one input reservation.
Only the copied reservation remains before the query starts. These are ownership
checks, not proof that malloc immediately returns freed pages to the kernel.

The nine `ownership_proof` records and `batch_configuration` records are in
the raw logs and summaries. Largest owned buffer sizes are **8,388,608**,
**524,288**, and **65,536** bytes for the three arms. No batch retains the
original 128,000,000-byte buffer. Nevertheless, the sum of all live input value
buffers is still **128,000,000 bytes**, because all 16 million rows are prebuilt.

| Input rows per owned batch | Run | Outcome | Sampled peak pool | Sampled peak allocator | Sampled peak memory.current | Largest same-sample gap | Gap % |
|---:|---:|---|---:|---:|---:|---:|---:|
| 1,048,576 | 1 | cooperative refusal | 187,768,832 | 277,070,485 | 294,436,864 | 89,301,653 | 47.5594% |
| 1,048,576 | 2 | cooperative refusal | 187,768,832 | 277,070,485 | 293,597,184 | 89,301,653 | 47.5594% |
| 1,048,576 | 3 | cooperative refusal | 187,768,832 | 277,070,485 | 293,097,472 | 89,301,653 | 47.5594% |
| 65,536 | 1 | cooperative refusal | 230,236,160 | 269,820,627 | 283,975,680 | 69,993,171 | 35.0268% |
| 65,536 | 2 | cooperative refusal | 230,236,160 | 269,820,627 | 284,733,440 | 69,993,171 | 35.0268% |
| 65,536 | 3 | cooperative refusal | 230,236,160 | 269,820,627 | 285,757,440 | 69,993,171 | 35.0268% |
| 8,192 | 1 | cooperative refusal | 263,430,144 | 269,576,369 | 284,659,712 | 70,207,665 | 35.2150% |
| 8,192 | 2 | cooperative refusal | 263,462,912 | 269,576,369 | 283,877,376 | 70,207,665 | 35.2150% |
| 8,192 | 3 | cooperative refusal | 263,430,144 | 269,576,369 | 284,327,936 | 70,207,665 | 35.2150% |

**Outcome:** nine cooperative refusals, zero successes, zero OOM kills.
The ~70 MB plateau persists with independent buffers. Changing the visible
batch payload from 524,288 to 65,536 bytes does not make the gap proportionally
smaller. The roughly 214,000-byte difference between those arms is smaller
than the combined 262,144-byte counter bounds; it is not evidence of a
meaningful increase. Compared with the historical sliced-buffer experiment,
ownership changes did not remove the large gap. This is not a claim that
ownership has no effect for other workloads or allocation lifetimes.

## 3. Group-cardinality experiment

Input batches are fixed at 8,192 rows, each with its own buffer. Total rows,
schema, row width, query, execution setting, pool and cgroup settings are unchanged.
Only `key = row_index % groups` varies. Cardinality means number of distinct keys.
These group counts divide 16 million exactly, so successful output counts are
16,000, 160 and 16 per key for the first three arms.

Three new processes ran for each cardinality, including three fresh
16-million-group runs; the owned-batch arm is not reused as a replicate.

| Distinct input groups | Run | Outcome | Sampled peak pool | Sampled peak allocator | Sampled peak memory.current | Largest same-sample gap | Gap % |
|---:|---:|---|---:|---:|---:|---:|---:|
| 1,000 | 1 | success | 129,162,976 | 129,099,925 | 134,156,288 | -63,051 | -0.0488% |
| 1,000 | 2 | success | 129,162,976 | 129,099,925 | 134,172,672 | -63,051 | -0.0488% |
| 1,000 | 3 | success | 129,162,976 | 129,099,925 | 134,213,632 | -14,651 | -0.0114% |
| 100,000 | 1 | success | 133,446,272 | 133,458,227 | 138,903,552 | 2,148,659 | 1.6363% |
| 100,000 | 2 | success | 133,446,272 | 133,458,227 | 139,112,448 | 2,148,659 | 1.6363% |
| 100,000 | 3 | success | 133,446,272 | 133,458,227 | 138,883,072 | 2,148,659 | 1.6363% |
| 1,000,000 | 1 | success | 179,251,456 | 199,321,830 | 207,720,448 | 35,080,422 | 21.3591% |
| 1,000,000 | 2 | success | 179,251,456 | 199,321,830 | 208,703,488 | 35,080,422 | 21.3591% |
| 1,000,000 | 3 | success | 179,251,456 | 199,321,830 | 208,482,304 | 35,080,422 | 21.3591% |
| 16,000,000 | 1 | cooperative refusal | 263,364,608 | 269,576,454 | 285,327,360 | 70,207,750 | 35.2150% |
| 16,000,000 | 2 | cooperative refusal | 263,430,144 | 269,576,454 | 285,507,584 | 70,207,750 | 35.2150% |
| 16,000,000 | 3 | refusal in raw log; metrics blocked | unknown | unknown | unknown | unknown | unknown |

**Outcomes observed:** nine checked successes and three cooperative refusals,
zero reported OOM kills. Only **11 of 12** cardinality runs have valid summary
metrics. The last run's outcome comes directly from its intact
`query_result: physical_refusal` and exit status 2, not from a repaired summary.

At 1,000 groups, the observed maximum signed gap is close to zero and smaller
in magnitude than the counter uncertainty. The fixed input reservation also
includes 1 MiB of allowance for input metadata. Negative values do not prove
there were no off-pool allocations.

At 100,000 groups the gap is 2,148,659 bytes (1.6363%). At one million it is
35,080,422 bytes (21.3591%), in all three valid repetitions. The two valid
16-million-group traces reach 70,207,750 bytes (35.2150%) and refuse.

**Interpretation:** the valid runs support group cardinality as an important
driver at fixed batch size and fixed total rows. They do not establish linear
scaling or a universal function. The 16-million-group query was refused before
full completion; these are input cardinalities, not a measurement that all
16 million groups were resident at the gap maximum. Different output sizes
also follow from changing cardinality, so cardinality-dependent query-state
and result-memory contributions have not been separated.

### Fixed bytes versus fixed share

Neither is constant: the positive-gap configurations range from 2.15 to
70.21 million bytes and from 1.64% to 35.22%. To give “closer” a defined meaning,
a descriptive least-squares comparison uses the same **11 valid cardinality
runs**, equally weighted, with no replacement for the missing run:

- Constant-byte fit `gap = c`: `c = mean(gap)` = 22,905,635 bytes;
  root-mean-square error **26,616,251 bytes**.
- Constant-share fit `gap = k × paired_pool`:
  `k = sum(paired_pool × gap) / sum(paired_pool²)` = 17.5871%;
  root-mean-square error **22,269,072 bytes**.

The share fit is closer under this stated metric, but both have large residuals.
The 1,000-group near-zero estimates are included, not silently discarded.
The missing third high-cardinality summary leaves unequal repetition counts.
The denominator includes the fixed input reservation, not just aggregate state.
These fits describe this partial dataset; **neither is a bound, an admission
precondition or an enforcement-design selection**.

## 4. Capacity and resize correlation: not observable here

For `groups-1000000-1.log`, at **633,527 microseconds** after sampler start:
pool reserved was **164,241,408**, allocator bytes **199,321,830**,
and `memory.current` **175,779,840**. The paired gap was **35,080,422 bytes**.
The complete raw sample series is retained.

**Hash-table capacity and resize-event timestamps are unknown.** The existing
harness cannot place them next to these readings. Inspection of unmodified
DataFusion 55.2.0 shows:

- [aggregates/grouped_hash_stream.rs:274](https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/grouped_hash_stream.rs#L274):
  the execution stream is crate-private; its `group_values` field at line 330
  is private.
- [group_values/single_group_by/primitive.rs:112](https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/group_values/single_group_by/primitive.rs#L112):
  the `map` field is private. Its capacity contributes to internal `size()`
  at line 181, combined with value-vector memory.
- [group_values/metrics.rs:23](https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/group_values/metrics.rs#L23):
  the inspected group metrics are timing counters, not map capacity or resize
  events. The aggregate's public metrics snapshot does not expose that map.

A reservation jump is **not** a capacity measurement: it combines several
allocations. No capacity values were back-calculated from reservation bytes,
and no resize events were inferred from gap spikes.

The previously identified source order remains relevant: `group_aggregate_batch`
at grouped_hash_stream.rs:661 runs before reservation updating at line 710;
`intern` at line 881 reaches map entry/value growth at primitive.rs:156–175;
reservation resize happens at grouped_hash_stream.rs:1006. This is consistent
with the related [#13831](https://github.com/apache/datafusion/issues/13831)
mechanism, but does not establish temporal alignment in this trace.
No DataFusion patch, private-memory probe or substitute implementation was used.

## Reporting block and preserved evidence

In `groups-16000000-3.log`, the `batch_configuration` JSON record is interrupted
inside a field name by the baseline `memory_sample`; its suffix resumes on a
later line after another sample. The reporter rejects it with
`expected ':' at line 1 column 163`. Neither the raw log nor its fragments were
edited or spliced together. The summary retains the error and
`complete_observed_window=false`; metrics are unknown, not zero.
**Task 3's full per-run metric deliverable is blocked for this run.**

A simpler interleaved outcome in run 1 had already prompted a regression test
and report-only fix: records prefixed by diagnostic text are recognized.
That test failed before the fix and passed after it. The subsequent interrupted
record is not a mere prefix and remains rejected. Experiment work stopped at
that block, as requested. No replacement measurement was run.

Committed artifacts:

- [Owned-batch summaries](evidence/owned-batch-runs.jsonl): nine valid summaries.
- [Cardinality summaries](evidence/group-count-runs.jsonl): eleven valid
  summaries plus one explicit parse-error record. Combined reporter exit **4**;
  the owned-batch report exits **0**.
- [Raw evidence](evidence/group-state-raw.tar.gz): all 21 untouched logs,
  environment/binary/source hashes, native build and validation output,
  ownership fault control, outcome regression failure and source excerpts.

Reproduction uses the measured commit and the existing test binary:

```sh
CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 \
  cargo test --locked --test memory_gap --features linux -j 1 --no-run

systemd-run --user --unit="savu-owned-$(date +%s)" --wait --pipe \
  -p MemoryMax=512M -p MemorySwapMax=0 -p RuntimeMaxSec=120 \
  --setenv=SAVU_SAMPLE_MEMORY=1 --setenv=SAVU_PROBE_ROWS=16000000 \
  "$TEST_BINARY" owned "$BATCH_ROWS" "$GROUPS"
```

For task 2 use GROUPS=16000000 and the three batch sizes. For task 3 use
BATCH_ROWS=8192 and the four group counts. Raw log filenames distinguish the
two experiments. The protocol is documented for reproducibility, not an
instruction to replace the failed trace in this dataset.

## Validation

The owned-buffer test checks exact values and backing sizes. Negative tests
reject slices and duplicate buffer ranges. Deliberately bypassing validation
made the negative test fail; the validator was restored. Reporter tests check
paired percentage arithmetic, undefined zero-denominator percentages,
ownership-record preservation and interleaved outcomes.

Native Linux diagnostic tests passed before measurement. Ordinary gates do
not silently launch the destructive scenario; the existing named OOM acceptance
test remains explicitly ignored with its reason. Validation receipts and the
draft PR describe the final repository gate outcome. Passing software tests
does not make the interrupted measurement record complete.

## What is still unknown

- Validated summary metrics for the third 16-million-group cardinality run.
  The raw outcome is known; required peak/gap reporting remains blocked.
- Actual hash-table capacities and resize-event times in a running query.
  Whether the measured gap spikes align with resizes is unverified.
- The exact allocation-site breakdown, resident group count at each sample,
  and contribution of retained results versus transient execution state.
- Continuous peaks, sub-5-ms bursts and atomic cross-source differences.
  Counter uncertainty and sequential reads remain relevant.
- Effects of duplicate ordering beyond the chosen modulo pattern, other key
  widths, other queries, concurrency, cold data and release-build performance.
- A fixed byte bound, a fixed percentage bound, or a universal group-count law.
  No stronger OOM claim or enforcement design follows from these measurements.
