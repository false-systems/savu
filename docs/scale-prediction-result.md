# Scale prediction: prospective results

**All 12 scheduled attempts completed correctly and supported the frozen
primary prediction: three controls and three attempts at each larger size.**
All held-result minima were supported. No recorded sample after the primary
witness had a larger H−R. No attempt was refused, killed, timed out or replaced.

The prediction and the analysis rule were committed and pushed **before the
first attempt**. This report lists each attempt separately. H is allocator
growth for the **whole process**, not memory attributed to the aggregate alone.
All byte counts are decimal bytes, not MiB.

## Preregistration and execution

The immutable [prediction](scale-prediction.md) was committed as
`4d8d5ca638b0f27becd73234347b4e737c0164a9`. Its SHA-256 is
`498f19714920cdf48a77395513bf2066eccdbbe3b1c9f1564e944b5768e8044c`.
A gate-only follow-up, `9d67151762e21c50c84fb8d39f0035101c5e743d`, was also
pushed before execution. Neither changed the frozen prediction after its
commit. The final request to run at least three times was recorded in advance
as exactly three scheduled attempts at each size, not replacement attempts.

The first action checked Linux memory: **5,649,848 KiB available**, no swap,
and no finite ancestor cgroup cap. The 16-million-group size was retained;
the 4-million fallback was not selected. See the
[initial capacity record](evidence/scale/capacity-before.txt) and
[post-build environment record](evidence/scale/environment.txt).

Every attempt uses a 4,294,967,296-byte cgroup, 3,221,225,472-byte pool,
67,108,864-byte guard margin, 250 ms observation age, zero swap and 300-second
timeout. Each has 16,000,000 input rows, one partition, a non-null Int64 key
and COUNT, owned 8,192-row input batches, execution batch setting 16,000,000,
and temporary files disabled. The ownership checks and actual limits are in
each `stderr.log`. The original input buffer is dropped before the query.

The Linux binary was rebuilt from `4d8d5ca`, not copied from macOS. Its SHA-256
is `2db1497d960bbd2cc2d2768087c31c45301e3fe8f0d5e00caacebd5ec8c9e8e4`.
The VM is aarch64 Linux 6.8.0-149, four CPUs, Rust 1.97.1. All attempts use
this same binary, sequentially. The command for each predeclared GROUPS and
RUN is:

```sh
systemd-run --user --unit=savu-scale-4d8d5ca-gGROUPS-rRUN --wait --pipe \
  -p MemoryMax=4G -p MemorySwapMax=0 -p RuntimeMaxSec=300 \
  --setenv=SAVU_SAMPLE_MEMORY=1 --setenv=SAVU_PROBE_ROWS=16000000 \
  --setenv=SAVU_PROBE_LIMITS=scale \
  /tmp/savu-flight-1795094497/target/debug/deps/memory_gap-446d8a73f6efa1ce \
  owned-no-spill 8192 GROUPS
```

The wrapper records its exit code as `process_exit`; stdout and stderr are
retained separately. `report-input.log` is their exact concatenation, stderr
first, for the unchanged strict reporter. It is not a chronological merge.

## How the tables are read

H = allocator minus baseline allocator. R = pool minus baseline pool.
The primary witness is the **first maximum H−R among ordinary samples before
the first recorded pool decrease**. Predicted numbers do not select it.
Line numbers below refer to each run's raw `stdout.log`.

For each witness, X = H minus the predicted container size. Its interval uses
the sum of baseline and witness allocator error bounds. Acceptance requires
the exact predicted R and an X interval wholly inside **[0, 857,782]**.
Ratios are descriptive only. All end readings below still hold the collected
result. An end R of zero means the pool returned to its input baseline, not
that the raw pool count is zero.

The baseline pool was 129,048,576 bytes in every attempt. Baseline allocator
was 128,658,510 bytes at 1, 2 and 8 million groups, and 128,658,513 at 16 million.
Each baseline's recorded counter bound was 65,536 bytes. Primary and end
bounds were 131,072 bytes, giving **U = 196,608 bytes** for subtraction.

Peaks below are independent **sampled maxima**, not continuous peaks or a
simultaneous snapshot. H and X include other process growth. Neither is an
aggregate-only measurement. Counter intervals are uncertainty bounds, not
statistical confidence intervals.

## 1,000,000 groups — control 1

