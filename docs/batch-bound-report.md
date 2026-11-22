# Batch-size hypothesis — 2026-11-20

**Experimental cooperative admission, not an OOM shield.** This session tests
whether input batching explains the unreserved gap. It does not select or
implement an admission design.

## 1. Existing evidence, analyzed before new runs

Source: committed [78 per-run summaries](evidence/gap-runs.jsonl) at
`e1f90883efc3202b85eb673b026070a5b7292131`. These are historical measurements,
re-analyzed in this session, not new executions. Exactly 69 have outcome
`correct`, in 23 configurations. Each configuration has three runs.
The other three configurations have no successes; their statistics are
undefined, not zero.

For each successful run, take its largest observed same-sample
`allocator - pool` gap. The table summarizes those **per-run maxima**, not all
samples pooled together. Percent is that gap divided by the reservation in
the same sample, multiplied by 100. Byte and percentage statistics are sorted
independently. A zero reservation makes a percentage undefined. Where fewer
than three percentages are defined, the percentage statistics describe only
that subset; they are not complete configuration statistics. For two defined
values, median is their arithmetic mean. No undefined value is imputed.

Across all 69 successes, the minimum / median / maximum per-run gap is
**7,973,436 / 53,287,845 / 414,836,752 bytes**. Only 61 percentages are defined:
their minimum / median / maximum is **67.0% / 687.7% / 528,629,115.4%**.
The other eight are undefined, not omitted from the run count. Pooling different
queries and baselines is descriptive only, not a common bound.

