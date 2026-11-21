# No-spill prediction: two additional attempts

**All three attempts support the unchanged prediction at the sampled growth
point.** The two newly authorized repeats completed, with every output key and
count checked. Each selected witness has R=**31,522,816 bytes**, H/R=
**2.237115840**, and counter interval **[2.230878834, 2.243352846]**, wholly
inside the predeclared **[2.23, 2.25]** band.

This is observed repeatability across three executions of this workload on
the same setup. It is not a universal ratio, a contractual step or a guarantee
for future runs.

## Frozen rule and additional authorization

The [prediction](no-spill-prediction.md) was committed and pushed as `0f14108`
before [run 1](no-spill-result.md). It remains byte-identical. Its original
one-attempt limit was followed for that session. The user subsequently
authorized exactly **two more attempts**. This report records those as runs
2 and 3, not replacements or retries until success. No fourth attempt ran.

No workload, implementation, threshold or analysis rule changed. The same
read-only Rust helper embedded in [the first result](no-spill-result.md) was
used without edits. Its source SHA-256 is
`53c41d619b12a685d83bbba144a3f18790b40ee11def0ebf401ab4d8b14210fa`.
The frozen prediction SHA-256 remains
`0e71bcee903cf2c7d6153f3b5086cf482fa077f9544efca14c2c140afbc740c4`.

For each run, independently select the **first largest H−R among ordinary
samples before the first recorded pool decrease**. Do not select on predicted
R or ratio. H is allocator minus its own baseline: **whole-process growth,
not aggregate-only memory**. R is total pool minus its own baseline. The
prediction requires exact R=31,522,816 and the entire ratio counter interval
inside [2.23,2.25]. An interval crossing an edge would be undecided; an exact-R
miss or a disjoint interval would contradict the sampled-witness prediction.

## Every attempt, separately

All quantities below use each run's own baseline. Each baseline happened to
be allocator=128,657,072 and pool=129,048,576 bytes. Each witness has raw
allocator=199,177,263 and pool=160,571,392 bytes. Baseline and witness counter
error bounds are 65,536 and 131,072, so U=196,608 in each run. Repetition does
not reduce that uncertainty. No averaging or independence is assumed.

