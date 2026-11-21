# Utf8-key prospective prediction results

The two cases use `SELECT key, COUNT(*) FROM t GROUP BY key`, with plain,
non-null Utf8 keys. A has 16-byte zero-padded decimal keys. B appends zero
through sixteen ASCII `x` bytes, according to the zero-based group number
modulo 17. Every run has 16,000,000 input rows. The group prefix is unique.

## Preregistration and independence

The immutable [derivation](string-key-derivation.md) and
[predictability table/predictions](string-key-prediction.md) were committed
and pushed together at **73f0ef039a95b02ad1711c28d2570e9b616f4162**, before
the first sampled attempt. Their SHA-256 hashes are respectively
`72014ffd988e24468d0d7fced3b4aad80b63772fc9d39740e9d383adb48827e7` and
`7dd5ed7e8a3ff461494823ddf657fe27ccef8e10be4ea7a06e0419af4331a0ad`.
The [frozen-file manifest](evidence/string-key/frozen-files.sha256) also pins
the arithmetic, checker and diagnostic source. Neither document was revised
after measurement.

Before that push there were only two SQL executions of the new query: one
48-row, 19-group correctness/plan check per case, with sampling disabled.
The source arithmetic and layout/fixture tests did not run sampled SQL.
The Int64 layout, capacity patterns, ratios, residual point and result sizes
were not inputs to the Utf8 derivation. Reused measurement properties and the
empirical residual tolerance are identified in the frozen documents.

The source index S1–S12 in the derivation gives the pinned file, function and
line for each engine claim. The plan reports one `AggregateExec: mode=Single`,
above a one-partition data source, with a projection for the COUNT alias.
The checked plain Utf8 schema selects `GroupValuesBytes<i32>` through
`new_group_values` [S1]. That private implementation name is inferred from
source, not printed by the plan. Each attempt preserves its own plan.

## Settings and capacity

Linux aarch64; DataFusion 55.2.0; Arrow 59.3.2; Rust 1.97.1. The native binary
SHA-256 was `c0edf00f2efe79da74caeb46e0a4b57375d23c92f9f33e83d2a223c973fe6f46`.
Its hash was checked before every attempt. No binary rebuild or unplanned
setting change occurred between attempts.

Every attempt used a 4 GiB cgroup, a 3 GiB pool, a 64 MiB guard margin,
250 ms maximum observation age, zero swap and a 300-second timeout.
Input batches owned their buffers and contained at most 8,192 rows.
The execution/output batch target was 16,000,000 rows. Temporary files were
disabled. Ownership checks covered both offsets and value bytes, disjointness,
copied values and destruction of the original input before the baseline.

The initial capacity check recorded 5,582,732 KiB available; the
[pre-series check](evidence/string-key/pre-series.txt) recorded 5,626,228 KiB.
The largest named event plus input reservation, guard and empirical tolerance
was estimated at 2,916,295,978 bytes, below 4 GiB. Both 16M cases stayed in the
frozen schedule. This was capacity planning, not a bound on all kernel charge.

The schedule was three Int64 count-only 1M controls, then three attempts at
each of 1M, 2M, 8M and 16M groups for A, then the same for B. No attempt was
retried, replaced or tuned. A control failure would have stopped the schedule.

## Reading the individual tables

All memory numbers are bytes. **H is whole-process allocator growth above its
baseline**, not aggregate-only memory. R is pool growth above its baseline.
The primary is the first maximum H−R among ordinary samples before the first
recorded pool decrease. Baseline and forced-end samples cannot win. Selection
does not inspect predicted R. Lines identify the raw stdout, starting at one.

For container interval [Clo, Chi] and recorded allocator uncertainty U, the
residual interval is `[H−U−Chi, H+U−Clo]`. U is the sum of baseline and witness
error bounds. All primary container predictions here are points. Acceptance
requires exact R and the entire residual interval inside **[0, 857,782]**.
That range is an earlier measured tolerance, not a source-derived bound.
An interval crossing a tolerance edge is undecided, not contradicted.

The pool has two distinct peaks. The sampled query window starts after input
copying. The existing whole-run recorder also includes original plus copied
input during setup. Utf8 copies add one terminal offset per batch, so simply
doubling the baseline reservation would predict the setup peak incorrectly.

End H is compared primarily with the frozen logical-result floor. The table
also checks the written, stronger retained-capacity alternative using the
counter interval. These are secondary checks, not primary acceptance.

The hypothetical charge is `(127/56) × peak R` for A and `(143/72) × peak R`
for B. Both factors were derived afresh from the leading source terms.
The comparison uses **peak sampled whole-process H**, not a continuous true
peak. The table preserves exact fractional charge as well as decimal bytes
and percentage excess. Neither tolerance nor a fitted residual enters it.
No enforcement design is selected or changed.

Raw allocator and cgroup readings at the witness are reported separately.
They are sequential readings of different quantities. Their difference is
not measurement error to subtract from the prediction and is not a proof of
physical old/new-buffer coexistence. Short events between samples may be missed.

## Outcomes and verdicts

All 27 scheduled attempts ran once, in order. Three controls completed and
matched R=31,522,816. **Twenty-one string attempts completed and supported the
frozen prediction:** all three attempts at every A size, and all three at B's
1M, 2M and 8M sizes. Every completed string attempt also matched both exact
reservation-peak predictions and passed the logical held-result minimum.

**B at 16M was cooperatively refused in all three attempts. Its full-run
verdict is undecided in each attempt.** The observed witness arithmetic was
supported in each prefix: R=1,208,083,616; H=2,399,472,649; predicted containers
2,399,272,976; residual 199,673 with counter interval [3,065, 396,281]. These
numbers do not establish the uncompleted successful path or its result handoff.
No attempt was killed or timed out. There was no retry, tuning or fallback.

Each B16M refusal requested **469,762,048 bytes**. Available room was
**468,581,628**, **468,253,948**, and **468,049,148** in attempts 1, 2 and 3,
respectively. The guard's outstanding-promises deduction was not included in
the simple physical-fit preflight. The separate
[post-hoc note](string-key-post-mortem.md) explains this capacity-planning
omission, its source evidence, and why none of the written main alternatives
would have established guard admission. Nothing in the frozen files is repaired.

For all 24 string witnesses, the recorded residual intervals lay wholly inside
the frozen empirical tolerance. No witness R or residual contradicted its
prediction. This includes the refused prefixes, which remain explicitly
qualified. No recorded sample after a primary had a larger point H−R; that
statement covers only each recorded window, not unobserved future execution.

The completed-query charge excess for A was 49.838845%, 49.919314%, 49.979810%
and 49.989921% at 1M, 2M, 8M and 16M, respectively, in each of the three
individual attempts. For B it was 38.746939%, 38.817829% and 38.871109% at 1M,
2M and 8M, respectively, in each attempt. These are repeated observations,
not averages. Each table gives the full calculation and counter interval.

There is **no completed-query cost figure for B16M**. The requested calculation
on its observed prefix gives charge `172755957088 / 72` = 2,399,388,292.888889
bytes versus sampled prefix H maximum 2,399,472,649. The point difference is
−84,356.111111 bytes, or −0.003516%, in each attempt. The charge is inside H's
counter interval [2,399,276,041, 2,399,669,257]. This is neither established
undercharging nor a reduction in completed-query overhead. Refusal prevented
the final reservation increase that the successful-path comparison would use.

## Judgment calls checked against their written alternatives

- **Container inventory:** the chosen six-buffer calculation passes the
  tolerance at every observed string witness. Including the prewritten extra
  184 header bytes would also pass: subtract 184 from each residual interval.
  The tolerance cannot distinguish these inventories. Neither is a source
  bound on all process growth.
- **Capacity growth:** exact witness R and both reservation peaks matched for
  every completed string attempt. The observed refused prefixes also matched
  R, but not a completed reservation peak. The in-place/moving realloc ranges
  remain weak and physically unresolved; the experiment does not select an
  endpoint merely because the larger table event matched.
- **Five-millisecond sampling:** every selected string witness matched the
  last-table-event R. The written preceding-table alternative predicts a
  different R in every row and does not describe the selected samples here.
  This supports the chosen attribution without directly logging a resize or
  guaranteeing that another execution will catch it.
