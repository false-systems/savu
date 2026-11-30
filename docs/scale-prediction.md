# Frozen scale prediction

**Preregistered on 2026-11-21, before any scale-series diagnostic run.** Commit
and push this file before execution and record its SHA-256 in the result.
Do not edit it afterwards. Previous report revision: `eb47549`.

## Capacity decision and fixed setup

The first session action checked Linux memory at 02:26:06 UTC. The VM reports
6,053,276 KiB total, 2,068,244 KiB free and **5,649,848 KiB available** (about
5.39 GiB), with no swap. The user-service ancestor cgroups report `memory.max`
as `max`. The largest predicted growth is roughly 1.3 GB of allocator memory
including resident input, with a 256 MB result. There is room to keep the
**16,000,000-group case; the fallback is not selected**. This is capacity
planning from the preflight and hypothesis, not a promise against arbitrary
background pressure. Preserve any refusal, failure or kill as evidence.

For every attempt, including the control, use:

- Cgroup **4,294,967,296 bytes (4 GiB)**, swap max **0**, one process.
- Pool **3,221,225,472 bytes (3 GiB)**; guard margin **67,108,864 bytes
  (64 MiB)**; observation age remains **250 ms**.
- Timeout **300 seconds**. The previous values were 512 MiB cgroup, 448 MiB
  pool, 32 MiB guard margin and 120 seconds. A larger guard margin holds back
  more room; it does not grant extra capacity. The raised cgroup/pool provide
  the intended headroom. No reservation or telemetry checks are bypassed.
- Native-rebuilt Linux diagnostic binary, DataFusion 55.2.0 unpatched,
  `owned-no-spill 8192 GROUPS`, `SAVU_PROBE_ROWS=16000000`,
  `SAVU_SAMPLE_MEMORY=1`, **`SAVU_PROBE_LIMITS=scale`**.
- Same 16,000,000 total rows, non-null Int64 key, COUNT query, one partition,
  owned 8,192-row batches, execution batch setting 16,000,000, temporary files
  disabled, original buffer dropped before sampling, full output validation.
- Same sampler and counting allocator; no admission, adapter or Lean changes.

The dedicated cgroup size must match the selected profile exactly. Wrong
limits, nonzero swap, unknown profiles and unavailable telemetry remain errors.
Record the actual profile and disk-manager state before sampling.

## Attempts and stop rule

The final user instruction, **“run it at least 3 times,”** supersedes the
earlier one-attempt-per-size wording. Run **exactly three scheduled attempts
per size**, not retries until success, sequentially in this order:

1. 1,000,000 groups: controls 1, 2 and 3.
2. 2,000,000 groups: attempts 1, 2 and 3.
3. 8,000,000 groups: attempts 1, 2 and 3.
4. 16,000,000 groups: attempts 1, 2 and 3.

Every control must be **supported under the primary acceptance rule below**.
If any control is contradicted, undecided, refused, killed, timed out or has
invalid evidence, stop the series immediately. Do not run the remaining
controls or larger sizes. For a non-control failure, retain it and continue
only the remaining predeclared attempts; never replace it with an extra run.
Do not change limits, input sizes, thresholds, timeout or selection after
seeing results. The 4,000,000-group fallback numbers below are retained for
completeness, but that size is not scheduled after the successful preflight.

## Fixed arithmetic and predictions

Let H = allocator minus its initial baseline and R = pool minus its initial
baseline. **H is whole-process net growth, not aggregate-only memory.**
For the hypothesized last hash-table doubling from b buckets:

```text
R          = 30*b + 65,536
containers = 67*b + 65,552
X          = H - containers
```