| Configuration | Input batch rows / execution setting | Successful runs | Gap bytes: min / median / max | Gap %: min / median / max (defined runs) |
|---|---|---:|---:|---:|
| host-10000-32-count | not measured / 8,192 | 3/3 | 12,068,140 / 12,153,428 / 12,186,592 | 23,207,961.5 / 23,289,969.2 / 23,371,976.9 (2/3) |
| host-10000-32-distinct_payload | not measured / 8,192 | 3/3 | 18,575,460 / 18,607,188 / 18,707,132 | 35,722,038.5 / 35,783,053.8 / 35,975,253.8 (3/3) |
| host-10000-32-ordered_projection | not measured / 8,192 | 3/3 | 14,371,850 / 14,435,546 / 14,466,106 | 687.7 / 911.1 / 1,099 (3/3) |
| host-10000-512-count | not measured / 8,192 | 3/3 | 17,359,120 / 17,543,284 / 17,904,356 | 33,737,084.6 / 34,084,269.2 / 34,431,453.8 (2/3) |
| host-10000-512-distinct_payload | not measured / 8,192 | 3/3 | 30,279,704 / 31,764,928 / 33,490,232 | — (0/3) |
| host-10000-512-ordered_projection | not measured / 8,192 | 3/3 | 27,662,762 / 29,474,874 / 29,793,418 | 204.2 / 270.9 / 301.5 (3/3) |
| host-50000-32-count | not measured / 8,192 | 3/3 | 42,888,436 / 43,275,220 / 43,356,148 | 82,477,761.5 / 83,221,576.9 / 83,377,207.7 (3/3) |
| host-50000-32-distinct_payload | not measured / 8,192 | 3/3 | 51,473,708 / 53,287,845 / 53,857,241 | 1,801.1 / 3,280.2 / 6,577.1 (3/3) |
| host-50000-32-ordered_projection | not measured / 8,192 | 3/3 | 47,605,100 / 47,665,365 / 47,721,164 | 443.5 / 534.5 / 906.8 (3/3) |
| host-50000-512-count | not measured / 8,192 | 3/3 | 71,290,432 / 71,298,120 / 71,306,884 | 137,128,623.1 / 137,128,623.1 / 137,128,623.1 (1/3) |
| host-50000-512-distinct_payload | not measured / 8,192 | 3/3 | 107,333,496 / 110,535,049 / 114,368,547 | 634.8 / 885.9 / 962.4 (3/3) |
| host-50000-512-ordered_projection | not measured / 8,192 | 3/3 | 87,009,426 / 94,126,764 / 94,328,796 | 189.2 / 189.4 / 258.5 (3/3) |
| host-200000-32-count | not measured / 8,192 | 3/3 | 162,694,892 / 162,883,276 / 162,920,684 | 312,874,792.3 / 313,237,069.2 / 313,309,007.7 (3/3) |
| host-200000-32-distinct_payload | not measured / 8,192 | 3/3 | 173,954,214 / 177,001,723 / 179,181,024 | 547.1 / 585.9 / 1,036.2 (3/3) |
| host-200000-32-ordered_projection | not measured / 8,192 | 3/3 | 199,187,262 / 200,757,022 / 200,884,046 | 285.9 / 289.1 / 289.4 (3/3) |
| host-200000-512-count | not measured / 8,192 | 3/3 | 274,768,272 / 274,850,820 / 274,887,140 | 528,559,269.2 / 528,594,192.3 / 528,629,115.4 (2/3) |
| host-200000-512-distinct_payload | not measured / 8,192 | 3/3 | 347,562,443 / 347,622,475 / 414,836,752 | 145.6 / 162.5 / 553 (3/3) |
| host-200000-512-ordered_projection | not measured / 8,192 | 3/3 | 347,957,703 / 366,406,126 / 381,623,585 | 174.3 / 1,428.1 / 2,327.6 (3/3) |
| probe-250000-large | 250,000 / same | 3/3 | 18,662,315 / 18,662,315 / 18,662,315 | 612.2 / 612.2 / 612.2 (3/3) |
| probe-250000-bounded | 8,192 / 8,192 | 3/3 | 7,973,436 / 7,973,436 / 7,973,436 | 67 / 67 / 67 (3/3) |
| probe-1000000-large | 1,000,000 / same | 3/3 | 77,353,263 / 77,353,263 / 77,353,263 | 854.9 / 854.9 / 854.9 (3/3) |
| probe-1000000-bounded | 8,192 / 8,192 | 3/3 | 34,344,670 / 34,344,670 / 34,344,670 | 77.6 / 77.6 / 77.6 (3/3) |
| probe-4000000-large | 4,000,000 / same | 0/3 | — | — (0/0) |
| probe-4000000-bounded | 8,192 / 8,192 | 3/3 | 139,828,977 / 139,828,977 / 139,828,977 | 80.5 / 80.5 / 80.5 (3/3) |
| probe-16000000-large | 16,000,000 / same | 0/3 | — | — (0/0) |
| probe-16000000-bounded | 8,192 / 8,192 | 0/3 | — | — (0/0) |

Host batch rows were a configured execution target, not a measured maximum
input or output batch size. Largest batch bytes were not recorded in the old
matrix. Host raw gaps include the hot store and runtime baseline. Tiny pool
reservations (often 52 bytes) explain the huge percentages; they do not measure
a percentage of the memory limit or exclusively query-owned memory.

**The old matrix cannot isolate batch size across all 26 configurations.**
The 18 host configurations hold the execution setting at 8,192 but vary query
shape, input size and width. The eight probe configurations vary input size
and both input batching and execution batch setting together.

For the same probe query at 250,000 rows, changing both batch settings reduced
the observed gap from 18,662,315 to 7,973,436 bytes. At one million rows it
reduced the gap from 77,353,263 to 34,344,670 bytes. But with the same 8,192-row
batches, gaps increased from 7,973,436 to 34,344,670 to 139,828,977 bytes as total
rows increased from 250,000 to one million to four million. All those runs
succeeded. This contradicts treating input batch rows alone as a constant
gap bound, but does not isolate a cause or establish a byte-based bound.

The four-million-row large case refused in all three runs. At 16 million,
large OOM-killed and bounded refused, three times each. Those outcomes must
not disappear behind the successful-run filter.

## 2. Why upstream changed course

