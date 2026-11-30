# Boundary round 1: results

All 38 scheduled attempts completed correctly: two controls and 36 shape runs.
All primary predictions were supported. All largest-query-reservation and held
buffer-capacity checks matched exactly. Every recorded spill count was zero.
There were no refusals, kills, retries, replacements or tuning.

## Provenance and scope

Draft PR #13, branch research/boundary-round-1, starts from PR #12 at
6367810b98b9ad1a0ecfaeb49bf06de02e934493.
Freeze: **7234e1845dd4dbd36b912a58ac52558a53b03517**, pushed before sampling.
Pre-run log: 8c28a53. The twelve entries in
[evidence/boundary-round-1/freeze.sha256](evidence/boundary-round-1/freeze.sha256)
still match. No frozen file was edited.

The [derivation](boundary-round-1-derivation.md) and
[predictions](boundary-round-1-prediction.md) define the source conditions.
The one schedule has a completion marker and records each attempt's process
and checker exit separately. All 38 process exits and checker exits were zero.
Raw stdout, stderr, physical plans and analysis.json are in each linked
attempt directory. No earlier attempt directory was reused.

The engine is DataFusion 55.2.0 with Arrow 59.3.2 and hashbrown 0.17.1.
The lock also contains common-runtime 55.3.0; that is not the operator source
used for these formulas. Native execution used Rust 1.97.1, Linux aarch64,
glibc 2.39 and CountingAllocator<System>. The recorded Linux operator hashes
match the audited sources. No DataFusion source was patched.

Each query had 16M synthetic rows, owned 8192-row input batches, one partition,
Single mode, and output batch target 16M. All actual plans retained one Single
aggregate and no repartition. Only S1 enabled temporary files. No public
ClickBench or derived-from-TPC-H query ran. This is not a public-workload result.

## Primary witnesses: every attempt

R is pool minus the input baseline. H is **whole-process allocator growth**
minus its baseline, not isolated aggregate memory. X is H minus the frozen
named-container prediction. The counter interval uses both reading errors.
For every witness here their sum U was **196608 bytes**. H/R is a nominal
ratio, rounded for display; it is not a precision or safety claim.

The selector remained the first maximum H−R among ordinary samples before
the first sampled pool decrease. Each row links the raw sample and baseline.
In all 38 runs this witness's H also equalled the largest sampled H in the
whole query observation window. Sampling every 5 ms does not prove a continuous
maximum or an atomic pool/allocator snapshot.

