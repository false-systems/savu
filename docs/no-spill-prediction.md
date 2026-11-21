# One prospective prediction: temporary files disabled

**Predeclared before the diagnostic run, 2026-11-21.** This file is frozen:
results belong in `docs/no-spill-result.md`, not amendments to this prediction.
The preceding evidence/report revision is `fead3e6`.

## Intervention and unchanged conditions

Run exactly one new attempt in Linux `linux-dev`. Rebuild there first. Use
the existing diagnostic binary with `owned-no-spill 8192 1000000` and
`SAVU_PROBE_ROWS=16000000 SAVU_SAMPLE_MEMORY=1`.

The only experimental setting changed is DataFusion's disk manager:
`DiskManagerMode::Disabled`, verified by `tmp_files_enabled() == false` and
recorded before sampling. Do not change DataFusion itself. Preserve:

- DataFusion 55.2.0, non-null Int64 keys, `SELECT key, COUNT(*) AS n FROM input
  GROUP BY key`, one partition and the existing result validation.
- 16,000,000 rows; 1,000,000 groups; 8,192-row owned input buffers, with
  ownership checks and the original buffer dropped before sampling.
- Execution batch setting 16,000,000; resident input reservation 129,048,576.
- 512 MiB dedicated single-process cgroup, zero swap; 448 MiB pool;
  32 MiB guard allowance; 250 ms observation age; 120-second timeout.
- Existing 5 ms sampling target and process-wide counting allocator.

Capture stdout and stderr separately. Keep both originals. Concatenate stderr
then stdout only for the existing strict reporter, not as a merged timeline.
Preserve the exit status and any partial trace. Do not rerun to obtain a match.

## Prediction and sample selection

Define H = allocator minus its initial baseline, R = pool minus its initial
baseline. **H is whole-process net growth, not aggregate-only memory.**

The source arithmetic in [relative-step-check.md](relative-step-check.md)
predicts, for old bucket count b=1,048,576 and index capacity n=8,192:

```text
R with spill headroom    = 33.5b + 8n = 35,192,832 bytes
R without spill headroom = 30b   + 8n = 31,522,816 bytes
predicted reduction      = 4*(7b/8)  =  3,670,016 bytes
prior selected H                    = 70,664,763 bytes
predicted H/R                       ≈ 2.242
```

**Primary prediction: R = 31,522,816 bytes and H/R in [2.23, 2.25] at the
largest recorded pre-release baseline-adjusted gap H−R.** Select the first
maximum in sample order, without using the predicted R or ratio to select it.
“Pre-release” means the ordinary `sample` records before the first recorded
decrease in pool reservation from the previous memory sample. Baseline is
used for subtraction, not as a candidate; forced `end` is not a candidate.
This is an observable growth-phase proxy, not an instrumented resize marker.
If no decrease is recorded, use ordinary samples through the last available
record, explicitly retaining any partial-coverage qualification.

The exact pool prediction has no numerical tolerance. For H use the sum of
the baseline and witness allocator error bounds, U. Report the point ratio
and its counter interval [(H−U)/R, (H+U)/R]. With the earlier recorded bounds,
U=196,608 and U/R is about 0.00624. Do not silently reuse that U if the new
trace records different bounds.

- **Supported at the sampled witness:** exact predicted R, and the entire
  ratio counter interval lies in the fixed [2.23, 2.25] band.
- **Contradicted at the sampled witness:** R differs, or the ratio counter
  interval is disjoint from the band. Report which component failed.
- **Undecided:** interval overlaps a band edge, missing/malformed evidence,
  no qualifying sample, or zero R (ratio undefined).

These criteria test the prospective **sampled-witness** prediction. A sampled
miss is not by itself a refutation of a shorter unsampled allocation event.
If the run is refused, killed or timed out before the expected growth point,
report that incomplete experiment instead of calling an earlier maximum the
predicted full-run event. Expected outcome is a checked completion, as in the
three original million-group runs; an incomplete outcome fails to establish
the full-run prediction.

As a secondary descriptive check, report the largest H observed with R equal
to 31,522,816 while running Rpeak also equals that value. This is deliberately
conditioned on the prediction and **cannot substitute for the primary test**.
Report any later/larger ratio and the full-run H−R maximum separately.

No new bound, admission rule, adapter or Lean change is authorized by this
prediction. Agreement would support one source-derived growth explanation
under this workload, not certify a universal factor or an operator step.