[Raw trace](evidence/scale/g1000000-r1/stdout.log) ·
[analysis](evidence/scale/g1000000-r1/analysis.json).

| Check | Observed result |
|---|---|
| Outcome and coverage | Correct output, exit 0; 2,290 samples |
| Primary witness | Line 96; 564,607 µs |
| R / predicted R | 31,522,816 / 31,522,816 |
| H / predicted containers | 70,520,198 / 70,320,144 |
| X and counter interval | 200,054; [3,446, 396,662] |
| H/R; primary verdict | 2.237116; **supported** |
| Held-result end | Line 2,290; 13,872,752 µs; R = 0 |
| End H and interval / minimum | 16,790,758; [16,594,150, 16,987,366] / 16,000,000; **supported** |
| Largest later H−R / primary H−R | 38,997,382 / 38,997,382; 0 larger samples |
| Sampled maxima: pool / allocator / cgroup | 175,251,456 / 199,178,708 / 207,781,888 |

## 1,000,000 groups — control 2

[Raw trace](evidence/scale/g1000000-r2/stdout.log) ·
[analysis](evidence/scale/g1000000-r2/analysis.json).

| Check | Observed result |
|---|---|
| Outcome and coverage | Correct output, exit 0; 2,305 samples |
| Primary witness | Line 97; 577,057 µs |
| R / predicted R | 31,522,816 / 31,522,816 |
| H / predicted containers | 70,520,198 / 70,320,144 |
| X and counter interval | 200,054; [3,446, 396,662] |
| H/R; primary verdict | 2.237116; **supported** |
| Held-result end | Line 2,305; 13,965,157 µs; R = 0 |
| End H and interval / minimum | 16,790,758; [16,594,150, 16,987,366] / 16,000,000; **supported** |
| Largest later H−R / primary H−R | 38,997,382 / 38,997,382; 0 larger samples |
| Sampled maxima: pool / allocator / cgroup | 175,251,456 / 199,178,708 / 207,945,728 |

## 1,000,000 groups — control 3

[Raw trace](evidence/scale/g1000000-r3/stdout.log) ·
[analysis](evidence/scale/g1000000-r3/analysis.json).

| Check | Observed result |
|---|---|
| Outcome and coverage | Correct output, exit 0; 2,657 samples |
| Primary witness | Line 98; 576,860 µs |
| R / predicted R | 31,522,816 / 31,522,816 |
| H / predicted containers | 70,520,198 / 70,320,144 |
| X and counter interval | 200,054; [3,446, 396,662] |
| H/R; primary verdict | 2.237116; **supported** |
| Held-result end | Line 2,657; 16,436,089 µs; R = 0 |
| End H and interval / minimum | 16,790,758; [16,594,150, 16,987,366] / 16,000,000; **supported** |
| Largest later H−R / primary H−R | 38,997,382 / 38,997,382; 0 larger samples |
| Sampled maxima: pool / allocator / cgroup | 175,251,456 / 199,178,708 / 208,859,136 |

All three controls completed and passed before the first larger attempt.

## 2,000,000 groups — attempt 1

[Raw trace](evidence/scale/g2000000-r1/stdout.log) ·
[analysis](evidence/scale/g2000000-r1/analysis.json).

| Check | Observed result |
|---|---|
| Outcome and coverage | Correct output, exit 0; 4,437 samples |
| Primary witness | Line 343; 2,068,692 µs |
| R / predicted R | 62,980,096 / 62,980,096 |
| H / predicted containers | 140,774,805 / 140,574,736 |
| X and counter interval | 200,069; [3,461, 396,677] |
| H/R; primary verdict | 2.235227; **supported** |
| Held-result end | Line 4,437; 26,720,423 µs; R = 0 |
| End H and interval / minimum | 33,567,974; [33,371,366, 33,764,582] / 32,000,000; **supported** |
| Largest later H−R / primary H−R | 77,794,709 / 77,794,709; 0 larger samples |
| Sampled maxima: pool / allocator / cgroup | 221,388,800 / 269,433,315 / 294,494,208 |

## 2,000,000 groups — attempt 2

[Raw trace](evidence/scale/g2000000-r2/stdout.log) ·
[analysis](evidence/scale/g2000000-r2/analysis.json).