Read directly from GitHub in this session. Revert
[#22860](https://github.com/apache/datafusion/pull/22860) is merged;
[#22834](https://github.com/apache/datafusion/pull/22834) is closed, unmerged.

### Stated reasons

- The revert author called the approach “overly strict” and said contributors
  should not face higher standards in SQL logic tests than in the contributor
  guide. Andrew Lamb
  [confirmed](https://github.com/apache/datafusion/pull/22860#issuecomment-4664785935)
  that the revert covers #22626 and #22742.
- In the explicitly cited discussion, 2010YOUY01
  [explained](https://github.com/apache/datafusion/issues/22723#issuecomment-4632466216)
  that the pool intentionally tracks selected operator-managed memory,
  not every allocation. Requiring near agreement enforces an invariant that
  does not exist in the documented model. In-flight batches, operator depth
  and partition count complicate the comparison.
- The author
  [agreed](https://github.com/apache/datafusion/issues/22723#issuecomment-4633633828)
  that stricter test invariants than the documented contract were a bad idea.
  Andrew Lamb
  [requested the revert](https://github.com/apache/datafusion/issues/22723#issuecomment-4651736346):
  enforcing desired invariants through the test suite would leave the project
  chasing discrepancies instead of reaching a coherent accounting design.
- An earlier concern about allocator RSS noise was
  [corrected by the author](https://github.com/apache/datafusion/issues/22723#issuecomment-4614531809):
  the tracker counted allocations and frees, not RSS. Do not report RSS noise
  as an established fault in that implementation.
- On #22834, Andrew Lamb
  [asked](https://github.com/apache/datafusion/pull/22834#pullrequestreview-4460752118)
  whether an allocator wrapper that does not use the memory pool is
  DataFusion-specific, suggesting a standalone crate. The author
  [acknowledged](https://github.com/apache/datafusion/pull/22834#issuecomment-4663443727)
  that suggestion. A separate inline comment requested keeping the basic
  Flight example simple.

### Interpretation, not a maintainer claim

The revert rejected enforcing a stronger accounting contract through existing
tests before agreeing that contract. It did not establish that memory gaps
are harmless or bounded by one batch. The visible #22834 closing discussion
supports a placement/scope concern; it does not prove technical soundness,
a performance rejection, or a prohibition on allocator accounting. Its
unstable allocation-error hook and manual-only validation are caveats stated
in the PR body, not an evidenced maintainer reason for closing it.

## 3. Controlled experiment

Measured source: `ca27aadf8136726ef3f3a1e550fb445aa5e0c11e`.
Twelve new native Linux executions, in the requested order, three fresh
processes per arm. This is the existing `memory_gap` test harness, with a
diagnostic-only `batch ROWS` argument. No library, adapter or Lean changes.

Unchanged across all twelve runs:

- DataFusion 55.2.0, Arrow 59.3.2; 16,000,000 unique non-null Int64 keys,
  values 0 through 15,999,999; one column named `key`.
- SQL: `SELECT key, COUNT(*) AS n FROM input GROUP BY key`.
- One partition. The recorded plan in every arm is projection → single
  aggregate → in-memory data source; only the source batch count changes.
- Dedicated single-process cgroup, `memory.max=536870912`,
  `memory.swap.max=0`; 448 MiB Greedy pool wrapped by the same PressurePool;
  32 MiB allowance and 250 ms observation age. Input reservation 129,048,576
  bytes remains alive. Fixture construction, query collection and allocator
  instrumentation are unchanged.
- **Execution batch setting stays 16,000,000**, matching the original
  single-batch baseline. Only input slicing varies. This avoids the old
  experiment's coupled input/output-setting change. Slice count and metadata
  overhead necessarily change with input slicing; they are not independently
  tuned. The original `large` and `bounded` modes retain their behavior.
- Linux 6.8.0-149-generic aarch64, Lima `linux-dev`, four vCPUs,
  Rust 1.97.1; debug/test without debug info. Native rebuild before execution.
  Runs were sequential, with no concurrent Savu build during measurement.
  Host/VM scheduling was not controlled as a performance experiment.

### Per-run results: bytes

Each peak is the maximum sampled value of that metric, not necessarily
simultaneous with the other peaks. Gap is computed within each sequential
sample. **Every value in an OOM row is from a partial trace**; it is not a full
peak. The nine refusal traces have start/end samples and typed pressure
errors, but are still sampled, not continuous peak measurements.

“Value bytes” is the visible input payload: rows × 8 for this one non-null
Int64 column. “Backing-buffer bytes” uses Arrow's `get_buffer_memory_size`.
Every input slice retains the same 128,000,000-byte buffer. These are distinct
definitions of batch bytes. Do not multiply retained bytes by the number of
slices: they share that allocation. Schema and wrapper overhead are excluded
from both batch-byte columns but included in the process allocator readings.
The reported maximum is for the supplied **input** batches, not every internal
or output batch.

| Input rows/batch | Run | Outcome | Sampled peak pool | Sampled peak allocator | Sampled peak memory.current | Largest same-sample gap | Largest input value bytes | Largest input backing-buffer bytes |
|---:|---:|---|---:|---:|---:|---:|---:|---:|
| 16,000,000 | 1 | OOM kill; partial | 129,048,576 | 818,183,824 | 536,854,528 | 689,135,248 | 128,000,000 | 128,000,000 |
| 16,000,000 | 2 | OOM kill; partial | 129,048,576 | 537,165,456 | 533,889,024 | 408,116,880 | 128,000,000 | 128,000,000 |
| 16,000,000 | 3 | OOM kill; partial | 129,048,576 | 537,165,456 | 533,360,640 | 408,116,880 | 128,000,000 | 128,000,000 |
| 1,048,576 | 1 | cooperative refusal | 187,768,832 | 277,068,002 | 294,535,168 | 89,299,170 | 8,388,608 | 128,000,000 |
| 1,048,576 | 2 | cooperative refusal | 187,768,832 | 277,068,002 | 294,236,160 | 89,299,170 | 8,388,608 | 128,000,000 |
| 1,048,576 | 3 | cooperative refusal | 187,768,832 | 277,068,051 | 294,084,608 | 89,299,219 | 8,388,608 | 128,000,000 |
| 65,536 | 1 | cooperative refusal | 230,236,160 | 269,792,056 | 284,528,640 | 69,964,600 | 524,288 | 128,000,000 |
| 65,536 | 2 | cooperative refusal | 230,236,160 | 269,792,105 | 287,092,736 | 69,964,649 | 524,288 | 128,000,000 |
| 65,536 | 3 | cooperative refusal | 230,236,160 | 269,792,105 | 283,529,216 | 69,964,649 | 524,288 | 128,000,000 |
| 8,192 | 1 | cooperative refusal | 263,528,448 | 269,353,119 | 285,351,936 | 69,984,415 | 65,536 | 128,000,000 |
| 8,192 | 2 | cooperative refusal | 263,495,680 | 269,353,119 | 284,463,104 | 69,984,415 | 65,536 | 128,000,000 |
| 8,192 | 3 | cooperative refusal | 263,528,448 | 269,353,119 | 286,773,248 | 69,984,415 | 65,536 | 128,000,000 |

Totals: **0 successes, 9 cooperative refusals, 3 OOM kills**.
The single-batch runs emitted no query growth request before death: only
`try-grow call=0 consumer=audit-input`. Smaller batches emitted query growth
requests and ended with `PressureError::InsufficientHeadroom`, not arbitrary
query errors. The logs retain the systemd OOM result and kill signal; their
`process_exit` field is the enclosing `systemd-run`/Lima command status
(1 for these kills, 2 for refusals), not a fabricated child exit code.

The baseline's observed gap varied from 408,116,880 to 689,135,248 bytes.
Its largest sampled allocator reading, 818,183,824 bytes, can exceed the
512 MiB cgroup limit: allocation-request bytes are not all physically charged
pages. These traces do not identify exactly which pages or allocation caused
each kill. The variation is itself evidence against treating one killed
trace's sampled maximum as a reproducible full peak.

At 1,048,576 rows/batch, gaps were 89,299,170–89,299,219 bytes. At 65,536 they
were 69,964,600–69,964,649. At 8,192 they were 69,984,415 in all three runs.
An eightfold decrease in visible input bytes from the latter two arms did
**not** give a corresponding decrease in observed gap. Their roughly 20,000-byte
difference is smaller than the 131,072-byte recorded unsettled-counter bound
at each maximum; do not infer a meaningful increase. Their gaps are about
133× and 1,068× the respective visible input payloads, not one extra batch.

The smaller arms refused at different stages. Their peaks are therefore
not measurements of the same amount of completed work. No execution here
demonstrates successful processing of all 16 million groups with a bounded gap.

**Interpretation:** batching affects this query's outcome and the interval
between reservation checks. The results contradict a batch-size-only
explanation of the gap, and do not establish a maximum-batch-bytes
precondition. No enforcement design is proposed.

### Reproduction and evidence

Build from the measured source on Linux:

```sh
CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 \
  cargo test --locked --test memory_gap --features linux -j 1 --no-run
```

Set `TEST_BINARY` to Cargo's emitted absolute executable path. For each
`BATCH_ROWS` in 16000000, 1048576, 65536, 8192, execute three times using
a unique unit name:

```sh
systemd-run --user --unit="savu-batch-$(date +%s)" --wait --pipe \
  -p MemoryMax=512M -p MemorySwapMax=0 -p RuntimeMaxSec=120 \
  --setenv=SAVU_SAMPLE_MEMORY=1 --setenv=SAVU_PROBE_ROWS=16000000 \
  "$TEST_BINARY" batch "$BATCH_ROWS"
```

[All twelve summaries](evidence/batch-runs.jsonl) and
[raw logs, upstream responses, source excerpts and environment](evidence/batch-raw.tar.gz)
are committed. The archive also retains the measured source/binary hashes,
native build/test output and deliberate failure controls.

Regenerate with `cargo run --locked --example memory_gap_report -- LOG...`,
passing exactly the twelve `run-ROWS-REPETITION.log` files. The combined report
returns **exit 4**, because three traces end at OOM. Missing query outcomes
remain null; the OOM result is reported separately. No trace is excluded.

The report parser at `5a5059b` also retains JSON samples prefixed by interleaved
plan text. One such sample occurs in the 65,536-row arm's third run. A failing
regression test exposed its omission by the previous parser. Regeneration
restored that sample (231 instead of 230) without changing any table peak or
gap. The raw trace and measured harness were not edited or rerun.

## 4. Allocation site and what its size follows

Re-inspected the locked dependency source in this session.
The recorded operator is `AggregateExec` in Single mode, implemented by
`GroupedHashAggregateStream`, using primitive Int64 grouping.

In DataFusion 55.2.0, paths below are relative to `datafusion/`:

1. [physical-plan/src/aggregates/grouped_hash_stream.rs:661](https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/grouped_hash_stream.rs#L661)
   processes a batch before the reservation update at line 710. The source
   comment explicitly says the batch has not updated its reservation.
2. [grouped_hash_stream.rs:881](https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/grouped_hash_stream.rs#L881)
   calls `group_values.intern`. In
   [group_values/single_group_by/primitive.rs:156](https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/group_values/single_group_by/primitive.rs#L156),
   `self.map.entry` may grow the hash table. Line 168 inserts a new group;
   line 169 pushes its key to a growable value vector. Line 175 pushes one
   group index per input row.
3. This uses locked hashbrown **0.17.1**. Its `table.rs:418` calls
   `find_or_find_insert_index`; `raw.rs:1126` reserves space for an entry.
   A resize at `raw.rs:2898` prepares a new table before copying existing
   entries and replacing the old table. See the
   [dependency source](https://docs.rs/hashbrown/0.17.1/src/hashbrown/raw.rs.html#2898).
   This `reserve` is a container allocation, **not** a DataFusion pool
   reservation.
4. [grouped_hash_stream.rs:915](https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/grouped_hash_stream.rs#L915)
   updates accumulators before reserving. For COUNT,
   [functions-aggregate/src/count.rs:660](https://github.com/apache/datafusion/blob/55.2.0/datafusion/functions-aggregate/src/count.rs#L660)
   resizes the count vector to `total_num_groups`.
5. Only
   [grouped_hash_stream.rs:1006](https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/grouped_hash_stream.rs#L1006)
   calls `self.reservation.try_resize(new_size)`.

There is **more than one scaling variable**, established by this source:

- **Input batch rows:** `groups.clear()` at primitive.rs:140 followed by one
  `groups.push` per row makes the current group-index vector input-batch-sized
  (its capacity may retain a previous high-water mark).
  Aggregate argument evaluation at grouped_hash_stream.rs:863 also precedes
  reservation. It uses `evaluate_many` and
  [physical-expr-common/src/utils.rs:423](https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-expr-common/src/utils.rs#L423),
  which expands scalar expressions to the input row count. The recorded
  COUNT expression is `count(Int64(1))). This is an input-sized temporary
  path, not an output-batch allocation.
- **Accumulated distinct groups:** the map and key values persist across
  calls to `intern`; only the per-batch group-index vector is cleared.
  New distinct keys grow that persistent state. COUNT's vector uses the
  accumulated group count too. Table replacement can transiently hold the
  old and new table, whose size follows existing state/capacity, not just
  the next input batch. All keys in this fixture are unique, so accumulated
  groups grow with processed rows.
- **Output batch size:** no output decoding allocation has been identified
  as the cause of these pre-reservation failures. Output paths exist but
  are not evidence for the fatal allocation here. The execution setting
  was held constant and these traces produced no successful query result.

This identifies concrete allocation-capable sites and their dependencies,
**not a captured allocation stack at the kill**. Which individual allocation
triggered each OOM, and which site contributed how many measured gap bytes,
remain unverified. Source order plus the absence of query reservation calls
support the same mechanism as
[#13831](https://github.com/apache/datafusion/issues/13831), not a new upstream
issue or a proven exact-instruction match.

## Validation

The slice measurement test checks the original values survive slicing,
visible bytes shrink and the backing buffer remains retained. Deliberately
replacing retained-byte measurement with visible-byte measurement made it fail
(32 versus 128). Deliberately dropping batch metadata from an OOM summary
also made its test fail. Both changes were restored. Native Linux diagnostic
tests passed before measurement; the known destructive acceptance test is
still explicitly ignored by the ordinary gate, not counted as a safety pass.
The three new single-batch runs explicitly exercise its known failure scenario.

Final repository gate status is recorded with the PR receipt.
The full native Linux regression suite and strict all-target/all-feature
Clippy also passed on measured source `ca27aad`; the report-only parser fix
was tested separately and is included in the final repository gate.

## What is still unknown

- True continuous peaks, missed short bursts and exact atomic differences.
  Sampling targets 5 ms; readings are sequential. Counter uncertainty means
  sampled allocator estimates are not formal lower/upper peak bounds.
- The exact allocating stack at each kill and per-site/per-query ownership
  of the measured gap. No heap allocation profile was captured.
- Whether the ~70 MB plateau is entirely table resizing; source shows that
  mechanism is possible, but samples do not attribute every byte.
- Output-batch byte maxima and all intermediate batch sizes. Input payload
  and retained-buffer maxima are measured; they must not be conflated.
- A safe universal byte bound, other key widths, duplicate distributions,
  query operators, concurrency, cold data, other execution settings and
  release-build performance. No alternate schema/query was run here.
- What successful full completion of this 16-million-row query would require.
  All smaller arms refused; they did not prove bounded completion.
- Any admission precondition or enforcement mechanism. None was selected,
  implemented, merged, published or deployed.