- **Held-result comparison:** the chosen logical minimum passes in all 21
  completed string attempts. The stronger retained-capacity alternative is
  **undecided in every one** because its threshold lies inside the recorded H
  interval. Neither end comparison is exercised by the three refused attempts;
  their end H=3,089 is cleanup, not a held result.
- **Capacity preflight:** the physical/pool fit calculation did not establish
  the separate guard condition. This was the procedure's failed completeness
  judgment, documented post hoc, not an excuse to retune the experiment.

R, named containers, successful-path reservation peaks and retained result-buffer
capacities were exact **conditional source predictions**. Vector physical
overlap had explicitly weak ranges. Whole-process H, residual X, cgroup charge
and sampling timing were not predictable from source alone. The observations
do not change those classifications retroactively.

## control: 1000000 groups, attempt 1

[Stdout](evidence/string-key/control-r1/stdout.log) · [plan/stderr](evidence/string-key/control-r1/stderr.log) · [tool status](evidence/string-key/control-r1/tool-status.json).

| Check | Observed / predicted |
|---|---|
| Process / selector / analysis / strict reporter exit | 0 / 0 / 0 / 0 |
| Outcome / samples / coverage | correct / 2411 / completed sampled window; not continuous peaks |
| Primary stdout line / elapsed µs | 101 / 591395 |
| R / expected R | 31522816 / 31522816 |
| H, whole-process growth | 70520201 |
| Full-run verdict | **supported** |
| Witness arithmetic verdict | supported |
| Witness allocator / its error bound / cgroup memory.current | 199178748 / 131072 / 176332800 |
| Witness raw allocator minus cgroup | 22845948 |
| Baseline allocator / pool / error bound | 128658547 / 129048576 / 65536 |
| Sampled query-window raw pool / allocator / cgroup maxima | 175251456 / 199178748 / 208052224 |
| Whole-run pool maximum | 258097152 |
| Held-result end line / R / H / counter interval | 2411 / 0 / 16790761 / [16594153, 16987369] |
| Largest later H−R / excess over primary / larger samples | 38997385 / 0 / 0 |

## control: 1000000 groups, attempt 2

[Stdout](evidence/string-key/control-r2/stdout.log) · [plan/stderr](evidence/string-key/control-r2/stderr.log) · [tool status](evidence/string-key/control-r2/tool-status.json).

| Check | Observed / predicted |
|---|---|
| Process / selector / analysis / strict reporter exit | 0 / 0 / 0 / 0 |
| Outcome / samples / coverage | correct / 2467 / completed sampled window; not continuous peaks |
| Primary stdout line / elapsed µs | 109 / 629048 |
| R / expected R | 31522816 / 31522816 |
| H, whole-process growth | 70520201 |
| Full-run verdict | **supported** |
| Witness arithmetic verdict | supported |
| Witness allocator / its error bound / cgroup memory.current | 199178748 / 131072 / 177086464 |
| Witness raw allocator minus cgroup | 22092284 |
| Baseline allocator / pool / error bound | 128658547 / 129048576 / 65536 |
| Sampled query-window raw pool / allocator / cgroup maxima | 175251456 / 199178748 / 208543744 |
| Whole-run pool maximum | 258097152 |
| Held-result end line / R / H / counter interval | 2467 / 0 / 16790761 / [16594153, 16987369] |
| Largest later H−R / excess over primary / larger samples | 38997385 / 0 / 0 |

## control: 1000000 groups, attempt 3

[Stdout](evidence/string-key/control-r3/stdout.log) · [plan/stderr](evidence/string-key/control-r3/stderr.log) · [tool status](evidence/string-key/control-r3/tool-status.json).

| Check | Observed / predicted |
|---|---|
| Process / selector / analysis / strict reporter exit | 0 / 0 / 0 / 0 |
| Outcome / samples / coverage | correct / 2494 / completed sampled window; not continuous peaks |
| Primary stdout line / elapsed µs | 106 / 612606 |
| R / expected R | 31522816 / 31522816 |
| H, whole-process growth | 70520201 |
| Full-run verdict | **supported** |
| Witness arithmetic verdict | supported |
| Witness allocator / its error bound / cgroup memory.current | 199178748 / 131072 / 176885760 |
| Witness raw allocator minus cgroup | 22292988 |
| Baseline allocator / pool / error bound | 128658547 / 129048576 / 65536 |
| Sampled query-window raw pool / allocator / cgroup maxima | 175251456 / 199178748 / 209391616 |
| Whole-run pool maximum | 258097152 |
| Held-result end line / R / H / counter interval | 2494 / 0 / 16790761 / [16594153, 16987369] |
| Largest later H−R / excess over primary / larger samples | 38997385 / 0 / 0 |

## A: 1000000 groups, attempt 1

[Stdout](evidence/string-key/a-g1000000-r1/stdout.log) · [plan/stderr](evidence/string-key/a-g1000000-r1/stderr.log) · [tool status](evidence/string-key/a-g1000000-r1/tool-status.json).

| Check | Observed / predicted |
|---|---|
| Process / selector / analysis / strict reporter exit | 0 / 0 / 0 / 0 |
| Outcome / samples / coverage | correct / 2944 / completed sampled window; not continuous peaks |
| Primary stdout line / elapsed µs | 153 / 901030 |
| R / expected R | 58844320 / 58844320 |
| H, whole-process growth | 133500153 |
| Containers, frozen lower / upper | 133300240 / 133300240 |
| X / counter interval | 199913 / [3305, 396521] |
| Full-run verdict | **supported** |
| Witness arithmetic verdict | supported |
| Witness allocator / its error bound / cgroup memory.current | 454323025 / 131072 / 400252928 |
| Witness raw allocator minus cgroup | 54070097 |
| Baseline allocator / pool / error bound | 320822872 / 321056392 / 65536 |
| Sampled query-window raw pool / allocator / cgroup maxima | 409260840 / 454323025 / 464318464 |
| Whole-run pool maximum | 642104972 |
| Held-result end line / R / H / counter interval | 2944 / 0 / 29373760 / [29177152, 29570368] |
| Query-window pool peak prediction / verdict | 409260840 / supported |
| Whole-run pool peak prediction / verdict | 642104972 / supported |
| End logical floor / verdict | 28000004 / supported |
| Stronger end-capacity alternative / interval verdict | 29360128 / undecided |
| Sampled peaks: R / whole-process H / H interval | 88204448 / 133500153 / [133303545, 133696761] |
| Hypothetical factor / charge fraction / decimal bytes | 127/56 / 11201964896/56 / 200035087.428571 |
| Completed-query charge minus sampled H maximum / percent | 66534934.428571 / 49.838845% |
| Largest later H−R / excess over primary / larger samples | 74655833 / 0 / 0 |

## A: 1000000 groups, attempt 2

[Stdout](evidence/string-key/a-g1000000-r2/stdout.log) · [plan/stderr](evidence/string-key/a-g1000000-r2/stderr.log) · [tool status](evidence/string-key/a-g1000000-r2/tool-status.json).

| Check | Observed / predicted |
|---|---|
| Process / selector / analysis / strict reporter exit | 0 / 0 / 0 / 0 |
| Outcome / samples / coverage | correct / 2905 / completed sampled window; not continuous peaks |
| Primary stdout line / elapsed µs | 148 / 876453 |
| R / expected R | 58844320 / 58844320 |
| H, whole-process growth | 133500153 |
| Containers, frozen lower / upper | 133300240 / 133300240 |
| X / counter interval | 199913 / [3305, 396521] |
| Full-run verdict | **supported** |
| Witness arithmetic verdict | supported |
| Witness allocator / its error bound / cgroup memory.current | 454323025 / 131072 / 400453632 |
| Witness raw allocator minus cgroup | 53869393 |
| Baseline allocator / pool / error bound | 320822872 / 321056392 / 65536 |
| Sampled query-window raw pool / allocator / cgroup maxima | 409260840 / 454323025 / 465989632 |
| Whole-run pool maximum | 642104972 |
| Held-result end line / R / H / counter interval | 2905 / 0 / 29373760 / [29177152, 29570368] |
| Query-window pool peak prediction / verdict | 409260840 / supported |
| Whole-run pool peak prediction / verdict | 642104972 / supported |
| End logical floor / verdict | 28000004 / supported |
| Stronger end-capacity alternative / interval verdict | 29360128 / undecided |
| Sampled peaks: R / whole-process H / H interval | 88204448 / 133500153 / [133303545, 133696761] |
| Hypothetical factor / charge fraction / decimal bytes | 127/56 / 11201964896/56 / 200035087.428571 |
| Completed-query charge minus sampled H maximum / percent | 66534934.428571 / 49.838845% |
| Largest later H−R / excess over primary / larger samples | 74655833 / 0 / 0 |

