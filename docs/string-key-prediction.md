# Utf8 predictability table and predictions — frozen

Commit and push this file and [the derivation](string-key-derivation.md)
before any sampled string run. Preserve them unchanged afterwards. All numbers
below come from the pinned source arithmetic, not earlier memory observations.
The [arithmetic output](evidence/string-key/source-arithmetic.tsv) and
[growth intervals](evidence/string-key/source-event-ranges.tsv) are also frozen.

## Predictability, by case and size

**Exact** means a point prediction under the source/toolchain, successful-path
and observation assumptions explicitly listed in the derivation. It does not
mean source proves which event a 5 ms sampler will see. The chosen primary
event in **every row** is the last hash-table doubling, from b to 2b, at group
`7b/8+1`. Its buffer debt exceeds the upper bounds for vector growth and output.
This fixes an exact R for both cases, so neither triggers the stop-before-run
rule. If the sampler selects a different R, that refutes this prediction; do
not substitute another sample that happens to match.

| Case | Groups | b | Primary R: exact | Primary containers: exact | Largest query R: exact | Largest full-run pool: exact | Retained result buffers: exact | Logical result floor: exact |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| A | 1000000 | 1048576 | 58844320 | 133300240 | 88204448 | 642104972 | 29360128 | 28000004 |
| A | 2000000 | 2097152 | 117564576 | 266469392 | 176284832 | 642104972 | 58720256 | 56000004 |
| A | 8000000 | 8388608 | 469886112 | 1065484304 | 704767136 | 1025823528 | 234881024 | 224000004 |
| A | 16000000 | 16777216 | 939648160 | 2130837520 | 1409410208 | 1730466600 | 469762048 | 448000004 |
| B | 1000000 | 1048576 | 75621536 | 150077456 | 104981664 | 898103820 | 46137344 | 35999968 |
| B | 2000000 | 2097152 | 151119008 | 300023824 | 209839264 | 898104844 | 92274688 | 71999996 |
| B | 8000000 | 8388608 | 604103840 | 1199702032 | 838984864 | 1288041204 | 369098752 | 287999978 |
| B | 16000000 | 16777216 | 1208083616 | 2399272976 | 1677845664 | 2126902020 | 738197504 | 575999968 |

All memory columns are bytes. The exact retained-result column counts the
byte, offset and COUNT value-buffer capacities, not every object in the process.
The source predicts no null bitmap and no value copy at output.

| Quantity not captured by a point above | A, every size | B, every size | Reason |
|---|---|---|---|
| Whole-process H at the selected witness | Not predictable from source alone | Not predictable from source alone | X includes excluded aggregate metadata, argument temporaries and other process growth. We test it with an empirical tolerance, not a derived equality. |
| Whole-process H with result held | Not predictable from source alone | Not predictable from source alone | The retained buffers are exact under the stated path; unrelated allocations can grow or shrink relative to baseline. Secondary prediction: H at least the logical result floor above. |
| Physical transient storage during each Vec realloc | Range, endpoints in the event table | Range, endpoints in the event table | In-place versus moving realloc; source does not choose the allocator's physical behavior. All listed nonzero intervals exceed 2% of midpoint and are **weak**. |
| Cgroup memory.current at the witness | Not predictable from source | Not predictable from source | Page touching, allocator behavior and kernel charges are not determined by requested buffer layouts. Record raw allocator and cgroup values separately. |

There is no primary container range to narrow: explicit old/new hash-table
allocations give a point. The weak vector ranges are retained in ranking,
including their upper endpoints. No range was narrowed to fit a tolerance.

### Fixture baselines and pool windows

| Case | Groups | Baseline pool P0 | Predicted query-window raw pool peak |
|---|---:|---:|---:|
| A | 1000000 | 321056392 | 409260840 |
| A | 2000000 | 321056392 | 497341224 |
| A | 8000000 | 321056392 | 1025823528 |
| A | 16000000 | 321056392 | 1730466600 |
| B | 1000000 | 449055816 | 554037480 |
| B | 2000000 | 449056328 | 658895592 |
| B | 8000000 | 449056340 | 1288041204 |
| B | 16000000 | 449056356 | 2126902020 |

The full-run peak includes original input plus owned copies before the original
is dropped. The sampler starts afterwards. The full-run peak recorder already
exists; no sampler change is made. The copies have an extra terminal offset
per batch, so original and copied input reservations are not exactly equal.

## Capacity check and frozen schedule