| Check | Observed result |
|---|---|
| Outcome and coverage | Correct output, exit 0; 4,309 samples |
| Primary witness | Line 323; 1,903,285 µs |
| R / predicted R | 62,980,096 / 62,980,096 |
| H / predicted containers | 140,774,805 / 140,574,736 |
| X and counter interval | 200,069; [3,461, 396,677] |
| H/R; primary verdict | 2.235227; **supported** |
| Held-result end | Line 4,309; 25,808,965 µs; R = 0 |
| End H and interval / minimum | 33,567,974; [33,371,366, 33,764,582] / 32,000,000; **supported** |
| Largest later H−R / primary H−R | 77,794,709 / 77,794,709; 0 larger samples |
| Sampled maxima: pool / allocator / cgroup | 221,388,800 / 269,433,315 / 294,445,056 |

## 2,000,000 groups — attempt 3

[Raw trace](evidence/scale/g2000000-r3/stdout.log) ·
[analysis](evidence/scale/g2000000-r3/analysis.json).

| Check | Observed result |
|---|---|
| Outcome and coverage | Correct output, exit 0; 4,342 samples |
| Primary witness | Line 319; 1,883,699 µs |
| R / predicted R | 62,980,096 / 62,980,096 |
| H / predicted containers | 140,774,805 / 140,574,736 |
| X and counter interval | 200,069; [3,461, 396,677] |
| H/R; primary verdict | 2.235227; **supported** |
| Held-result end | Line 4,342; 26,060,088 µs; R = 0 |
| End H and interval / minimum | 33,567,974; [33,371,366, 33,764,582] / 32,000,000; **supported** |
| Largest later H−R / primary H−R | 77,794,709 / 77,794,709; 0 larger samples |
| Sampled maxima: pool / allocator / cgroup | 221,388,800 / 269,433,315 / 294,682,624 |

## 8,000,000 groups — attempt 1

[Raw trace](evidence/scale/g8000000-r1/stdout.log) ·
[analysis](evidence/scale/g8000000-r1/analysis.json).

| Check | Observed result |
|---|---|
| Outcome and coverage | Correct output, exit 0; 11,860 samples |
| Primary witness | Line 3,645; 22,478,257 µs |
| R / predicted R | 251,723,776 / 251,723,776 |
| H / predicted containers | 562,302,357 / 562,102,288 |
| X and counter interval | 200,069; [3,461, 396,677] |
| H/R; primary verdict | 2.233807; **supported** |
| Held-result end | Line 11,860; 71,821,491 µs; R = 0 |
| End H and interval / minimum | 134,231,270; [134,034,662, 134,427,878] / 128,000,000; **supported** |
| Largest later H−R / primary H−R | 310,578,581 / 310,578,581; 0 larger samples |
| Sampled maxima: pool / allocator / cgroup | 498,212,864 / 690,960,867 / 679,780,352 |

## 8,000,000 groups — attempt 2

[Raw trace](evidence/scale/g8000000-r2/stdout.log) ·
[analysis](evidence/scale/g8000000-r2/analysis.json).

| Check | Observed result |
|---|---|
| Outcome and coverage | Correct output, exit 0; 11,824 samples |
| Primary witness | Line 3,573; 21,349,109 µs |
| R / predicted R | 251,723,776 / 251,723,776 |
| H / predicted containers | 562,302,357 / 562,102,288 |
| X and counter interval | 200,069; [3,461, 396,677] |
| H/R; primary verdict | 2.233807; **supported** |
| Held-result end | Line 11,824; 70,587,069 µs; R = 0 |
| End H and interval / minimum | 134,231,270; [134,034,662, 134,427,878] / 128,000,000; **supported** |
| Largest later H−R / primary H−R | 310,578,581 / 310,578,581; 0 larger samples |
| Sampled maxima: pool / allocator / cgroup | 498,212,864 / 690,960,867 / 680,509,440 |

## 8,000,000 groups — attempt 3

[Raw trace](evidence/scale/g8000000-r3/stdout.log) ·
[analysis](evidence/scale/g8000000-r3/analysis.json).