## A: 1000000 groups, attempt 3

[Stdout](evidence/string-key/a-g1000000-r3/stdout.log) · [plan/stderr](evidence/string-key/a-g1000000-r3/stderr.log) · [tool status](evidence/string-key/a-g1000000-r3/tool-status.json).

| Check | Observed / predicted |
|---|---|
| Process / selector / analysis / strict reporter exit | 0 / 0 / 0 / 0 |
| Outcome / samples / coverage | correct / 2849 / completed sampled window; not continuous peaks |
| Primary stdout line / elapsed µs | 147 / 874500 |
| R / expected R | 58844320 / 58844320 |
| H, whole-process growth | 133500153 |
| Containers, frozen lower / upper | 133300240 / 133300240 |
| X / counter interval | 199913 / [3305, 396521] |
| Full-run verdict | **supported** |
| Witness arithmetic verdict | supported |
| Witness allocator / its error bound / cgroup memory.current | 454323025 / 131072 / 400519168 |
| Witness raw allocator minus cgroup | 53803857 |
| Baseline allocator / pool / error bound | 320822872 / 321056392 / 65536 |
| Sampled query-window raw pool / allocator / cgroup maxima | 409260840 / 454323025 / 464183296 |
| Whole-run pool maximum | 642104972 |
| Held-result end line / R / H / counter interval | 2849 / 0 / 29373760 / [29177152, 29570368] |
| Query-window pool peak prediction / verdict | 409260840 / supported |
| Whole-run pool peak prediction / verdict | 642104972 / supported |
| End logical floor / verdict | 28000004 / supported |
| Stronger end-capacity alternative / interval verdict | 29360128 / undecided |
| Sampled peaks: R / whole-process H / H interval | 88204448 / 133500153 / [133303545, 133696761] |
| Hypothetical factor / charge fraction / decimal bytes | 127/56 / 11201964896/56 / 200035087.428571 |
| Completed-query charge minus sampled H maximum / percent | 66534934.428571 / 49.838845% |
| Largest later H−R / excess over primary / larger samples | 74655833 / 0 / 0 |

## A: 2000000 groups, attempt 1

[Stdout](evidence/string-key/a-g2000000-r1/stdout.log) · [plan/stderr](evidence/string-key/a-g2000000-r1/stderr.log) · [tool status](evidence/string-key/a-g2000000-r1/tool-status.json).

| Check | Observed / predicted |
|---|---|
| Process / selector / analysis / strict reporter exit | 0 / 0 / 0 / 0 |
| Outcome / samples / coverage | correct / 4758 / completed sampled window; not continuous peaks |
| Primary stdout line / elapsed µs | 402 / 2400963 |
| R / expected R | 117564576 / 117564576 |
| H, whole-process growth | 266669320 |
| Containers, frozen lower / upper | 266469392 / 266469392 |
| X / counter interval | 199928 / [3320, 396536] |
| Full-run verdict | **supported** |
| Witness arithmetic verdict | supported |
| Witness allocator / its error bound / cgroup memory.current | 587492192 / 131072 / 475926528 |
| Witness raw allocator minus cgroup | 111565664 |
| Baseline allocator / pool / error bound | 320822872 / 321056392 / 65536 |
| Sampled query-window raw pool / allocator / cgroup maxima | 497341224 / 587492192 / 607567872 |
| Whole-run pool maximum | 642104972 |
| Held-result end line / R / H / counter interval | 4758 / 0 / 58733888 / [58537280, 58930496] |
| Query-window pool peak prediction / verdict | 497341224 / supported |
| Whole-run pool peak prediction / verdict | 642104972 / supported |
| End logical floor / verdict | 56000004 / supported |
| Stronger end-capacity alternative / interval verdict | 58720256 / undecided |
| Sampled peaks: R / whole-process H / H interval | 176284832 / 266669320 / [266472712, 266865928] |
| Hypothetical factor / charge fraction / decimal bytes | 127/56 / 22388173664/56 / 399788815.428571 |
| Completed-query charge minus sampled H maximum / percent | 133119495.428571 / 49.919314% |
| Largest later H−R / excess over primary / larger samples | 149104744 / 0 / 0 |

## A: 2000000 groups, attempt 2

[Stdout](evidence/string-key/a-g2000000-r2/stdout.log) · [plan/stderr](evidence/string-key/a-g2000000-r2/stderr.log) · [tool status](evidence/string-key/a-g2000000-r2/tool-status.json).

| Check | Observed / predicted |
|---|---|
| Process / selector / analysis / strict reporter exit | 0 / 0 / 0 / 0 |
| Outcome / samples / coverage | correct / 4611 / completed sampled window; not continuous peaks |
| Primary stdout line / elapsed µs | 404 / 2371259 |
| R / expected R | 117564576 / 117564576 |
| H, whole-process growth | 266669320 |
| Containers, frozen lower / upper | 266469392 / 266469392 |
| X / counter interval | 199928 / [3320, 396536] |
| Full-run verdict | **supported** |
| Witness arithmetic verdict | supported |
| Witness allocator / its error bound / cgroup memory.current | 587492192 / 131072 / 477949952 |
| Witness raw allocator minus cgroup | 109542240 |
| Baseline allocator / pool / error bound | 320822872 / 321056392 / 65536 |
| Sampled query-window raw pool / allocator / cgroup maxima | 497341224 / 587492192 / 607711232 |
| Whole-run pool maximum | 642104972 |
| Held-result end line / R / H / counter interval | 4611 / 0 / 58733888 / [58537280, 58930496] |
| Query-window pool peak prediction / verdict | 497341224 / supported |
| Whole-run pool peak prediction / verdict | 642104972 / supported |
| End logical floor / verdict | 56000004 / supported |
| Stronger end-capacity alternative / interval verdict | 58720256 / undecided |
| Sampled peaks: R / whole-process H / H interval | 176284832 / 266669320 / [266472712, 266865928] |
| Hypothetical factor / charge fraction / decimal bytes | 127/56 / 22388173664/56 / 399788815.428571 |
| Completed-query charge minus sampled H maximum / percent | 133119495.428571 / 49.919314% |
| Largest later H−R / excess over primary / larger samples | 149104744 / 0 / 0 |

## A: 2000000 groups, attempt 3

[Stdout](evidence/string-key/a-g2000000-r3/stdout.log) · [plan/stderr](evidence/string-key/a-g2000000-r3/stderr.log) · [tool status](evidence/string-key/a-g2000000-r3/tool-status.json).

| Check | Observed / predicted |
|---|---|
| Process / selector / analysis / strict reporter exit | 0 / 0 / 0 / 0 |
| Outcome / samples / coverage | correct / 6386 / completed sampled window; not continuous peaks |
| Primary stdout line / elapsed µs | 419 / 2538374 |
| R / expected R | 117564576 / 117564576 |
| H, whole-process growth | 266669320 |
| Containers, frozen lower / upper | 266469392 / 266469392 |
| X / counter interval | 199928 / [3320, 396536] |
| Full-run verdict | **supported** |
| Witness arithmetic verdict | supported |
| Witness allocator / its error bound / cgroup memory.current | 587492192 / 131072 / 476704768 |
| Witness raw allocator minus cgroup | 110787424 |
| Baseline allocator / pool / error bound | 320822872 / 321056392 / 65536 |
| Sampled query-window raw pool / allocator / cgroup maxima | 497341224 / 587492192 / 608825344 |
| Whole-run pool maximum | 642104972 |
| Held-result end line / R / H / counter interval | 6386 / 0 / 58733888 / [58537280, 58930496] |
| Query-window pool peak prediction / verdict | 497341224 / supported |
| Whole-run pool peak prediction / verdict | 642104972 / supported |
| End logical floor / verdict | 56000004 / supported |
| Stronger end-capacity alternative / interval verdict | 58720256 / undecided |
| Sampled peaks: R / whole-process H / H interval | 176284832 / 266669320 / [266472712, 266865928] |
| Hypothetical factor / charge fraction / decimal bytes | 127/56 / 22388173664/56 / 399788815.428571 |
| Completed-query charge minus sampled H maximum / percent | 133119495.428571 / 49.919314% |
| Largest later H−R / excess over primary / larger samples | 149104744 / 0 / 0 |