| Groups | b | Predicted R, exact bytes | Predicted containers, bytes | H/R about, using prior X=200,047 | Held-result H minimum, bytes |
|---|---:|---:|---:|---:|---:|
| 1,000,000, control | 1,048,576 | 31,522,816 | 70,320,144 | 2.2371 | 16,000,000 |
| 2,000,000 | 2,097,152 | 62,980,096 | 140,574,736 | 2.2352 | 32,000,000 |
| 8,000,000 | 8,388,608 | 251,723,776 | 562,102,288 | 2.2338 | 128,000,000 |
| 16,000,000 | 16,777,216 | 503,382,016 | 1,124,139,024 | 2.2336 | 256,000,000 |
| 4,000,000, unused fallback | 4,194,304 | 125,894,656 | 281,083,920 | 2.2343 | 64,000,000 |

The displayed approximate ratios are descriptive, not acceptance bands. Do
not substitute the prior [2.23,2.25] criterion for the X criterion below.

## Primary witness and acceptance

Use the unchanged selection: **first maximum H−R among ordinary samples before
the first recorded pool decrease**. Neither predicted R nor X selects the
witness. Baseline is for subtraction, forced `end` is not a candidate. If no
decrease was recorded, use available ordinary samples and label coverage
partial if the query did not complete. A kill trace has recorded extrema,
not complete peaks.

At that witness, U is the **sum of its recorded allocator error bound and the
baseline's recorded bound**. The X counter interval is `[H-containers-U,
H-containers+U]`. Do not average repeats or assume counter errors cancel.

- **Supported:** exact predicted R and the entire X counter interval lies
  inside **[0,857,782] bytes**, endpoints included.
- **Contradicted at the recorded witness:** R differs, or the X interval is
  wholly outside that range.
- **Undecided:** an interval crosses a range edge, or no valid witness/error
  bound exists. Missing data never becomes zero.

A refused, killed or timed-out run does not establish the full-run last-growth
prediction. Apply the same acceptance rules to its recorded witness and label
that verdict as covering a partial prefix only; do not replace its R mismatch
with a favorable interpretation. Any support on a prefix is not a complete-run
success. Controls must complete correctly and be supported to proceed. A
mismatching sampled witness is contradicted under the rule even though
sampling alone may miss a shorter allocation event.

The [0,857,782] range comes from the earlier fitted counter upper envelope;
it is a hypothesis here, not an already established bound on X.

## Secondary predictions, never used to accept or reject the primary

1. At the forced `end`, with the collected result still held, H is at least
   16 bytes per group (last table column). Compare both the point value and
   `[H-U,H+U]` to the minimum. Supported means the lower edge meets it;
   contradicted means the upper edge is below it; otherwise undecided. Missing
   held-result end coverage is unknown, not a zero-byte result.
2. No recorded sample **after the primary witness** has larger H−R. Report
   the maximum later value and point comparison, including `end`. A positive
   excess no larger than the two samples' allocator error bounds combined is
   undecided physically; the common baseline cancels in this difference.
   Partial coverage cannot establish the full-run secondary. Do not change the
   primary witness to a later sample to make this prediction pass.

## Capture and limits of the result

Capture each attempt's stdout/stderr separately; keep exit status, unit name,
configuration, ownership proof, source/binary hashes and preflight. Preserve
all attempts, including failures. Feed the byte concatenation stderr then
stdout to the unchanged strict reporter; this is not a chronological merge.
Use a read-only Rust analysis helper for the frozen calculations and report
every run individually, with one table per run and no averaging.

The selector is the unchanged Rust code embedded in `docs/no-spill-result.md`
(source SHA-256 `53c41d619b12a685d83bbba144a3f18790b40ee11def0ebf401ab4d8b14210fa`).
Its former ratio-band verdict is ignored. The scale acceptance/secondary
checker is committed as `docs/evidence/scale/analyze.rs`, source SHA-256
`ec250626c56b163e0a69daab0f91224bba48c4ea4b17997c1b9126f7cb4a85e3`.
It reads the selector JSON and raw stdout, checks their witness/coverage
agreement, and applies the new fixed X test without changing selection.

These predictions test recorded growth and held-output observations. They do
not instrument private capacities, prove allocation attribution, bound
unobserved transients or establish an enforcement design. Nothing is to be
merged, published or deployed.