| Check | Observed result |
|---|---|
| Outcome and coverage | Correct output, exit 0; 11,787 samples |
| Primary witness | Line 3,560; 21,165,237 µs |
| R / predicted R | 251,723,776 / 251,723,776 |
| H / predicted containers | 562,302,357 / 562,102,288 |
| X and counter interval | 200,069; [3,461, 396,677] |
| H/R; primary verdict | 2.233807; **supported** |
| Held-result end | Line 11,787; 70,112,051 µs; R = 0 |
| End H and interval / minimum | 134,231,270; [134,034,662, 134,427,878] / 128,000,000; **supported** |
| Largest later H−R / primary H−R | 310,578,581 / 310,578,581; 0 larger samples |
| Sampled maxima: pool / allocator / cgroup | 498,212,864 / 690,960,867 / 680,239,104 |

## 16,000,000 groups — attempt 1

[Raw trace](evidence/scale/g16000000-r1/stdout.log) ·
[analysis](evidence/scale/g16000000-r1/analysis.json).

| Check | Observed result |
|---|---|
| Outcome and coverage | Correct output, exit 0; 15,440 samples |
| Primary witness | Line 12,844; 76,898,089 µs |
| R / predicted R | 503,382,016 / 503,382,016 |
| H / predicted containers | 1,124,339,094 / 1,124,139,024 |
| X and counter interval | 200,070; [3,462, 396,678] |
| H/R; primary verdict | 2.233570; **supported** |
| Held-result end | Line 15,440; 92,291,876 µs; R = 0 |
| End H and interval / minimum | 268,448,999; [268,252,391, 268,645,607] / 256,000,000; **supported** |
| Largest later H−R / primary H−R | 620,957,078 / 620,957,078; 0 larger samples |
| Sampled maxima: pool / allocator / cgroup | 867,311,616 / 1,252,997,607 / 1,226,100,736 |

## 16,000,000 groups — attempt 2

[Raw trace](evidence/scale/g16000000-r2/stdout.log) ·
[analysis](evidence/scale/g16000000-r2/analysis.json).

| Check | Observed result |
|---|---|
| Outcome and coverage | Correct output, exit 0; 15,319 samples |
| Primary witness | Line 12,730; 75,637,805 µs |
| R / predicted R | 503,382,016 / 503,382,016 |
| H / predicted containers | 1,124,339,094 / 1,124,139,024 |
| X and counter interval | 200,070; [3,462, 396,678] |
| H/R; primary verdict | 2.233570; **supported** |
| Held-result end | Line 15,319; 91,064,133 µs; R = 0 |
| End H and interval / minimum | 268,448,999; [268,252,391, 268,645,607] / 256,000,000; **supported** |
| Largest later H−R / primary H−R | 620,957,078 / 620,957,078; 0 larger samples |
| Sampled maxima: pool / allocator / cgroup | 867,311,616 / 1,252,997,607 / 1,225,449,472 |

## 16,000,000 groups — attempt 3

[Raw trace](evidence/scale/g16000000-r3/stdout.log) ·
[analysis](evidence/scale/g16000000-r3/analysis.json).

| Check | Observed result |
|---|---|
| Outcome and coverage | Correct output, exit 0; 15,191 samples |
| Primary witness | Line 12,653; 75,604,813 µs |
| R / predicted R | 503,382,016 / 503,382,016 |
| H / predicted containers | 1,124,339,094 / 1,124,139,024 |
| X and counter interval | 200,070; [3,462, 396,678] |
| H/R; primary verdict | 2.233570; **supported** |
| Held-result end | Line 15,191; 90,869,847 µs; R = 0 |
| End H and interval / minimum | 268,448,999; [268,252,391, 268,645,607] / 256,000,000; **supported** |
| Largest later H−R / primary H−R | 620,957,078 / 620,957,078; 0 larger samples |
| Sampled maxima: pool / allocator / cgroup | 867,311,616 / 1,252,997,607 / 1,226,297,344 |

## Interpretation and secondary predictions

**Observed:** each of the twelve primary witnesses meets exact R and the
predeclared X interval criterion. Each end H interval lies wholly above its
16-bytes-per-group minimum. In particular, the **256,000,000-byte handoff
minimum at 16 million groups is observed in all three attempts**, with H of
268,448,999 bytes and R of zero. This is whole-process net growth with a
validated result still held, not a result-only allocator measurement.

**Read from the harness:** `admission_boundary.rs` collects the whole result
at line 355, finishes sampling at line 358, and only then validates and drops
the returned batches. The sampler requests a forced `end` and waits for its
worker to emit it (`support/gap.rs`, `Sampler::join`, line 109). Thus these end samples
cover handoff, not teardown after the result is freed.