## A: 8000000 groups, attempt 1

[Stdout](evidence/string-key/a-g8000000-r1/stdout.log) · [plan/stderr](evidence/string-key/a-g8000000-r1/stderr.log) · [tool status](evidence/string-key/a-g8000000-r1/tool-status.json).

| Check | Observed / predicted |
|---|---|
| Process / selector / analysis / strict reporter exit | 0 / 0 / 0 / 0 |
| Outcome / samples / coverage | correct / 14611 / completed sampled window; not continuous peaks |
| Primary stdout line / elapsed µs | 3850 / 23336264 |
| R / expected R | 469886112 / 469886112 |
| H, whole-process growth | 1065684232 |
| Containers, frozen lower / upper | 1065484304 / 1065484304 |
| X / counter interval | 199928 / [3320, 396536] |
| Full-run verdict | **supported** |
| Witness arithmetic verdict | supported |
| Witness allocator / its error bound / cgroup memory.current | 1386507104 / 131072 / 812515328 |
| Witness raw allocator minus cgroup | 573991776 |
| Baseline allocator / pool / error bound | 320822872 / 321056392 / 65536 |
| Sampled query-window raw pool / allocator / cgroup maxima | 1025823528 / 1386507104 / 1366425600 |
| Whole-run pool maximum | 1025823528 |
| Held-result end line / R / H / counter interval | 14611 / 0 / 234894656 / [234698048, 235091264] |
| Query-window pool peak prediction / verdict | 1025823528 / supported |
| Whole-run pool peak prediction / verdict | 1025823528 / supported |
| End logical floor / verdict | 224000004 / supported |
| Stronger end-capacity alternative / interval verdict | 234881024 / undecided |
| Sampled peaks: R / whole-process H / H interval | 704767136 / 1065684232 / [1065487624, 1065880840] |
| Hypothetical factor / charge fraction / decimal bytes | 127/56 / 89505426272/56 / 1598311183.428572 |
| Completed-query charge minus sampled H maximum / percent | 532626951.428571 / 49.979810% |
| Largest later H−R / excess over primary / larger samples | 595798120 / 0 / 0 |

## A: 8000000 groups, attempt 2

[Stdout](evidence/string-key/a-g8000000-r2/stdout.log) · [plan/stderr](evidence/string-key/a-g8000000-r2/stderr.log) · [tool status](evidence/string-key/a-g8000000-r2/tool-status.json).

| Check | Observed / predicted |
|---|---|
| Process / selector / analysis / strict reporter exit | 0 / 0 / 0 / 0 |
| Outcome / samples / coverage | correct / 12253 / completed sampled window; not continuous peaks |
| Primary stdout line / elapsed µs | 3860 / 23703929 |
| R / expected R | 469886112 / 469886112 |
| H, whole-process growth | 1065684232 |
| Containers, frozen lower / upper | 1065484304 / 1065484304 |
| X / counter interval | 199928 / [3320, 396536] |
| Full-run verdict | **supported** |
| Witness arithmetic verdict | supported |
| Witness allocator / its error bound / cgroup memory.current | 1386507104 / 131072 / 815398912 |
| Witness raw allocator minus cgroup | 571108192 |
| Baseline allocator / pool / error bound | 320822872 / 321056392 / 65536 |
| Sampled query-window raw pool / allocator / cgroup maxima | 1025823528 / 1386507104 / 1364328448 |
| Whole-run pool maximum | 1025823528 |
| Held-result end line / R / H / counter interval | 12253 / 0 / 234894656 / [234698048, 235091264] |
| Query-window pool peak prediction / verdict | 1025823528 / supported |
| Whole-run pool peak prediction / verdict | 1025823528 / supported |
| End logical floor / verdict | 224000004 / supported |
| Stronger end-capacity alternative / interval verdict | 234881024 / undecided |
| Sampled peaks: R / whole-process H / H interval | 704767136 / 1065684232 / [1065487624, 1065880840] |
| Hypothetical factor / charge fraction / decimal bytes | 127/56 / 89505426272/56 / 1598311183.428572 |
| Completed-query charge minus sampled H maximum / percent | 532626951.428571 / 49.979810% |
| Largest later H−R / excess over primary / larger samples | 595798120 / 0 / 0 |

## A: 8000000 groups, attempt 3

[Stdout](evidence/string-key/a-g8000000-r3/stdout.log) · [plan/stderr](evidence/string-key/a-g8000000-r3/stderr.log) · [tool status](evidence/string-key/a-g8000000-r3/tool-status.json).

| Check | Observed / predicted |
|---|---|
| Process / selector / analysis / strict reporter exit | 0 / 0 / 0 / 0 |
| Outcome / samples / coverage | correct / 12365 / completed sampled window; not continuous peaks |
| Primary stdout line / elapsed µs | 3906 / 23636029 |
| R / expected R | 469886112 / 469886112 |
| H, whole-process growth | 1065684232 |
| Containers, frozen lower / upper | 1065484304 / 1065484304 |
| X / counter interval | 199928 / [3320, 396536] |
| Full-run verdict | **supported** |
| Witness arithmetic verdict | supported |
| Witness allocator / its error bound / cgroup memory.current | 1386507104 / 131072 / 816177152 |
| Witness raw allocator minus cgroup | 570329952 |
| Baseline allocator / pool / error bound | 320822872 / 321056392 / 65536 |
| Sampled query-window raw pool / allocator / cgroup maxima | 1025823528 / 1386507104 / 1365893120 |
| Whole-run pool maximum | 1025823528 |
| Held-result end line / R / H / counter interval | 12365 / 0 / 234894656 / [234698048, 235091264] |
| Query-window pool peak prediction / verdict | 1025823528 / supported |
| Whole-run pool peak prediction / verdict | 1025823528 / supported |
| End logical floor / verdict | 224000004 / supported |
| Stronger end-capacity alternative / interval verdict | 234881024 / undecided |
| Sampled peaks: R / whole-process H / H interval | 704767136 / 1065684232 / [1065487624, 1065880840] |
| Hypothetical factor / charge fraction / decimal bytes | 127/56 / 89505426272/56 / 1598311183.428572 |
| Completed-query charge minus sampled H maximum / percent | 532626951.428571 / 49.979810% |
| Largest later H−R / excess over primary / larger samples | 595798120 / 0 / 0 |

## A: 16000000 groups, attempt 1

[Stdout](evidence/string-key/a-g16000000-r1/stdout.log) · [plan/stderr](evidence/string-key/a-g16000000-r1/stderr.log) · [tool status](evidence/string-key/a-g16000000-r1/tool-status.json).

| Check | Observed / predicted |
|---|---|
| Process / selector / analysis / strict reporter exit | 0 / 0 / 0 / 0 |
| Outcome / samples / coverage | correct / 18228 / completed sampled window; not continuous peaks |
| Primary stdout line / elapsed µs | 13632 / 83568439 |
| R / expected R | 939648160 / 939648160 |
| H, whole-process growth | 2131037193 |
| Containers, frozen lower / upper | 2130837520 / 2130837520 |
| X / counter interval | 199673 / [3065, 396281] |
| Full-run verdict | **supported** |
| Witness arithmetic verdict | supported |
| Witness allocator / its error bound / cgroup memory.current | 2451860324 / 131072 / 1316581376 |
| Witness raw allocator minus cgroup | 1135278948 |
| Baseline allocator / pool / error bound | 320823131 / 321056392 / 65536 |
| Sampled query-window raw pool / allocator / cgroup maxima | 1730466600 / 2451860324 / 2404925440 |
| Whole-run pool maximum | 1730466600 |
| Held-result end line / R / H / counter interval | 18228 / 0 / 469775425 / [469578817, 469972033] |
| Query-window pool peak prediction / verdict | 1730466600 / supported |
| Whole-run pool peak prediction / verdict | 1730466600 / supported |
| End logical floor / verdict | 448000004 / supported |
| Stronger end-capacity alternative / interval verdict | 469762048 / undecided |
| Sampled peaks: R / whole-process H / H interval | 1409410208 / 2131037193 / [2130840585, 2131233801] |
| Hypothetical factor / charge fraction / decimal bytes | 127/56 / 178995096416/56 / 3196341007.428571 |
| Completed-query charge minus sampled H maximum / percent | 1065303814.428571 / 49.989921% |
| Largest later H−R / excess over primary / larger samples | 1191389033 / 0 / 0 |