| Attempt | Raw line | R bytes | H bytes | X counter interval, bytes | Nominal H/R | Primary verdict |
|---|---:|---:|---:|---|---:|---|
| [control-1000000-r1](evidence/boundary-round-1/control-1000000-r1/analysis.json) | 136 | 31522816 | 70633487 | [116735, 509951] | 2.24071 | supported |
| [control-2000000-r1](evidence/boundary-round-1/control-2000000-r1/analysis.json) | 327 | 62980096 | 140888094 | [116750, 509966] | 2.237026 | supported |
| [s1-1000000-r1](evidence/boundary-round-1/s1-1000000-r1/analysis.json) | 224 | 35192832 | 70662707 | [145955, 539171] | 2.007872 | supported |
| [s1-1000000-r2](evidence/boundary-round-1/s1-1000000-r2/analysis.json) | 234 | 35192832 | 70662707 | [145955, 539171] | 2.007872 | supported |
| [s1-1000000-r3](evidence/boundary-round-1/s1-1000000-r3/analysis.json) | 230 | 35192832 | 70662707 | [145955, 539171] | 2.007872 | supported |
| [s1-2000000-r1](evidence/boundary-round-1/s1-2000000-r1/analysis.json) | 559 | 70320128 | 140917314 | [145970, 539186] | 2.00394 | supported |
| [s1-2000000-r2](evidence/boundary-round-1/s1-2000000-r2/analysis.json) | 547 | 70320128 | 140917314 | [145970, 539186] | 2.00394 | supported |
| [s1-2000000-r3](evidence/boundary-round-1/s1-2000000-r3/analysis.json) | 569 | 70320128 | 140917314 | [145970, 539186] | 2.00394 | supported |
| [s2-1000000-r1](evidence/boundary-round-1/s2-1000000-r1/analysis.json) | 127 | 31522816 | 70633487 | [116735, 509951] | 2.24071 | supported |
| [s2-1000000-r2](evidence/boundary-round-1/s2-1000000-r2/analysis.json) | 130 | 31522816 | 70633487 | [116735, 509951] | 2.24071 | supported |
| [s2-1000000-r3](evidence/boundary-round-1/s2-1000000-r3/analysis.json) | 134 | 31522816 | 70633487 | [116735, 509951] | 2.24071 | supported |
| [s2-2000000-r1](evidence/boundary-round-1/s2-2000000-r1/analysis.json) | 345 | 62980096 | 140888094 | [116750, 509966] | 2.237026 | supported |
| [s2-2000000-r2](evidence/boundary-round-1/s2-2000000-r2/analysis.json) | 328 | 62980096 | 140888094 | [116750, 509966] | 2.237026 | supported |
| [s2-2000000-r3](evidence/boundary-round-1/s2-2000000-r3/analysis.json) | 354 | 62980096 | 140888094 | [116750, 509966] | 2.237026 | supported |
| [s3-1000000-r1](evidence/boundary-round-1/s3-1000000-r1/analysis.json) | 132 | 27328512 | 66439245 | [116797, 510013] | 2.431133 | supported |
| [s3-1000000-r2](evidence/boundary-round-1/s3-1000000-r2/analysis.json) | 128 | 27328512 | 66439233 | [116785, 510001] | 2.431132 | supported |
| [s3-1000000-r3](evidence/boundary-round-1/s3-1000000-r3/analysis.json) | 128 | 27328512 | 66439233 | [116785, 510001] | 2.431132 | supported |
| [s3-2000000-r1](evidence/boundary-round-1/s3-2000000-r1/analysis.json) | 346 | 54591488 | 132499486 | [116750, 509966] | 2.427109 | supported |
| [s3-2000000-r2](evidence/boundary-round-1/s3-2000000-r2/analysis.json) | 331 | 54591488 | 132499486 | [116750, 509966] | 2.427109 | supported |
| [s3-2000000-r3](evidence/boundary-round-1/s3-2000000-r3/analysis.json) | 337 | 54591488 | 132499486 | [116750, 509966] | 2.427109 | supported |
| [s4-1000000-r1](evidence/boundary-round-1/s4-1000000-r1/analysis.json) | 172 | 39976768 | 79178498 | [142066, 535282] | 1.980613 | supported |
| [s4-1000000-r2](evidence/boundary-round-1/s4-1000000-r2/analysis.json) | 174 | 39976768 | 79178498 | [142066, 535282] | 1.980613 | supported |
| [s4-1000000-r3](evidence/boundary-round-1/s4-1000000-r3/analysis.json) | 173 | 39976768 | 79178498 | [142066, 535282] | 1.980613 | supported |
| [s4-2000000-r1](evidence/boundary-round-1/s4-2000000-r1/analysis.json) | 372 | 79822656 | 157821713 | [142081, 535297] | 1.977154 | supported |
| [s4-2000000-r2](evidence/boundary-round-1/s4-2000000-r2/analysis.json) | 367 | 79822656 | 157821713 | [142081, 535297] | 1.977154 | supported |
| [s4-2000000-r3](evidence/boundary-round-1/s4-2000000-r3/analysis.json) | 381 | 79822656 | 157821713 | [142081, 535297] | 1.977154 | supported |
| [s5-1000000-r1](evidence/boundary-round-1/s5-1000000-r1/analysis.json) | 161 | 48300080 | 87436624 | [142656, 535872] | 1.810279 | supported |
| [s5-1000000-r2](evidence/boundary-round-1/s5-1000000-r2/analysis.json) | 134 | 48300080 | 87436624 | [142656, 535872] | 1.810279 | supported |
| [s5-1000000-r3](evidence/boundary-round-1/s5-1000000-r3/analysis.json) | 139 | 48300080 | 87436624 | [142656, 535872] | 1.810279 | supported |
| [s5-2000000-r1](evidence/boundary-round-1/s5-2000000-r1/analysis.json) | 457 | 96534576 | 174468447 | [142671, 535887] | 1.807316 | supported |
| [s5-2000000-r2](evidence/boundary-round-1/s5-2000000-r2/analysis.json) | 447 | 96534576 | 174468447 | [142671, 535887] | 1.807316 | supported |
| [s5-2000000-r3](evidence/boundary-round-1/s5-2000000-r3/analysis.json) | 446 | 96534576 | 174468447 | [142671, 535887] | 1.807316 | supported |
| [s6-1000000-r1](evidence/boundary-round-1/s6-1000000-r1/analysis.json) | 188 | 60948336 | 100252978 | [245026, 638242] | 1.644885 | supported |
| [s6-1000000-r2](evidence/boundary-round-1/s6-1000000-r2/analysis.json) | 256 | 60948336 | 100252978 | [245026, 638242] | 1.644885 | supported |
| [s6-1000000-r3](evidence/boundary-round-1/s6-1000000-r3/analysis.json) | 203 | 60948336 | 100252978 | [245026, 638242] | 1.644885 | supported |
| [s6-2000000-r1](evidence/boundary-round-1/s6-2000000-r1/analysis.json) | 497 | 121765744 | 199867762 | [245090, 638306] | 1.641412 | supported |
| [s6-2000000-r2](evidence/boundary-round-1/s6-2000000-r2/analysis.json) | 512 | 121765744 | 199867762 | [245090, 638306] | 1.641412 | supported |
| [s6-2000000-r3](evidence/boundary-round-1/s6-2000000-r3/analysis.json) | 500 | 121765744 | 199867762 | [245090, 638306] | 1.641412 | supported |