| Run | Outcome | Samples | Primary stdout line @ elapsed µs | R bytes | H whole-process bytes | H/R | Counter interval | Frozen-rule verdict |
|---|---|---:|---|---:|---:|---:|---|---|
| 1, original | correct, exit 0 | 2,359 | [102](evidence/no-spill/stdout.log#L102) @ 587,891 | 31,522,816 | 70,520,191 | 2.237115840 | [2.230878834, 2.243352846] | Supported |
| 2, new | correct, exit 0 | 2,475 | [110](evidence/no-spill-repeats/run-2/stdout.log#L110) @ 653,275 | 31,522,816 | 70,520,191 | 2.237115840 | [2.230878834, 2.243352846] | Supported |
| 3, new | correct, exit 0 | 2,417 | [100](evidence/no-spill-repeats/run-3/stdout.log#L100) @ 595,393 | 31,522,816 | 70,520,191 | 2.237115840 | [2.230878834, 2.243352846] | Supported |

The selected H−R is 38,997,375 bytes in each run. The raw allocator-minus-pool
gap is 38,605,871 bytes, or 24.0428% of the paired raw pool. These are different
definitions, not interchangeable percentages. Each primary witness is also
the full sampled-window maximum of H−R. The unchanged strict reporter accepted
both new logs with exit **0**, preserving its warning: **sampled, sequential
readings; transient peaks may be missed**.

The lower ratio endpoint remains only about 0.000879 above the acceptance
band's lower edge. Three repetitions do not justify rounding away that
closeness or claiming a tighter uncertainty bound.

## Other observations and coverage

| Run | Sampled peak raw pool | Sampled peak raw allocator | Sampled peak cgroup memory.current | cgroup at primary witness | Forced end µs |
|---|---:|---:|---:|---:|---:|
| 1 | 175,251,456 | 199,177,263 | 209,051,648 | 176,283,648 | 14,105,927 |
| 2 | 175,251,456 | 199,177,263 | 209,813,504 | 175,996,928 | 14,876,497 |
| 3 | 175,251,456 | 199,177,263 | 208,355,328 | 176,373,760 | 14,652,786 |

These maxima are independently sampled, not continuous peaks or simultaneous
maxima. The stderr systemd footers for runs 2 and 3 report 320.0 KiB and
324.0 KiB, inconsistent with in-process cgroup readings. As for run 1, their
cause remains unverified. The footers are preserved, but not used as cgroup
peaks; the table uses the existing sampler's `memory.current`.

In both repeats the first recorded reservation decrease is the forced `end`.
There are 2,473 and 2,415 eligible ordinary samples respectively. Both end
with raw pool=129,048,576, allocator=145,447,823 and H=16,790,751 while the
collected result is still alive. R is zero there, not the total pool. Sampling
does not cover result teardown.

The secondary prediction-conditioned selection, R=Rpeak=31,522,816, has
68 samples from 359,328–770,520 µs in run 2 and 63 samples from
326,547–704,971 µs in run 3. Its maximum H equals the independent primary
witness in both runs. This secondary check does not replace the primary rule.

The largest positive-R point ratios anywhere are **2.292069** in run 2
(line 8, 33,412 µs) and **3.088931** in run 3 (line 4, 11,077 µs), both earlier
than the primary witness. Their respective counter intervals are
[2.195295,2.388844] and [2.627392,3.550469]. The first overlaps the prediction
band; the second clearly exceeds it. These are not failures of the specified
growth-point prediction, but prevent interpreting it as an all-times bound.
No later positive-R ratio exceeds the primary ratio in either repeat.

## Same binary and conditions

The source was re-extracted from a fresh Git archive of `0f14108` and rebuilt
inside `linux-dev` before either repeat, using the original linux-only
feature set, locked dependencies, one Cargo job and debug/test profiles without
debug info. The rebuilt measured executable's SHA-256 exactly matches run 1:
`f1a57c7c53acd31f9551e6fd3eb7b4e97b2780a47bf31fc3d2f0e1654c3c4786`.
The sampler and harness source hashes also match. No implementation changes
were needed for these repeats.

Both runs used Linux 6.8.0-149-generic aarch64, four vCPUs, Rust 1.97.1,
DataFusion 55.2.0, and:

- 16,000,000 input rows, 1,000,000 groups, the same non-null Int64 schema and
  grouping/counting query, one partition and the existing full output check.
- 8,192-row owned batches, 1,954 batches total, maximum backing buffer 65,536
  bytes; execution batch setting 16,000,000. Ownership/disjointness/copy checks
  pass, and the original array is dropped before sampling.
- `owned-no-spill` mode. Each configuration record confirms
  `temporary_files_enabled:false` before sampling.
- Separate 512 MiB single-process cgroups, zero swap, 120-second timeout,
  448 MiB pool, 32 MiB guard allowance, 250 ms observation age, and the
  unchanged 5 ms sampling target.

Runs were sequential in units `savu-no-spill-0f14108-2` and
`savu-no-spill-0f14108-3`. Environment captures were made on 2026-11-21 at
02:14:52 and 02:15:28 UTC respectively. No competing Rust build or diagnostic
process was observed at either preflight. The native build hash check passed
before measurement. There was no adjustment or retry after seeing a result.

## Evidence and verification

[evidence/no-spill-repeats](evidence/no-spill-repeats/) contains the protocol,
native rebuild log and checksums, plus a directory per new run with untouched
stdout/stderr, environment hashes, strict summary and prediction analysis.
Each `report-input.log` is the exact byte concatenation of stderr followed by
stdout, checked locally; it is not a chronological merge. Original run 1
evidence is unchanged. The analysis helper was byte-compared with the code
already committed in the first result report; its selection and verdict were
not modified for the repeats.

Only evidence and documentation change in this session. Harness, sampler,
admission logic, adapter, dependencies and Lean remain unchanged.

## What is still unknown

Three matching attempts support repeatability for this exact workload,
binary and environment. They do not establish a success probability, wider
reproducibility, concurrent-query behavior or a contractual bound. H still
includes other process allocations. Private hash-table capacities and resize
events remain uninstrumented; missed transients and sequential-reading skew
remain unknown. No admission design is chosen.