## A: 16000000 groups, attempt 2

[Stdout](evidence/string-key/a-g16000000-r2/stdout.log) · [plan/stderr](evidence/string-key/a-g16000000-r2/stderr.log) · [tool status](evidence/string-key/a-g16000000-r2/tool-status.json).

| Check | Observed / predicted |
|---|---|
| Process / selector / analysis / strict reporter exit | 0 / 0 / 0 / 0 |
| Outcome / samples / coverage | correct / 16258 / completed sampled window; not continuous peaks |
| Primary stdout line / elapsed µs | 13555 / 82227848 |
| R / expected R | 939648160 / 939648160 |
| H, whole-process growth | 2131037193 |
| Containers, frozen lower / upper | 2130837520 / 2130837520 |
| X / counter interval | 199673 / [3065, 396281] |
| Full-run verdict | **supported** |
| Witness arithmetic verdict | supported |
| Witness allocator / its error bound / cgroup memory.current | 2451860324 / 131072 / 1305645056 |
| Witness raw allocator minus cgroup | 1146215268 |
| Baseline allocator / pool / error bound | 320823131 / 321056392 / 65536 |
| Sampled query-window raw pool / allocator / cgroup maxima | 1730466600 / 2451860324 / 2404003840 |
| Whole-run pool maximum | 1730466600 |
| Held-result end line / R / H / counter interval | 16258 / 0 / 469775425 / [469578817, 469972033] |
| Query-window pool peak prediction / verdict | 1730466600 / supported |
| Whole-run pool peak prediction / verdict | 1730466600 / supported |
| End logical floor / verdict | 448000004 / supported |
| Stronger end-capacity alternative / interval verdict | 469762048 / undecided |
| Sampled peaks: R / whole-process H / H interval | 1409410208 / 2131037193 / [2130840585, 2131233801] |
| Hypothetical factor / charge fraction / decimal bytes | 127/56 / 178995096416/56 / 3196341007.428571 |
| Completed-query charge minus sampled H maximum / percent | 1065303814.428571 / 49.989921% |
| Largest later H−R / excess over primary / larger samples | 1191389033 / 0 / 0 |

## A: 16000000 groups, attempt 3

[Stdout](evidence/string-key/a-g16000000-r3/stdout.log) · [plan/stderr](evidence/string-key/a-g16000000-r3/stderr.log) · [tool status](evidence/string-key/a-g16000000-r3/tool-status.json).

| Check | Observed / predicted |
|---|---|
| Process / selector / analysis / strict reporter exit | 0 / 0 / 0 / 0 |
| Outcome / samples / coverage | correct / 16202 / completed sampled window; not continuous peaks |
| Primary stdout line / elapsed µs | 13454 / 81530320 |
| R / expected R | 939648160 / 939648160 |
| H, whole-process growth | 2131037193 |
| Containers, frozen lower / upper | 2130837520 / 2130837520 |
| X / counter interval | 199673 / [3065, 396281] |
| Full-run verdict | **supported** |
| Witness arithmetic verdict | supported |
| Witness allocator / its error bound / cgroup memory.current | 2451860324 / 131072 / 1302949888 |
| Witness raw allocator minus cgroup | 1148910436 |
| Baseline allocator / pool / error bound | 320823131 / 321056392 / 65536 |
| Sampled query-window raw pool / allocator / cgroup maxima | 1730466600 / 2451860324 / 2405003264 |
| Whole-run pool maximum | 1730466600 |
| Held-result end line / R / H / counter interval | 16202 / 0 / 469775425 / [469578817, 469972033] |
| Query-window pool peak prediction / verdict | 1730466600 / supported |
| Whole-run pool peak prediction / verdict | 1730466600 / supported |
| End logical floor / verdict | 448000004 / supported |
| Stronger end-capacity alternative / interval verdict | 469762048 / undecided |
| Sampled peaks: R / whole-process H / H interval | 1409410208 / 2131037193 / [2130840585, 2131233801] |
| Hypothetical factor / charge fraction / decimal bytes | 127/56 / 178995096416/56 / 3196341007.428571 |
| Completed-query charge minus sampled H maximum / percent | 1065303814.428571 / 49.989921% |
| Largest later H−R / excess over primary / larger samples | 1191389033 / 0 / 0 |

## B: 1000000 groups, attempt 1

[Stdout](evidence/string-key/b-g1000000-r1/stdout.log) · [plan/stderr](evidence/string-key/b-g1000000-r1/stderr.log) · [tool status](evidence/string-key/b-g1000000-r1/tool-status.json).

| Check | Observed / predicted |
|---|---|
| Process / selector / analysis / strict reporter exit | 0 / 0 / 0 / 0 |
| Outcome / samples / coverage | correct / 2935 / completed sampled window; not continuous peaks |
| Primary stdout line / elapsed µs | 147 / 879408 |
| R / expected R | 75621536 / 75621536 |
| H, whole-process growth | 150277369 |
| Containers, frozen lower / upper | 150077456 / 150077456 |
| X / counter interval | 199913 / [3305, 396521] |
| Full-run verdict | **supported** |
| Witness arithmetic verdict | supported |
| Witness allocator / its error bound / cgroup memory.current | 599099669 / 131072 / 535142400 |
| Witness raw allocator minus cgroup | 63957269 |
| Baseline allocator / pool / error bound | 448822300 / 449055816 / 65536 |
| Sampled query-window raw pool / allocator / cgroup maxima | 554037480 / 599099669 / 601202688 |
| Whole-run pool maximum | 898103820 |
| Held-result end line / R / H / counter interval | 2935 / 0 / 46150976 / [45954368, 46347584] |
| Query-window pool peak prediction / verdict | 554037480 / supported |
| Whole-run pool peak prediction / verdict | 898103820 / supported |
| End logical floor / verdict | 35999968 / supported |
| Stronger end-capacity alternative / interval verdict | 46137344 / undecided |
| Sampled peaks: R / whole-process H / H interval | 104981664 / 150277369 / [150080761, 150473977] |
| Hypothetical factor / charge fraction / decimal bytes | 143/72 / 15012377952/72 / 208505249.333333 |
| Completed-query charge minus sampled H maximum / percent | 58227880.333333 / 38.746939% |
| Largest later H−R / excess over primary / larger samples | 74655833 / 0 / 0 |

## B: 1000000 groups, attempt 2

[Stdout](evidence/string-key/b-g1000000-r2/stdout.log) · [plan/stderr](evidence/string-key/b-g1000000-r2/stderr.log) · [tool status](evidence/string-key/b-g1000000-r2/tool-status.json).

| Check | Observed / predicted |
|---|---|
| Process / selector / analysis / strict reporter exit | 0 / 0 / 0 / 0 |
| Outcome / samples / coverage | correct / 2905 / completed sampled window; not continuous peaks |
| Primary stdout line / elapsed µs | 154 / 908117 |
| R / expected R | 75621536 / 75621536 |
| H, whole-process growth | 150277369 |
| Containers, frozen lower / upper | 150077456 / 150077456 |
| X / counter interval | 199913 / [3305, 396521] |
| Full-run verdict | **supported** |
| Witness arithmetic verdict | supported |
| Witness allocator / its error bound / cgroup memory.current | 599099669 / 131072 / 539598848 |
| Witness raw allocator minus cgroup | 59500821 |
| Baseline allocator / pool / error bound | 448822300 / 449055816 / 65536 |
| Sampled query-window raw pool / allocator / cgroup maxima | 554037480 / 599099669 / 601726976 |
| Whole-run pool maximum | 898103820 |
| Held-result end line / R / H / counter interval | 2905 / 0 / 46150976 / [45954368, 46347584] |
| Query-window pool peak prediction / verdict | 554037480 / supported |
| Whole-run pool peak prediction / verdict | 898103820 / supported |
| End logical floor / verdict | 35999968 / supported |
| Stronger end-capacity alternative / interval verdict | 46137344 / undecided |
| Sampled peaks: R / whole-process H / H interval | 104981664 / 150277369 / [150080761, 150473977] |
| Hypothetical factor / charge fraction / decimal bytes | 143/72 / 15012377952/72 / 208505249.333333 |
| Completed-query charge minus sampled H maximum / percent | 58227880.333333 / 38.746939% |
| Largest later H−R / excess over primary / larger samples | 74655833 / 0 / 0 |