The measured residual point estimates range from 313343 to 441698 bytes.
They are not approximately the old 200000-byte point in these growth samples.
No old point estimate was a prediction. Every interval is wholly inside the
unchanged measured tolerance [0,857782]. No source bound for X follows.

## Reservation peaks, sampling and handoff: every attempt

All entries are bytes. Peak query R is the aggregate reservation, excluding
the input baseline. Full pool peak includes original/copy input construction,
before the sampler baseline, and is read from the complete pool-effect stream.
It is often dominated by setup rather than by aggregation.

Sampled H, pool-effect H and cgroup maxima cover the recorded query window.
The H columns are nominal counter readings above the allocator baseline.
The cgroup column is absolute memory.current, not baseline-subtracted.
Counter bounds remain in the raw evidence; these are not continuous or
whole-process-lifetime peaks. The earlier input-construction cgroup peak was
not sampled by this diagnostic.

All peak query R and direct held-buffer values below match the frozen values.
At every result-held marker, pool equals P0: query R is zero while these result
buffers remain alive. H at that marker includes other process objects too.
This observes handoff; it does not attribute every byte of H to the result.

| Attempt | Peak query R | Full pool peak | Max sampled H | Max pool-effect H | Max sampled cgroup | Held result buffers | H with result held |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| control-1000000-r1 | 46202880 | 258097152 | 70633487 | 52741167 | 207450112 | 16777216 | 16913031 |
| control-2000000-r1 | 92340224 | 258097152 | 140888094 | 105169982 | 284528640 | 33554432 | 33690247 |
| s1-1000000-r1 | 50202880 | 258097152 | 70662707 | 52755023 | 207863808 | 16777216 | 16913031 |
| s1-1000000-r2 | 50202880 | 258097152 | 70662707 | 52755023 | 207724544 | 16777216 | 16913031 |
| s1-1000000-r3 | 50202880 | 258097152 | 70662707 | 52755023 | 209539072 | 16777216 | 16913031 |
| s1-2000000-r1 | 100340224 | 258097152 | 140917314 | 105183838 | 283934720 | 33554432 | 33690247 |
| s1-2000000-r2 | 100340224 | 258097152 | 140917314 | 105183838 | 284749824 | 33554432 | 33690247 |
| s1-2000000-r3 | 100340224 | 258097152 | 140917314 | 105183838 | 283934720 | 33554432 | 33690247 |
| s2-1000000-r1 | 46202880 | 262222272 | 70633487 | 52741167 | 213254144 | 16902272 | 17038143 |
| s2-1000000-r2 | 46202880 | 262222272 | 70633487 | 52741167 | 213889024 | 16902272 | 17038143 |
| s2-1000000-r3 | 46202880 | 262222272 | 70633487 | 52741167 | 213688320 | 16902272 | 17038143 |
| s2-2000000-r1 | 92340224 | 262222272 | 140888094 | 105169982 | 284327936 | 33804480 | 33940351 |
| s2-2000000-r2 | 92340224 | 262222272 | 140888094 | 105169982 | 284561408 | 33804480 | 33940351 |
| s2-2000000-r3 | 92340224 | 262222272 | 140888094 | 105169982 | 283770880 | 33804480 | 33940351 |
| s3-1000000-r1 | 42008576 | 130097152 | 66439245 | 48546925 | 143314944 | 12582912 | 12718727 |
| s3-1000000-r2 | 42008576 | 130097152 | 66439233 | 48546913 | 143142912 | 12582912 | 12718727 |
| s3-1000000-r3 | 42008576 | 130097152 | 66439233 | 48546913 | 143880192 | 12582912 | 12718727 |
| s3-2000000-r1 | 83951616 | 149000192 | 132499486 | 96781374 | 205991936 | 25165824 | 25301639 |
| s3-2000000-r2 | 83951616 | 149000192 | 132499486 | 96781374 | 205692928 | 25165824 | 25301639 |
| s3-2000000-r3 | 83951616 | 149000192 | 132499486 | 96781374 | 205955072 | 25165824 | 25301639 |
| s4-1000000-r1 | 54656832 | 514097152 | 79178498 | 61286105 | 347824128 | 25165824 | 25294871 |
| s4-1000000-r2 | 54656832 | 514097152 | 79178498 | 61286105 | 347820032 | 25165824 | 25294871 |
| s4-1000000-r3 | 54656832 | 514097152 | 79178498 | 61286105 | 348733440 | 25165824 | 25294871 |
| s4-2000000-r1 | 109182784 | 514097152 | 157821713 | 122103577 | 431988736 | 50331648 | 50460695 |
| s4-2000000-r2 | 109182784 | 514097152 | 157821713 | 122103577 | 431480832 | 50331648 | 50460695 |
| s4-2000000-r3 | 109182784 | 514097152 | 157821713 | 122103577 | 431747072 | 50331648 | 50460695 |
| s5-1000000-r1 | 62980144 | 514097152 | 87436624 | 69544183 | 362479616 | 25165824 | 25295816 |
| s5-1000000-r2 | 62980144 | 514097152 | 87436624 | 69544232 | 362446848 | 25165824 | 25295816 |
| s5-1000000-r3 | 62980144 | 514097152 | 87436624 | 69544232 | 362549248 | 25165824 | 25295816 |
| s5-2000000-r1 | 125894704 | 514097152 | 174468447 | 138750263 | 447971328 | 50331648 | 50461640 |
| s5-2000000-r2 | 125894704 | 514097152 | 174468447 | 138750263 | 450232320 | 50331648 | 50461640 |
| s5-2000000-r3 | 125894704 | 514097152 | 174468447 | 138750263 | 448831488 | 50331648 | 50461640 |
| s6-1000000-r1 | 75628400 | 642097152 | 100252978 | 82360498 | 438210560 | 37748736 | 37948860 |
| s6-1000000-r2 | 75628400 | 642097152 | 100252978 | 82360498 | 435326976 | 37748736 | 37948860 |
| s6-1000000-r3 | 75628400 | 642097152 | 100252978 | 82360498 | 437993472 | 37748736 | 37948860 |
| s6-2000000-r1 | 151125872 | 642097152 | 199867762 | 164149490 | 535109632 | 75497472 | 75697596 |
| s6-2000000-r2 | 151125872 | 642097152 | 199867762 | 164149490 | 535040000 | 75497472 | 75697596 |
| s6-2000000-r3 | 151125872 | 642097152 | 199867762 | 164149490 | 535883776 | 75497472 | 75697596 |