**Observed secondary:** no later recorded sample has greater H−R in any
attempt. The largest later value ties the primary value in every case. The
first such tie is the immediately following sample; its line and time are in
each `analysis.json`. The counter bound on each pairwise difference is
262,144 bytes: the common baseline cancels, but the two current-counter
bounds do not. This supports the prediction about reported samples, not
strict physical non-increase within counter uncertainty or between samples.

**Inferred:** the observations are consistent with the proposed container
arithmetic at larger sizes. The ratios approach 67/30 as the terms proportional
to bucket count dominate the fixed terms. Neither that inference nor the
successful X test proves a bound over all inputs or all execution instants.
No figure above averages the repeats.

## Evidence and validation

Each attempt directory contains `preflight.txt`, untouched `stdout.log` and
`stderr.log`, their `report-input.log` concatenation, the strict reporter's
`summary.jsonl`, and the scale checker's `analysis.json`. The latter includes
the baseline, full primary sample, first pool decrease, full-window maximum,
held-result sample, largest later gap and coverage flags. The report does not
substitute the systemd footer's memory-peak number for sampled cgroup readings.
Those footer values are retained verbatim but disagree with this sampler.

All twelve completed logs passed the unchanged strict reporter with exit 0,
retaining its warning: **sampled, sequential readings; transient peaks may be
missed**. Recomputing all twelve analyses from their closed raw logs reproduced
each `analysis.json` byte for byte. Every concatenation was checked against
its two original streams. [SHA256SUMS](evidence/scale/SHA256SUMS) covers the
raw evidence and analysis inputs; all checks passed. The prediction's hash
is unchanged, and the binary hash recorded after the series matches its
pre-series hash.

The unchanged selector is the Rust source embedded in
[the original prediction result](no-spill-result.md). Its SHA-256 remains
`53c41d619b12a685d83bbba144a3f18790b40ee11def0ebf401ab4d8b14210fa`.
The [scale checker](evidence/scale/analyze.rs) remains
`ec250626c56b163e0a69daab0f91224bba48c4ea4b17997c1b9126f7cb4a85e3`.
It checks the selector's sample against the raw log and applies the frozen X
criterion. The old selector's ratio-band verdict is not used.

The checker has edge tests for supported, overlapping and disjoint intervals,
and exact-R mismatch. Before measurement, an old 1-million trace was accepted
as a control and contradicted when deliberately labelled 2 million. Empty
input was rejected with exit 4. Removing the diagnostic profile's zero-swap
check in an isolated negative control made the profile test fail; restoring
the real code made it pass. Compressed positive and negative logs are retained.
One premature read of the still-growing 2-million attempt-1 log was rejected
with `selector coverage mismatch` and exit 4. Only its completed log was then
analysed; the measurement was not rerun or replaced.

The native Linux rebuild, strict reporter build and limit-profile test passed;
see [native build output](evidence/scale/native-build.log.gz). The seven-task
repository gate passed at preregistration head `9d67151`, including the new
standalone analysis package, with exact-commit verification of 165 declared
inputs. This software validation is distinct from the experimental verdicts.

Only diagnostic limit-profile plumbing and read-only analysis were added for
this experiment. Admission logic, the adapter, sampler and Lean files were
not changed. DataFusion 55.2.0 was not patched. No admission design is selected.

## What is still unknown

- Private hash-table capacities and allocation sites are not instrumented.
  Agreement with the source arithmetic supports the stated prediction; it
  does not directly observe a resize or prove the attribution of every byte.
- H is whole-process net growth. X is its residual after subtracting the
  hypothesized containers, not an independently isolated measurement of
  other allocations. Small differences in X between sizes remain inside the
  allocator's recorded uncertainty and must not be assigned a cause here.
- Sampling targets 5 ms and reads counters sequentially. Short transients
  between samples and exact continuous peaks remain unknown. A complete
  sampled window does not mean continuous observation.
- The end sample is taken while the collected result remains alive, before
  output validation and destruction. It does not measure teardown after the
  result is dropped. Result attribution comes from the harness's ownership
  and validation, not from a per-result allocator counter.
- These attempts do not establish the same formula for other key widths,
  nullable keys, accumulators, spill paths, batch settings, concurrent queries
  or different implementations. The fitted upper envelope for X is not a
  contractual limit. A successful series is not an OOM-protection proof.