## B: 1000000 groups, attempt 3

[Stdout](evidence/string-key/b-g1000000-r3/stdout.log) · [plan/stderr](evidence/string-key/b-g1000000-r3/stderr.log) · [tool status](evidence/string-key/b-g1000000-r3/tool-status.json).

| Check | Observed / predicted |
|---|---|
| Process / selector / analysis / strict reporter exit | 0 / 0 / 0 / 0 |
| Outcome / samples / coverage | correct / 2907 / completed sampled window; not continuous peaks |
| Primary stdout line / elapsed µs | 151 / 894068 |
| R / expected R | 75621536 / 75621536 |
| H, whole-process growth | 150277369 |
| Containers, frozen lower / upper | 150077456 / 150077456 |
| X / counter interval | 199913 / [3305, 396521] |
| Full-run verdict | **supported** |
| Witness arithmetic verdict | supported |
| Witness allocator / its error bound / cgroup memory.current | 599099669 / 131072 / 538718208 |
| Witness raw allocator minus cgroup | 60381461 |
| Baseline allocator / pool / error bound | 448822300 / 449055816 / 65536 |
| Sampled query-window raw pool / allocator / cgroup maxima | 554037480 / 599099669 / 602419200 |
| Whole-run pool maximum | 898103820 |
| Held-result end line / R / H / counter interval | 2907 / 0 / 46150976 / [45954368, 46347584] |
| Query-window pool peak prediction / verdict | 554037480 / supported |
| Whole-run pool peak prediction / verdict | 898103820 / supported |
| End logical floor / verdict | 35999968 / supported |
| Stronger end-capacity alternative / interval verdict | 46137344 / undecided |
| Sampled peaks: R / whole-process H / H interval | 104981664 / 150277369 / [150080761, 150473977] |
| Hypothetical factor / charge fraction / decimal bytes | 143/72 / 15012377952/72 / 208505249.333333 |
| Completed-query charge minus sampled H maximum / percent | 58227880.333333 / 38.746939% |
| Largest later H−R / excess over primary / larger samples | 74655833 / 0 / 0 |

## B: 2000000 groups, attempt 1

[Stdout](evidence/string-key/b-g2000000-r1/stdout.log) · [plan/stderr](evidence/string-key/b-g2000000-r1/stderr.log) · [tool status](evidence/string-key/b-g2000000-r1/tool-status.json).

| Check | Observed / predicted |
|---|---|
| Process / selector / analysis / strict reporter exit | 0 / 0 / 0 / 0 |
| Outcome / samples / coverage | correct / 4646 / completed sampled window; not continuous peaks |
| Primary stdout line / elapsed µs | 398 / 2411566 |
| R / expected R | 151119008 / 151119008 |
| H, whole-process growth | 300223752 |
| Containers, frozen lower / upper | 300023824 / 300023824 |
| X / counter interval | 199928 / [3320, 396536] |
| Full-run verdict | **supported** |
| Witness arithmetic verdict | supported |
| Witness allocator / its error bound / cgroup memory.current | 749046564 / 131072 / 619667456 |
| Witness raw allocator minus cgroup | 129379108 |
| Baseline allocator / pool / error bound | 448822812 / 449056328 / 65536 |
| Sampled query-window raw pool / allocator / cgroup maxima | 658895592 / 749046564 / 751525888 |
| Whole-run pool maximum | 898104844 |
| Held-result end line / R / H / counter interval | 4646 / 0 / 92288320 / [92091712, 92484928] |
| Query-window pool peak prediction / verdict | 658895592 / supported |
| Whole-run pool peak prediction / verdict | 898104844 / supported |
| End logical floor / verdict | 71999996 / supported |
| Stronger end-capacity alternative / interval verdict | 92274688 / undecided |
| Sampled peaks: R / whole-process H / H interval | 209839264 / 300223752 / [300027144, 300420360] |
| Hypothetical factor / charge fraction / decimal bytes | 143/72 / 30007014752/72 / 416764093.777778 |
| Completed-query charge minus sampled H maximum / percent | 116540341.777778 / 38.817829% |
| Largest later H−R / excess over primary / larger samples | 149104744 / 0 / 0 |

## B: 2000000 groups, attempt 2

[Stdout](evidence/string-key/b-g2000000-r2/stdout.log) · [plan/stderr](evidence/string-key/b-g2000000-r2/stderr.log) · [tool status](evidence/string-key/b-g2000000-r2/tool-status.json).

| Check | Observed / predicted |
|---|---|
| Process / selector / analysis / strict reporter exit | 0 / 0 / 0 / 0 |
| Outcome / samples / coverage | correct / 4725 / completed sampled window; not continuous peaks |
| Primary stdout line / elapsed µs | 421 / 2547591 |
| R / expected R | 151119008 / 151119008 |
| H, whole-process growth | 300223752 |
| Containers, frozen lower / upper | 300023824 / 300023824 |
| X / counter interval | 199928 / [3320, 396536] |
| Full-run verdict | **supported** |
| Witness arithmetic verdict | supported |
| Witness allocator / its error bound / cgroup memory.current | 749046564 / 131072 / 616460288 |
| Witness raw allocator minus cgroup | 132586276 |
| Baseline allocator / pool / error bound | 448822812 / 449056328 / 65536 |
| Sampled query-window raw pool / allocator / cgroup maxima | 658895592 / 749046564 / 752513024 |
| Whole-run pool maximum | 898104844 |
| Held-result end line / R / H / counter interval | 4725 / 0 / 92288320 / [92091712, 92484928] |
| Query-window pool peak prediction / verdict | 658895592 / supported |
| Whole-run pool peak prediction / verdict | 898104844 / supported |
| End logical floor / verdict | 71999996 / supported |
| Stronger end-capacity alternative / interval verdict | 92274688 / undecided |
| Sampled peaks: R / whole-process H / H interval | 209839264 / 300223752 / [300027144, 300420360] |
| Hypothetical factor / charge fraction / decimal bytes | 143/72 / 30007014752/72 / 416764093.777778 |
| Completed-query charge minus sampled H maximum / percent | 116540341.777778 / 38.817829% |
| Largest later H−R / excess over primary / larger samples | 149104744 / 0 / 0 |

## B: 2000000 groups, attempt 3

[Stdout](evidence/string-key/b-g2000000-r3/stdout.log) · [plan/stderr](evidence/string-key/b-g2000000-r3/stderr.log) · [tool status](evidence/string-key/b-g2000000-r3/tool-status.json).

| Check | Observed / predicted |
|---|---|
| Process / selector / analysis / strict reporter exit | 0 / 0 / 0 / 0 |
| Outcome / samples / coverage | correct / 4726 / completed sampled window; not continuous peaks |
| Primary stdout line / elapsed µs | 404 / 2451447 |
| R / expected R | 151119008 / 151119008 |
| H, whole-process growth | 300223752 |
| Containers, frozen lower / upper | 300023824 / 300023824 |
| X / counter interval | 199928 / [3320, 396536] |
| Full-run verdict | **supported** |
| Witness arithmetic verdict | supported |
| Witness allocator / its error bound / cgroup memory.current | 749046564 / 131072 / 616095744 |
| Witness raw allocator minus cgroup | 132950820 |
| Baseline allocator / pool / error bound | 448822812 / 449056328 / 65536 |
| Sampled query-window raw pool / allocator / cgroup maxima | 658895592 / 749046564 / 750870528 |
| Whole-run pool maximum | 898104844 |
| Held-result end line / R / H / counter interval | 4726 / 0 / 92288320 / [92091712, 92484928] |
| Query-window pool peak prediction / verdict | 658895592 / supported |
| Whole-run pool peak prediction / verdict | 898104844 / supported |
| End logical floor / verdict | 71999996 / supported |
| Stronger end-capacity alternative / interval verdict | 92274688 / undecided |
| Sampled peaks: R / whole-process H / H interval | 209839264 / 300223752 / [300027144, 300420360] |
| Hypothetical factor / charge fraction / decimal bytes | 143/72 / 30007014752/72 / 416764093.777778 |
| Completed-query charge minus sampled H maximum / percent | 116540341.777778 / 38.817829% |
| Largest later H−R / excess over primary / larger samples | 149104744 / 0 / 0 |