The sampler again sees more than the pool callbacks: growth happens between
reservation updates. Pool-effect readings expose nonzero frees as shrink,
cannot observe zero-byte free, and cannot identify the caller code path.
Completion attribution comes from the fixture. Unregistration does not prove
that result memory has disappeared.

## What the evidence supports

Each single change matched its conditional source arithmetic in six runs.
S1's extra reservation is the source's spill-context allowance; the six zero
spill counts keep those runs inside the step. S2's actual null group preserves
the tested growth-point arithmetic and adds the predicted output bitmap.
Nullable declaration without null data received a tiny correctness/path check
only, not a new large measurement.

Int32 changes key-buffer width, not table-entry width. The two-key case selects
a different implementation with additional scratch buffers and a different
reported-table counter. AVG reports two vector headers as well as its two
state buffers. Its output retains one state allocation, as predicted.
These mechanism statements are read from the pinned source index in the
derivation; the byte comparisons above are observations.

S6 matched its branch-formula substitution at both sizes, three times each.
The combined result is consistent with adding the inventoried buffer terms
after choosing the correct implementation. It does not establish a universal
formula independent of key storage, hashing, capacity history or accumulator
implementation. No new datasheet or admission profile is enabled.

The event ratio is containers/R at the witness. A different, cross-moment
ratio is containers/peak-query-R. Both operands for that ratio are in the
frozen table; it must not be confused with a same-state accounting bound.