The Linux capacity record in [environment-before.txt](evidence/string-key/environment-before.txt)
shows **5,582,732 KiB available, zero swap**, before the permitted tiny checks.
The largest source-derived container event is case B at 16M:
2,399,272,976 bytes. Adding its conservative fixture reservation gives
2,848,329,332 bytes. Adding the 64 MiB guard margin and the empirical 857,782-byte
residual tolerance gives 2,916,295,978 bytes, below the 4 GiB cgroup limit.
The predicted full pool peak, 2,126,902,020, is below the 3 GiB pool limit.
Original/copy setup and retained output have smaller named footprints.
**Include 16M in both cases. No size is dropped.** This is a capacity-planning
inference, not a source bound on all process/kernel memory. A kill is a result.

1. COUNT-only Int64 control, 1M groups: three attempts. Expected R is
   **31,522,816**, supplied by the task. Require correct completed output,
   complete evidence and exact R; stop the entire series on any failed or
   undecided control. No old ratio/container estimate is used in this control.
2. Case A: 1M, 2M, 8M, 16M groups, three attempts each in that order.
3. Case B: 1M, 2M, 8M, 16M groups, three attempts each in that order.

All 27 attempts are sequential. No retries, tuning, fallback or replacement.
Refusal, kill and timeout are results, not permission to rerun. A non-control
failure does not change the remaining frozen schedule.

Use the existing Linux `memory_gap` diagnostic with `owned-no-spill 8192 GROUPS`,
`SAVU_PROBE_ROWS=16000000`, `SAVU_PROBE_LIMITS=scale`, sampling enabled, and
`SAVU_PROBE_QUERY` unset. Controls also unset `SAVU_PROBE_KEY`; A uses
`SAVU_PROBE_KEY=string-fixed`, B uses `string-varying`. Plain Utf8, no nulls,
zero-based group numbers, filler ASCII `x`. Same 4 GiB cgroup, 3 GiB pool,
64 MiB guard, 250 ms observation age, zero swap and **300-second timeout**.
Input ownership and plan/type checks are required, not assumptions from the
Int64 experiment. Record native binary hash, actual settings and outcome.

Before this push, only two tiny unsampled SQL executions occurred: one per
case, 48 rows and 19 groups. They checked correctness and plan, not the memory
prediction. Layout/fixture unit tests and integer arithmetic execute no SQL.

## Selection and acceptance, unchanged in meaning

H = whole-process allocator minus baseline allocator. R = pool minus baseline
pool. Select the **first maximum H−R among ordinary samples before the first
recorded pool decrease**. Baseline and forced end are ineligible. The selector
must not inspect predicted R, predicted containers or an event label.

For predicted container interval [Clo, Chi] and recorded error sum
U = baseline allocator error bound + witness allocator error bound, use
`X interval = [H−U−Chi, H+U−Clo]`. Here Clo=Chi for all primary predictions.
The permitted `[0, 857782]` bytes are reused **only as a measured tolerance**.
No old residual point or ratio is predicted.

- **Supported:** exact R and the entire X interval lies inside the tolerance.
- **Contradicted:** R differs, or the X interval is wholly outside it.
- **Undecided:** intervals overlap an edge, or required evidence is unavailable.

Do not claim full-run support from a killed/refused/timeout prefix. Preserve
its raw trace and any qualified prefix arithmetic; full-run verdict remains
undecided without checked completion. A missing witness is unknown, not zero.
Strict reporter warnings and incomplete-evidence exit 4 remain visible.

Record raw allocator bytes, allocator error bound and cgroup memory.current
at the primary witness. Also record their difference; it has no acceptance
threshold and is not a simultaneous physical-memory measurement.

## Secondary predictions and hypothetical charge

Record, without folding into primary acceptance: exact reservation peaks,
end H against the logical output floor, end H against the stronger retained
capacity alternative, and any larger recorded H−R after the primary witness.
H always includes the whole process. No source equality for end H is asserted.

The new source-derived leading factors are **127/56 for A** and **143/72 for B**.
Use factor × maximum baseline-subtracted query reservation R, compared with
maximum sampled whole-process allocator growth H, as in the user-confirmed
earlier comparison. Exclude empirical tolerance and constant residuals from
the factor. Report exact fractional charge, excess bytes and percent per
attempt, not averages. Do not tune down the recorded excess.

For any contradiction, preserve this file and the derivation; write a separate
post-hoc report identifying the wrong term/judgment and checking its written
alternative. A mismatch need not identify one cause uniquely. Do not pretend
source inspection alone resolves ambiguous sample attribution.