## B: 8000000 groups, attempt 1

[Stdout](evidence/string-key/b-g8000000-r1/stdout.log) · [plan/stderr](evidence/string-key/b-g8000000-r1/stderr.log) · [tool status](evidence/string-key/b-g8000000-r1/tool-status.json).

| Check | Observed / predicted |
|---|---|
| Process / selector / analysis / strict reporter exit | 0 / 0 / 0 / 0 |
| Outcome / samples / coverage | correct / 12197 / completed sampled window; not continuous peaks |
| Primary stdout line / elapsed µs | 3788 / 23166282 |
| R / expected R | 604103840 / 604103840 |
| H, whole-process growth | 1199901960 |
| Containers, frozen lower / upper | 1199702032 / 1199702032 |
| X / counter interval | 199928 / [3320, 396536] |
| Full-run verdict | **supported** |
| Witness arithmetic verdict | supported |
| Witness allocator / its error bound / cgroup memory.current | 1648724784 / 131072 / 1049862144 |
| Witness raw allocator minus cgroup | 598862640 |
| Baseline allocator / pool / error bound | 448822824 / 449056340 / 65536 |
| Sampled query-window raw pool / allocator / cgroup maxima | 1288041204 / 1648724784 / 1588043776 |
| Whole-run pool maximum | 1288041204 |
| Held-result end line / R / H / counter interval | 12197 / 0 / 369112384 / [368915776, 369308992] |
| Query-window pool peak prediction / verdict | 1288041204 / supported |
| Whole-run pool peak prediction / verdict | 1288041204 / supported |
| End logical floor / verdict | 287999978 / supported |
| Stronger end-capacity alternative / interval verdict | 369098752 / undecided |
| Sampled peaks: R / whole-process H / H interval | 838984864 / 1199901960 / [1199705352, 1200098568] |
| Hypothetical factor / charge fraction / decimal bytes | 143/72 / 119974835552/72 / 1666317160.444444 |
| Completed-query charge minus sampled H maximum / percent | 466415200.444444 / 38.871109% |
| Largest later H−R / excess over primary / larger samples | 595798120 / 0 / 0 |

## B: 8000000 groups, attempt 2

[Stdout](evidence/string-key/b-g8000000-r2/stdout.log) · [plan/stderr](evidence/string-key/b-g8000000-r2/stderr.log) · [tool status](evidence/string-key/b-g8000000-r2/tool-status.json).

| Check | Observed / predicted |
|---|---|
| Process / selector / analysis / strict reporter exit | 0 / 0 / 0 / 0 |
| Outcome / samples / coverage | correct / 12208 / completed sampled window; not continuous peaks |
| Primary stdout line / elapsed µs | 3823 / 23151974 |
| R / expected R | 604103840 / 604103840 |
| H, whole-process growth | 1199901960 |
| Containers, frozen lower / upper | 1199702032 / 1199702032 |
| X / counter interval | 199928 / [3320, 396536] |
| Full-run verdict | **supported** |
| Witness arithmetic verdict | supported |
| Witness allocator / its error bound / cgroup memory.current | 1648724784 / 131072 / 1050132480 |
| Witness raw allocator minus cgroup | 598592304 |
| Baseline allocator / pool / error bound | 448822824 / 449056340 / 65536 |
| Sampled query-window raw pool / allocator / cgroup maxima | 1288041204 / 1648724784 / 1585168384 |
| Whole-run pool maximum | 1288041204 |
| Held-result end line / R / H / counter interval | 12208 / 0 / 369112384 / [368915776, 369308992] |
| Query-window pool peak prediction / verdict | 1288041204 / supported |
| Whole-run pool peak prediction / verdict | 1288041204 / supported |
| End logical floor / verdict | 287999978 / supported |
| Stronger end-capacity alternative / interval verdict | 369098752 / undecided |
| Sampled peaks: R / whole-process H / H interval | 838984864 / 1199901960 / [1199705352, 1200098568] |
| Hypothetical factor / charge fraction / decimal bytes | 143/72 / 119974835552/72 / 1666317160.444444 |
| Completed-query charge minus sampled H maximum / percent | 466415200.444444 / 38.871109% |
| Largest later H−R / excess over primary / larger samples | 595798120 / 0 / 0 |

## B: 8000000 groups, attempt 3

[Stdout](evidence/string-key/b-g8000000-r3/stdout.log) · [plan/stderr](evidence/string-key/b-g8000000-r3/stderr.log) · [tool status](evidence/string-key/b-g8000000-r3/tool-status.json).

| Check | Observed / predicted |
|---|---|
| Process / selector / analysis / strict reporter exit | 0 / 0 / 0 / 0 |
| Outcome / samples / coverage | correct / 12245 / completed sampled window; not continuous peaks |
| Primary stdout line / elapsed µs | 3843 / 23421886 |
| R / expected R | 604103840 / 604103840 |
| H, whole-process growth | 1199901960 |
| Containers, frozen lower / upper | 1199702032 / 1199702032 |
| X / counter interval | 199928 / [3320, 396536] |
| Full-run verdict | **supported** |
| Witness arithmetic verdict | supported |
| Witness allocator / its error bound / cgroup memory.current | 1648724784 / 131072 / 1043460096 |
| Witness raw allocator minus cgroup | 605264688 |
| Baseline allocator / pool / error bound | 448822824 / 449056340 / 65536 |
| Sampled query-window raw pool / allocator / cgroup maxima | 1288041204 / 1648724784 / 1585573888 |
| Whole-run pool maximum | 1288041204 |
| Held-result end line / R / H / counter interval | 12245 / 0 / 369112384 / [368915776, 369308992] |
| Query-window pool peak prediction / verdict | 1288041204 / supported |
| Whole-run pool peak prediction / verdict | 1288041204 / supported |
| End logical floor / verdict | 287999978 / supported |
| Stronger end-capacity alternative / interval verdict | 369098752 / undecided |
| Sampled peaks: R / whole-process H / H interval | 838984864 / 1199901960 / [1199705352, 1200098568] |
| Hypothetical factor / charge fraction / decimal bytes | 143/72 / 119974835552/72 / 1666317160.444444 |
| Completed-query charge minus sampled H maximum / percent | 466415200.444444 / 38.871109% |
| Largest later H−R / excess over primary / larger samples | 595798120 / 0 / 0 |

## B: 16000000 groups, attempt 1

[Stdout](evidence/string-key/b-g16000000-r1/stdout.log) · [plan/stderr](evidence/string-key/b-g16000000-r1/stderr.log) · [tool status](evidence/string-key/b-g16000000-r1/tool-status.json).