## Validation

Before sampling, eight tiny Linux correctness/event-visibility checks passed.
Five diagnostic/support tests and four checker tests passed. Deliberately
removing count validation and reversing the primary R comparison each caused
a targeted test failure. Byte-for-byte restoration and a passing rerun are
recorded under preflight. The new examples passed Clippy with warnings denied.

Gate run 50eca430f2faa8e0fc6411ffb8bd4aa247ca78701728e5c0cbfb93d40ba42f31
passed all 16 repository tasks and verified against the exact freeze commit.
No gate memory figure is used as boundary evidence. The final documentation
head receives its own gate verification. Existing gate warnings are not hidden.

No prediction was contradicted, so no contradiction post-mortem is needed.
The source edge for multi-key collision state remains recorded in the frozen
derivation. It is not erased by successful runs.

## Reading interrupted traces

The frozen checker is preserved for historical reproduction. Use
`cargo run --example boundary_round1_check_v2 -- DIR SHAPE GROUPS` for
offline analysis of the round-1 format. A recorded refusal now makes the trace
partial and prevents control success even if the process later exits zero.
After a failed process, the reader reports a final unterminated JSON record
as a truncated tail and uses only complete preceding records. Malformed
complete records and malformed records from a successful process are still
errors. The corrected checker does not run queries or modify the trace.
The frozen schedule is closed; neither issue occurred in its 38 attempts.

## What is still unknown

- Collision freedom is a stated S4/S6 condition, not proved or directly observed.
  Full-hash collisions can add unreported lists and scratch allocations.
- The named-container inventory is not a complete process inventory. Planner,
  expression, metadata, measurement and runtime allocations are not isolated.
  The residual tolerance remains measured, not contractual.
- Unobserved short events, allocator retention and physical page charging are
  not bounded by the reported arithmetic. No OOM-protection claim is made.
- Results cover these two group counts, insertion order, batch size, platform,
  versions and built-in accumulators. Other capacities, data patterns, null
  patterns and accumulator implementations remain unverified.
- Partial/Final modes, multiple partitions, actual spills, strings, filters,
  non-grouped aggregation, top-k, joins and sorts were not tested here.
- The existing four datasheets do not automatically extend to these cases.
  Public-workload coverage and production admission remain unchanged.