| Check | Observed / predicted |
|---|---|
| Process / selector / analysis / strict reporter exit | 2 / 0 / 0 / 0 |
| Outcome / samples / coverage | physical_refusal / 14172 / partial or non-successful window; extrema are not full peaks |
| Primary stdout line / elapsed µs | 13406 / 81200186 |
| R / expected R | 1208083616 / 1208083616 |
| H, whole-process growth | 2399472649 |
| Containers, frozen lower / upper | 2399272976 / 2399272976 |
| X / counter interval | 199673 / [3065, 396281] |
| Full-run verdict | **undecided: no checked successful completion** |
| Witness arithmetic verdict | supported — observed prefix only |
| Witness allocator / its error bound / cgroup memory.current | 2848295748 / 131072 / 1579978752 |
| Witness raw allocator minus cgroup | 1268316996 |
| Baseline allocator / pool / error bound | 448823099 / 449056356 / 65536 |
| Refused/partial-window sampled raw pool / allocator / cgroup maxima | 1657139972 / 2848295748 / 2656600064 |
| Recorder through refusal/termination; not successful-run pool maximum | 1657139972 |
| Cleanup/end; no validated held result line / R / H / counter interval | 14172 / 0 / 3089 / [-193519, 199697] |
| Query-window pool peak prediction / verdict | 2126902020 / undecided: partial |
| Whole-run pool peak prediction / verdict | 2126902020 / undecided: missing or partial |
| End logical floor / verdict | 575999968 / undecided: missing or partial |
| Stronger end-capacity alternative / interval verdict | 738197504 / unknown / partial |
| Prefix maxima, not completed peaks: R / whole-process H / H interval | 1208083616 / 2399472649 / [2399276041, 2399669257] |
| Hypothetical factor / charge fraction / decimal bytes | 143/72 / 172755957088/72 / 2399388292.888889 |
| Prefix-only; not completed-query cost: charge minus sampled H maximum / percent | -84356.111111 / -0.003516% |
| Largest later H−R / excess over primary / larger samples | 1191389033 / 0 / 0 |

## B: 16000000 groups, attempt 2

[Stdout](evidence/string-key/b-g16000000-r2/stdout.log) · [plan/stderr](evidence/string-key/b-g16000000-r2/stderr.log) · [tool status](evidence/string-key/b-g16000000-r2/tool-status.json).

| Check | Observed / predicted |
|---|---|
| Process / selector / analysis / strict reporter exit | 2 / 0 / 0 / 0 |
| Outcome / samples / coverage | physical_refusal / 13694 / partial or non-successful window; extrema are not full peaks |
| Primary stdout line / elapsed µs | 13276 / 80965556 |
| R / expected R | 1208083616 / 1208083616 |
| H, whole-process growth | 2399472649 |
| Containers, frozen lower / upper | 2399272976 / 2399272976 |
| X / counter interval | 199673 / [3065, 396281] |
| Full-run verdict | **undecided: no checked successful completion** |
| Witness arithmetic verdict | supported — observed prefix only |
| Witness allocator / its error bound / cgroup memory.current | 2848295748 / 131072 / 1564053504 |
| Witness raw allocator minus cgroup | 1284242244 |
| Baseline allocator / pool / error bound | 448823099 / 449056356 / 65536 |
| Refused/partial-window sampled raw pool / allocator / cgroup maxima | 1657139972 / 2848295748 / 2656145408 |
| Recorder through refusal/termination; not successful-run pool maximum | 1657139972 |
| Cleanup/end; no validated held result line / R / H / counter interval | 13694 / 0 / 3089 / [-193519, 199697] |
| Query-window pool peak prediction / verdict | 2126902020 / undecided: partial |
| Whole-run pool peak prediction / verdict | 2126902020 / undecided: missing or partial |
| End logical floor / verdict | 575999968 / undecided: missing or partial |
| Stronger end-capacity alternative / interval verdict | 738197504 / unknown / partial |
| Prefix maxima, not completed peaks: R / whole-process H / H interval | 1208083616 / 2399472649 / [2399276041, 2399669257] |
| Hypothetical factor / charge fraction / decimal bytes | 143/72 / 172755957088/72 / 2399388292.888889 |
| Prefix-only; not completed-query cost: charge minus sampled H maximum / percent | -84356.111111 / -0.003516% |
| Largest later H−R / excess over primary / larger samples | 1191389033 / 0 / 0 |

## B: 16000000 groups, attempt 3

[Stdout](evidence/string-key/b-g16000000-r3/stdout.log) · [plan/stderr](evidence/string-key/b-g16000000-r3/stderr.log) · [tool status](evidence/string-key/b-g16000000-r3/tool-status.json).

| Check | Observed / predicted |
|---|---|
| Process / selector / analysis / strict reporter exit | 2 / 0 / 0 / 0 |
| Outcome / samples / coverage | physical_refusal / 13792 / partial or non-successful window; extrema are not full peaks |
| Primary stdout line / elapsed µs | 13398 / 81350911 |
| R / expected R | 1208083616 / 1208083616 |
| H, whole-process growth | 2399472649 |
| Containers, frozen lower / upper | 2399272976 / 2399272976 |
| X / counter interval | 199673 / [3065, 396281] |
| Full-run verdict | **undecided: no checked successful completion** |
| Witness arithmetic verdict | supported — observed prefix only |
| Witness allocator / its error bound / cgroup memory.current | 2848295748 / 131072 / 1568337920 |
| Witness raw allocator minus cgroup | 1279957828 |
| Baseline allocator / pool / error bound | 448823099 / 449056356 / 65536 |
| Refused/partial-window sampled raw pool / allocator / cgroup maxima | 1657139972 / 2848295748 / 2655584256 |
| Recorder through refusal/termination; not successful-run pool maximum | 1657139972 |
| Cleanup/end; no validated held result line / R / H / counter interval | 13792 / 0 / 3089 / [-193519, 199697] |
| Query-window pool peak prediction / verdict | 2126902020 / undecided: partial |
| Whole-run pool peak prediction / verdict | 2126902020 / undecided: missing or partial |
| End logical floor / verdict | 575999968 / undecided: missing or partial |
| Stronger end-capacity alternative / interval verdict | 738197504 / unknown / partial |
| Prefix maxima, not completed peaks: R / whole-process H / H interval | 1208083616 / 2399472649 / [2399276041, 2399669257] |
| Hypothetical factor / charge fraction / decimal bytes | 143/72 / 172755957088/72 / 2399388292.888889 |
| Prefix-only; not completed-query cost: charge minus sampled H maximum / percent | -84356.111111 / -0.003516% |
| Largest later H−R / excess over primary / larger samples | 1191389033 / 0 / 0 |

## What is still unknown

- Samples target five milliseconds. The counter and pool are read sequentially.
  These are sampled maxima, not continuous peaks or simultaneous snapshots.
  Matching R and the container arithmetic is consistent with the chosen
  growth event; the harness does not instrument the table's capacity changes.
- Source does not bound whole-process residual X by 857,782 bytes. That is
  an empirical tolerance from earlier traces. Matching it in these attempts
  does not establish a contractual step, even for this operator.
- The fixed inventory has six dynamic buffer classes. It excludes the listed
  fixed headers, expression arguments, metadata and other process growth.
  The frozen derivation names those exclusions. This is not an exhaustive
  source calculation of whole-process H.
- The exact retained-buffer capacities come from the pinned successful-path
  move/conversion code. Whole-process H cannot isolate those buffers. A
  capacity comparison whose counter interval crosses the prediction remains
  undecided, even when its point estimate is slightly larger.
- Vector reallocations retain their source-derived physical-overlap ranges.
  These ranges are weak, wider than 2% of midpoint. The observations do not
  resolve which physical endpoint occurred. Cgroup charge also includes pages
  and kernel effects outside the requested Rust allocation sizes.
- These keys are at most 32 bytes, non-null, and have a unique fixed prefix.
  No result here covers arbitrary string lengths, null keys, multiple keys,
  collations, other aggregate states, spilling, concurrent queries, other
  architectures or compiler/dependency versions.
- A matching single-stream query does not prove the model's envelope for
  registered consumers. Admission logic, the adapter, sampler, allocator,
  existing Lean files and DataFusion were not changed. No new enforcement
  design was selected. The claim remains experimental cooperative admission,
  not OOM protection.

## Reproduction and evidence boundaries

Each attempt links its raw stdout, stderr/plan and tool exit codes. Its
`analysis.json` applies the frozen checker to the unchanged witness selector.
Its `summary.jsonl` is the existing strict reporter's independent summary.
The combined reporter input is stderr followed by stdout, with no filtering.
Missing evidence is not converted to zero. Kill/refusal/timeout prefixes, if
present, must not be called full peaks.

The frozen source arithmetic can be reproduced without query execution:

```sh
cargo run --locked --offline --manifest-path docs/evidence/string-key/Cargo.toml --bin string-source-arithmetic
```

The checker is `string-key-analysis` in the same manifest. It consumes the
unchanged selector's JSON, stdout, group count, case and stderr. Reanalysis
reads existing data only; it does not execute the workload. The
[validation record](evidence/string-key/validation.txt) lists the read-only
checks and final manifest verification.
