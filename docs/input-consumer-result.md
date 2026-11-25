# Separate input consumer: frozen comparison results

PR #11, branch experimental-input-consumer. Source start:
a813df4fff3fcbd1a30840e1b6e1995cc86e87cc. Implementation acac35e; gate input
declarations d78781b. This is an isolated, unpublished experiment.
Present admission, pressure adapter, host, first experimental package and
existing Lean files are unchanged. Nothing in this continuation was merged,
published or deployed. No protection claim is made.

## Freeze, execution and validation

[Derivation](input-consumer-derivation.md), [predictions](input-consumer-prediction.md),
checker, schedule and source hashes were committed and pushed at
8938270376a81b81af380d308f8ff75ffd4c6593 before the first sampled run.
The remote head was confirmed before execution. The 22-file manifest is
[evidence/input-consumer/preparation/frozen-sha256.txt](evidence/input-consumer/preparation/frozen-sha256.txt).
Its SHA-256 is 802976a94e21440b9a1c9d8371762dd50caa5ca3c1bd44618ac40251c956609d.
All entries still match. The nine original Stage 5 and 13 Stage 1 frozen entries
also match. Frozen documents, code and checker were not revised after observing
results.

The schedule ran once in its frozen order: three present-guard controls, then
three attempts per variant for five cases. Every attempt has its own stdout,
stderr, process exit, checker exit and analysis file. No attempt was retried,
replaced or tuned. Native binaries were rebuilt before the freeze.
Linux aarch64, DataFusion 55.2.0, Arrow 59.3.2, System allocator through Savu's
CountingAllocator, 4 GiB cgroup, zero swap, 3 GiB inner pool, 64 MiB margin,
300-second timeout. Ledger limits are 4 GiB, except the explicit 3 GiB case.
Input has 16M rows in owned 8192-row batches. One partition, no temporary files.
The governor-aware capacity arithmetic is in the frozen prediction.

Preparation checks passed: 22 library tests, three checker tests and 12
compile-fail tests, on both the development host and native Linux.
Tiny fixtures tested all four supported shapes without sampling.
Checks cover two registrations, racing requests, rounding, retained peaks,
unchanged first-rule decisions, identity, refused inner grants and opaque
input/result ownership. Deliberate faults and restored passes are committed
under preparation/faults*. Two early fault-runner invocations stopped on a
second cleanup panic rather than the expected test-summary text. Their real
assertion failures and abort logs are preserved. No measured attempt was
repeated. The exact d78781b gate passed all 15 tasks and verified 265 inputs;
its run was 30d4f1f5e680948ebdfd50f7c1dfbf5460e79e64e49c2d0ea8ca1b745cd386be.

One procedural shortcoming remains on record: the metadata inventory was
extended during implementation preparation, not completed entirely before
coding. It was finished to the disclosed, parameterized scope before the
freeze. Compiler-layout terms and full runtime metadata were not silently
assigned zero or promoted to contractual bounds.

## Reading the results

A **charge** is the ledger amount reserved for a consumer. A **retained grant
peak** is the largest granted reservation kept until that consumer retires.
It is not a measured physical-memory peak. Unified charges input and aggregate
together. Split charges input as Pinput+196608 and aggregate/query as
ceil(n*Pquery/d)+2097152. The two fixed parts are measured candidates.
They are separate from the margin.

H is allocator counter minus baseline counter. It includes **whole-process
growth**, not only aggregate state. Experimental baselines are taken after
runtime, governor and sampler setup, before registration and input construction.
Their recorded allocator baseline is zero with error bound 131072 bytes.
Zero is a counter reading, not evidence that the process holds nothing.
Controls instead have a post-input baseline; their H is not directly comparable.

Each table gives the largest pool-effect allocator reading and the largest
ordinary 5 ms sample separately. Pool effects include registration, grants,
refusals, shrinks, unregistration and explicit ledger retirement.
The callback cannot identify shrink/free/resize/drop callers.
A zero-byte free is **not observable**. Allocator and cgroup reads are not
atomic together. The run design supplies completion, refusal/error or
cancellation attribution. DataFusion contains no new instrumentation.

Counters are approximate. Each H interval uses the sum of baseline and reading
bounds. Experimental maximum and retirement readings have a combined bound of
262144 bytes. Retirement was frozen to H in [-2097152,+2097152]; the complete
counter interval must fit. Post-retirement background is not compared with a
removed charge. Caller-supplied sink allocations are outside the lease.

A refused or cancelled run is a **partial prefix**. Its largest recorded value
is not a completed-query peak. A charge/prefix comparison never establishes
that the query would have completed. Reported percentages are
100*(largest charge/largest ordinary sampled H - 1), per run, without averaging.
Even a completed run supplies sampled extrema, not a continuous true peak.

## Prediction verdicts

All three controls matched the known reservation sequence, including R=31522816.
The 30 experimental attempts produced 15 completions, nine expected refusals
and six triggered cancellations. All frozen checker exits were zero.
No nominal live reading exceeded its total charge. All 45 retirement intervals
fit the frozen window. The separate input interval qualification below remains
important; a checker pass is not a proof of the real-memory hypothesis.

| Prediction | Verdict and evidence |
|---|---|
| a: varying strings, 4 GiB | Supported in each attempt. Unified completes at charge 4226360887; split refuses 469762048 at attained charge 3299786953. |
| b: varying strings, 3 GiB ledger | Revised prediction supported in each attempt. Both refuse 268435456. Unified attained charge 2760218622; split 2766644312. |
| c: capacity boundary | Supported in all 12 attempts. Unified charge stays 578514125. Split query charge rises 105283584 to 142752700, a difference of 37469116. Total split charges are 363577344 and 401046460. Result buffer capacities are 16777216 and 33554432. |
| d: cancellation | Supported in all six attempts at aggregate reservation 369164288. Unified charge 1114772549; split input 258293760 plus query 826564062 = 1084857822. Charges survive unregistration and the cancelled clone. |
| e: input-only coverage | Nominal-reading prediction supported in all 15 split attempts. Coverage including counter uncertainty is undecided in all 15; see the post hoc qualification below. Unified has no separate input account, so this check is not applicable there. |
| f: retirement | Supported at all 45 readings. H ranges from 110043 to 131866, each with summed counter bound 262144. Input retires before query in every split run. |

The original requested first-refuses/second-admits separation remains a negative
source result. The user changed prediction b, not the rule. At the full varying
path, split would require charge 4232786576 plus margin, exceeding 4 GiB by
4928144. The measured split refusals do not demonstrate physical completion.
The hypothetical full ledger is 6425689 bytes larger than unified. This is the
consequence of retaining both input construction grants, not an optimization.

## Per-run tables, in frozen order

All bytes below are integers. “Excess” is signed H minus the charge in the same
reading, not a difference of independent maxima. “Upper excess” also adds both
counter error bounds. The maximum charge used in the cost ratio excludes margin.
The raw links include the frozen checker's complete input and output.

### control-r1

[Raw trace](evidence/input-consumer/control-r1/stdout.log) · [Analysis](evidence/input-consumer/control-r1/analysis.json) · [Stderr](evidence/input-consumer/control-r1/stderr.log)

| Quantity | Observed value |
|---|---|
| Outcome / process exit / checker exit | Correct completion / 0 / 0 |
| Release path | Completion; present guard, not either experimental ledger |
| Baseline allocator / pool / cgroup | 129,353,411 / 129,048,576 / 133,033,984 |
| Reservation control | Exact sequence matched; R=31,522,816 observed before growth |
| Largest pool-effect allocator / H | 181,979,361 / 52,625,950; sequence 20, 1,139,957 µs |
| At that pool effect | Pool 175,251,456; kernel count not recorded at this callback |
| Largest ordinary sample allocator / H | 199,871,681 / 70,518,270; 721,087 µs |
| At that ordinary sample | Pool 160,571,392; cgroup 208,113,664 |
| H counter bound at both maxima | 196,608 |
| Result capacity | 16,777,216; supported |
| Experimental charge / charge-to-H | Not applicable; present guard control |
| Verdict | Supported control |

### control-r2

[Raw trace](evidence/input-consumer/control-r2/stdout.log) · [Analysis](evidence/input-consumer/control-r2/analysis.json) · [Stderr](evidence/input-consumer/control-r2/stderr.log)

| Quantity | Observed value |
|---|---|
| Outcome / process exit / checker exit | Correct completion / 0 / 0 |
| Release path | Completion; present guard, not either experimental ledger |
| Baseline allocator / pool / cgroup | 129,353,411 / 129,048,576 / 133,206,016 |
| Reservation control | Exact sequence matched; R=31,522,816 observed before growth |
| Largest pool-effect allocator / H | 181,979,361 / 52,625,950; sequence 20, 920,757 µs |
| At that pool effect | Pool 175,251,456; kernel count not recorded at this callback |
| Largest ordinary sample allocator / H | 199,871,681 / 70,518,270; 699,635 µs |
| At that ordinary sample | Pool 160,571,392; cgroup 209,870,848 |
| H counter bound at both maxima | 196,608 |
| Result capacity | 16,777,216; supported |
| Experimental charge / charge-to-H | Not applicable; present guard control |
| Verdict | Supported control |

### control-r3

[Raw trace](evidence/input-consumer/control-r3/stdout.log) · [Analysis](evidence/input-consumer/control-r3/analysis.json) · [Stderr](evidence/input-consumer/control-r3/stderr.log)

| Quantity | Observed value |
|---|---|
| Outcome / process exit / checker exit | Correct completion / 0 / 0 |
| Release path | Completion; present guard, not either experimental ledger |
| Baseline allocator / pool / cgroup | 129,353,411 / 129,048,576 / 133,357,568 |
| Reservation control | Exact sequence matched; R=31,522,816 observed before growth |
| Largest pool-effect allocator / H | 181,979,361 / 52,625,950; sequence 20, 893,183 µs |
| At that pool effect | Pool 175,251,456; kernel count not recorded at this callback |
| Largest ordinary sample allocator / H | 199,871,681 / 70,518,270; 703,276 µs |
| At that ordinary sample | Pool 160,571,392; cgroup 209,231,872 |
| H counter bound at both maxima | 196,608 |
| Result capacity | 16,777,216; supported |
| Experimental charge / charge-to-H | Not applicable; present guard control |
| Verdict | Supported control |

### varying-4g-unified-r1

[Raw trace](evidence/input-consumer/varying-4g-unified-r1/stdout.log) · [Analysis](evidence/input-consumer/varying-4g-unified-r1/analysis.json) · [Stderr](evidence/input-consumer/varying-4g-unified-r1/stderr.log)

| Quantity | Observed value |
|---|---|
| Outcome / process exit / checker exit | correct / 0 / 0 |
| Coverage / release path | Completed query; sampled extrema only; completion |
| Baseline allocator / bound / cgroup | 0 / ±131,072 / 3,989,504; pool 0 |
| Input retained grant / charge | Not a separate account; recorded fields are 0, input belongs to query |
| Query retained grant / charge | 2,126,902,020 / 4,226,360,887 (includes input) |
| Largest attained ledger / plus margin | 4,226,360,887 / 4,293,469,751 |
| Ledger limit / remaining room | 4,294,967,296 / 1,497,545 |
| Largest recorded pool reservation | 2,126,902,020 |
| Largest pool-effect allocator / H | 2,294,594,178 / 2,294,594,178; sequence 12341, TryGrow, 85,849,620 µs |
| At that pool effect | Pool 2,126,902,020; charge 4,226,360,887; cgroup 2,102,005,760 |
| Largest ordinary sample allocator / H | 2,848,308,834 / 2,848,308,834; sequence 12012, 83,620,866 µs |
| At that sample | Pool 1,657,139,972; charge 3,293,361,264; cgroup 1,549,176,832 |
| H counter bounds at those maxima | Pool effect ±262,144; sample ±262,144 |
| Largest recorded cgroup count | 2,655,948,800 |
| Charge against ordinary sampled H | 4,226,360,887 / 2,848,308,834 = 1.483814×; 48.3814% above |
| Worst nominal live total excess | -2,097,152; no above-charge reading |
| First refusal | None |
| Result rows / held buffer capacity | 16,000,000 / 738,197,504 |
| Charges at every unregistration | input #0 @586: input 0, query 1,785,833,273, H 448,622,089<br>query #2 @14327: input 0, query 4,226,360,887, H 1,187,047,066<br>input #1 @14332: input 0, query 4,226,360,887, H 738,546,115 |
| Charge retained by handle clone | OriginalHandleDroppedCloneHeld @15310: input 0, query 4,226,360,887, live=true |
| query retirement @15314 | Allocator 110,043; H 110,043 ±262,144; charge before 4,226,360,887; supported |
| Frozen checker verdict | supported |

### varying-4g-unified-r2

[Raw trace](evidence/input-consumer/varying-4g-unified-r2/stdout.log) · [Analysis](evidence/input-consumer/varying-4g-unified-r2/analysis.json) · [Stderr](evidence/input-consumer/varying-4g-unified-r2/stderr.log)

| Quantity | Observed value |
|---|---|
| Outcome / process exit / checker exit | correct / 0 / 0 |
| Coverage / release path | Completed query; sampled extrema only; completion |
| Baseline allocator / bound / cgroup | 0 / ±131,072 / 4,153,344; pool 0 |
| Input retained grant / charge | Not a separate account; recorded fields are 0, input belongs to query |
| Query retained grant / charge | 2,126,902,020 / 4,226,360,887 (includes input) |
| Largest attained ledger / plus margin | 4,226,360,887 / 4,293,469,751 |
| Ledger limit / remaining room | 4,294,967,296 / 1,497,545 |
| Largest recorded pool reservation | 2,126,902,020 |
| Largest pool-effect allocator / H | 2,294,594,178 / 2,294,594,178; sequence 12379, TryGrow, 85,928,132 µs |
| At that pool effect | Pool 2,126,902,020; charge 4,226,360,887; cgroup 2,102,435,840 |
| Largest ordinary sample allocator / H | 2,848,308,834 / 2,848,308,834; sequence 12091, 83,950,555 µs |
| At that sample | Pool 1,657,139,972; charge 3,293,361,264; cgroup 1,548,177,408 |
| H counter bounds at those maxima | Pool effect ±262,144; sample ±262,144 |
| Largest recorded cgroup count | 2,655,236,096 |
| Charge against ordinary sampled H | 4,226,360,887 / 2,848,308,834 = 1.483814×; 48.3814% above |
| Worst nominal live total excess | -2,097,152; no above-charge reading |
| First refusal | None |
| Result rows / held buffer capacity | 16,000,000 / 738,197,504 |
| Charges at every unregistration | input #0 @567: input 0, query 1,785,833,273, H 448,622,089<br>query #2 @14366: input 0, query 4,226,360,887, H 1,187,047,066<br>input #1 @14371: input 0, query 4,226,360,887, H 738,546,115 |
| Charge retained by handle clone | OriginalHandleDroppedCloneHeld @15416: input 0, query 4,226,360,887, live=true |
| query retirement @15420 | Allocator 110,043; H 110,043 ±262,144; charge before 4,226,360,887; supported |
| Frozen checker verdict | supported |

### varying-4g-unified-r3

[Raw trace](evidence/input-consumer/varying-4g-unified-r3/stdout.log) · [Analysis](evidence/input-consumer/varying-4g-unified-r3/analysis.json) · [Stderr](evidence/input-consumer/varying-4g-unified-r3/stderr.log)

| Quantity | Observed value |
|---|---|
| Outcome / process exit / checker exit | correct / 0 / 0 |
| Coverage / release path | Completed query; sampled extrema only; completion |
| Baseline allocator / bound / cgroup | 0 / ±131,072 / 3,997,696; pool 0 |
| Input retained grant / charge | Not a separate account; recorded fields are 0, input belongs to query |
| Query retained grant / charge | 2,126,902,020 / 4,226,360,887 (includes input) |
| Largest attained ledger / plus margin | 4,226,360,887 / 4,293,469,751 |
| Ledger limit / remaining room | 4,294,967,296 / 1,497,545 |
| Largest recorded pool reservation | 2,126,902,020 |
| Largest pool-effect allocator / H | 2,294,594,178 / 2,294,594,178; sequence 12474, TryGrow, 86,168,725 µs |
| At that pool effect | Pool 2,126,902,020; charge 4,226,360,887; cgroup 2,102,276,096 |
| Largest ordinary sample allocator / H | 2,848,308,834 / 2,848,308,834; sequence 12209, 84,293,108 µs |
| At that sample | Pool 1,657,139,972; charge 3,293,361,264; cgroup 1,580,904,448 |
| H counter bounds at those maxima | Pool effect ±262,144; sample ±262,144 |
| Largest recorded cgroup count | 2,656,743,424 |
| Charge against ordinary sampled H | 4,226,360,887 / 2,848,308,834 = 1.483814×; 48.3814% above |
| Worst nominal live total excess | -2,097,152; no above-charge reading |
| First refusal | None |
| Result rows / held buffer capacity | 16,000,000 / 738,197,504 |
| Charges at every unregistration | input #0 @608: input 0, query 1,785,833,273, H 448,622,089<br>query #2 @14316: input 0, query 4,226,360,887, H 1,187,047,066<br>input #1 @14320: input 0, query 4,226,360,887, H 738,546,115 |
| Charge retained by handle clone | OriginalHandleDroppedCloneHeld @15246: input 0, query 4,226,360,887, live=true |
| query retirement @15249 | Allocator 110,043; H 110,043 ±262,144; charge before 4,226,360,887; supported |
| Frozen checker verdict | supported |

### varying-4g-split-r1

[Raw trace](evidence/input-consumer/varying-4g-split-r1/stdout.log) · [Analysis](evidence/input-consumer/varying-4g-split-r1/analysis.json) · [Stderr](evidence/input-consumer/varying-4g-split-r1/stderr.log)

| Quantity | Observed value |
|---|---|
| Outcome / process exit / checker exit | cooperative_refusal / 2 / 0 |
| Coverage / release path | Partial prefix; no completed-query peak; refusal/error |
| Baseline allocator / bound / cgroup | 0 / ±131,072 / 4,263,936; pool 0 |
| Input retained grant / charge | 898,104,900 / 898,301,508 |
| Query retained grant / charge | 1,208,083,616 / 2,401,485,445 |
| Largest attained ledger / plus margin | 3,299,786,953 / 3,366,895,817 |
| Ledger limit / remaining room | 4,294,967,296 / 928,071,479 |
| Largest recorded pool reservation | 1,657,139,972 |
| Largest pool-effect allocator / H | 2,294,594,170 / 2,294,594,170; sequence 13086, Refused, 86,793,046 µs |
| At that pool effect | Pool 1,657,139,972; charge 3,299,786,953; cgroup 2,102,640,640 |
| Largest ordinary sample allocator / H | 2,848,308,826 / 2,848,308,826; sequence 12728, 84,373,830 µs |
| At that sample | Pool 1,657,139,972; charge 3,299,786,953; cgroup 1,563,066,368 |
| H counter bounds at those maxima | Pool effect ±262,144; sample ±262,144 |
| Largest recorded cgroup count | 2,656,911,360 (partial prefix) |
| Charge against ordinary sampled H | 3,299,786,953 / 2,848,308,826 = 1.158507×; 15.8507% above the recorded prefix maximum, not a completion cost |
| Worst nominal live total excess | -196,608; no above-charge reading |
| First refusal | 469,762,048 bytes, query, sequence 13086 |
| Result rows / held buffer capacity | No completed result; partial path |
| Before query registration | 570 live input readings; largest H 896,719,645 at sequence 369, input charge 898,301,508 |
| Worst input excess / upper excess | -196,608 / +65,536; nominal coverage supported, error-bounded coverage undecided |
| Charges at every unregistration | input #0 @569: input 898,301,508, query 0, H 448,622,081<br>query #2 @13097: input 898,301,508, query 2,401,485,445, H 448,857,363<br>input #1 @13104: input 898,301,508, query 2,401,485,445, H 375,687 |
| input retirement @13106 | Allocator 113,401; H 113,401 ±262,144; charge before 3,299,786,953; supported |
| query retirement @13107 | Allocator 113,401; H 113,401 ±262,144; charge before 2,401,485,445; supported |
| Frozen checker verdict | supported; input interval qualification remains undecided |

### varying-4g-split-r2

[Raw trace](evidence/input-consumer/varying-4g-split-r2/stdout.log) · [Analysis](evidence/input-consumer/varying-4g-split-r2/analysis.json) · [Stderr](evidence/input-consumer/varying-4g-split-r2/stderr.log)

| Quantity | Observed value |
|---|---|
| Outcome / process exit / checker exit | cooperative_refusal / 2 / 0 |
| Coverage / release path | Partial prefix; no completed-query peak; refusal/error |
| Baseline allocator / bound / cgroup | 0 / ±131,072 / 3,985,408; pool 0 |
| Input retained grant / charge | 898,104,900 / 898,301,508 |
| Query retained grant / charge | 1,208,083,616 / 2,401,485,445 |
| Largest attained ledger / plus margin | 3,299,786,953 / 3,366,895,817 |
| Ledger limit / remaining room | 4,294,967,296 / 928,071,479 |
| Largest recorded pool reservation | 1,657,139,972 |
| Largest pool-effect allocator / H | 2,294,594,170 / 2,294,594,170; sequence 13267, Refused, 87,956,816 µs |
| At that pool effect | Pool 1,657,139,972; charge 3,299,786,953; cgroup 2,102,263,808 |
| Largest ordinary sample allocator / H | 2,848,308,826 / 2,848,308,826; sequence 12909, 85,668,113 µs |
| At that sample | Pool 1,657,139,972; charge 3,299,786,953; cgroup 1,547,337,728 |
| H counter bounds at those maxima | Pool effect ±262,144; sample ±262,144 |
| Largest recorded cgroup count | 2,656,731,136 (partial prefix) |
| Charge against ordinary sampled H | 3,299,786,953 / 2,848,308,826 = 1.158507×; 15.8507% above the recorded prefix maximum, not a completion cost |
| Worst nominal live total excess | -196,608; no above-charge reading |
| First refusal | 469,762,048 bytes, query, sequence 13267 |
| Result rows / held buffer capacity | No completed result; partial path |
| Before query registration | 673 live input readings; largest H 896,719,645 at sequence 454, input charge 898,301,508 |
| Worst input excess / upper excess | -196,608 / +65,536; nominal coverage supported, error-bounded coverage undecided |
| Charges at every unregistration | input #0 @672: input 898,301,508, query 0, H 448,622,081<br>query #2 @13277: input 898,301,508, query 2,401,485,445, H 448,857,363<br>input #1 @13284: input 898,301,508, query 2,401,485,445, H 375,687 |
| input retirement @13286 | Allocator 113,401; H 113,401 ±262,144; charge before 3,299,786,953; supported |
| query retirement @13287 | Allocator 113,401; H 113,401 ±262,144; charge before 2,401,485,445; supported |
| Frozen checker verdict | supported; input interval qualification remains undecided |

### varying-4g-split-r3

[Raw trace](evidence/input-consumer/varying-4g-split-r3/stdout.log) · [Analysis](evidence/input-consumer/varying-4g-split-r3/analysis.json) · [Stderr](evidence/input-consumer/varying-4g-split-r3/stderr.log)

| Quantity | Observed value |
|---|---|
| Outcome / process exit / checker exit | cooperative_refusal / 2 / 0 |
| Coverage / release path | Partial prefix; no completed-query peak; refusal/error |
| Baseline allocator / bound / cgroup | 0 / ±131,072 / 3,997,696; pool 0 |
| Input retained grant / charge | 898,104,900 / 898,301,508 |
| Query retained grant / charge | 1,208,083,616 / 2,401,485,445 |
| Largest attained ledger / plus margin | 3,299,786,953 / 3,366,895,817 |
| Ledger limit / remaining room | 4,294,967,296 / 928,071,479 |
| Largest recorded pool reservation | 1,657,139,972 |
| Largest pool-effect allocator / H | 2,294,594,170 / 2,294,594,170; sequence 13233, Refused, 86,906,756 µs |
| At that pool effect | Pool 1,657,139,972; charge 3,299,786,953; cgroup 2,102,267,904 |
| Largest ordinary sample allocator / H | 2,848,308,826 / 2,848,308,826; sequence 12887, 84,583,726 µs |
| At that sample | Pool 1,657,139,972; charge 3,299,786,953; cgroup 1,561,763,840 |
| H counter bounds at those maxima | Pool effect ±262,144; sample ±262,144 |
| Largest recorded cgroup count | 2,655,948,800 (partial prefix) |
| Charge against ordinary sampled H | 3,299,786,953 / 2,848,308,826 = 1.158507×; 15.8507% above the recorded prefix maximum, not a completion cost |
| Worst nominal live total excess | -196,608; no above-charge reading |
| First refusal | 469,762,048 bytes, query, sequence 13233 |
| Result rows / held buffer capacity | No completed result; partial path |
| Before query registration | 716 live input readings; largest H 896,719,645 at sequence 473, input charge 898,301,508 |
| Worst input excess / upper excess | -196,608 / +65,536; nominal coverage supported, error-bounded coverage undecided |
| Charges at every unregistration | input #0 @715: input 898,301,508, query 0, H 448,622,081<br>query #2 @13241: input 898,301,508, query 2,401,485,445, H 448,857,363<br>input #1 @13248: input 898,301,508, query 2,401,485,445, H 375,687 |
| input retirement @13250 | Allocator 113,401; H 113,401 ±262,144; charge before 3,299,786,953; supported |
| query retirement @13251 | Allocator 113,401; H 113,401 ±262,144; charge before 2,401,485,445; supported |
| Frozen checker verdict | supported; input interval qualification remains undecided |

### varying-3g-unified-r1

[Raw trace](evidence/input-consumer/varying-3g-unified-r1/stdout.log) · [Analysis](evidence/input-consumer/varying-3g-unified-r1/analysis.json) · [Stderr](evidence/input-consumer/varying-3g-unified-r1/stderr.log)

| Quantity | Observed value |
|---|---|
| Outcome / process exit / checker exit | cooperative_refusal / 2 / 0 |
| Coverage / release path | Partial prefix; no completed-query peak; refusal/error |
| Baseline allocator / bound / cgroup | 0 / ±131,072 / 3,993,600; pool 0 |
| Input retained grant / charge | Not a separate account; recorded fields are 0, input belongs to query |
| Query retained grant / charge | 1,388,704,516 / 2,760,218,622 (includes input) |
| Largest attained ledger / plus margin | 2,760,218,622 / 2,827,327,486 |
| Ledger limit / remaining room | 3,221,225,472 / 393,897,986 |
| Largest recorded pool reservation | 1,388,704,516 |
| Largest pool-effect allocator / H | 1,740,946,050 / 1,740,946,050; sequence 8221, Refused, 53,747,634 µs |
| At that pool effect | Pool 1,388,704,516; charge 2,760,218,622; cgroup 1,421,258,752 |
| Largest ordinary sample allocator / H | 1,741,012,570 / 1,741,012,570; sequence 8211, 53,689,603 µs |
| At that sample | Pool 1,388,704,516; charge 2,760,218,622; cgroup 1,421,520,896 |
| H counter bounds at those maxima | Pool effect ±262,144; sample ±262,144 |
| Largest recorded cgroup count | 1,587,974,144 (partial prefix) |
| Charge against ordinary sampled H | 2,760,218,622 / 1,741,012,570 = 1.585410×; 58.5410% above the recorded prefix maximum, not a completion cost |
| Worst nominal live total excess | -2,097,152; no above-charge reading |
| First refusal | 268,435,456 bytes, query, sequence 8221 |
| Result rows / held buffer capacity | No completed result; partial path |
| Charges at every unregistration | input #0 @679: input 0, query 1,785,833,273, H 448,622,089<br>query #2 @8228: input 0, query 2,760,218,622, H 448,857,371<br>input #1 @8234: input 0, query 2,760,218,622, H 375,695 |
| query retirement @8237 | Allocator 113,409; H 113,409 ±262,144; charge before 2,760,218,622; supported |
| Frozen checker verdict | supported |

### varying-3g-unified-r2

[Raw trace](evidence/input-consumer/varying-3g-unified-r2/stdout.log) · [Analysis](evidence/input-consumer/varying-3g-unified-r2/analysis.json) · [Stderr](evidence/input-consumer/varying-3g-unified-r2/stderr.log)

| Quantity | Observed value |
|---|---|
| Outcome / process exit / checker exit | cooperative_refusal / 2 / 0 |
| Coverage / release path | Partial prefix; no completed-query peak; refusal/error |
| Baseline allocator / bound / cgroup | 0 / ±131,072 / 3,997,696; pool 0 |
| Input retained grant / charge | Not a separate account; recorded fields are 0, input belongs to query |
| Query retained grant / charge | 1,388,704,516 / 2,760,218,622 (includes input) |
| Largest attained ledger / plus margin | 2,760,218,622 / 2,827,327,486 |
| Ledger limit / remaining room | 3,221,225,472 / 393,897,986 |
| Largest recorded pool reservation | 1,388,704,516 |
| Largest pool-effect allocator / H | 1,740,946,050 / 1,740,946,050; sequence 8063, Refused, 53,731,868 µs |
| At that pool effect | Pool 1,388,704,516; charge 2,760,218,622; cgroup 1,421,254,656 |
| Largest ordinary sample allocator / H | 1,741,012,570 / 1,741,012,570; sequence 8053, 53,670,234 µs |
| At that sample | Pool 1,388,704,516; charge 2,760,218,622; cgroup 1,421,254,656 |
| H counter bounds at those maxima | Pool effect ±262,144; sample ±262,144 |
| Largest recorded cgroup count | 1,586,663,424 (partial prefix) |
| Charge against ordinary sampled H | 2,760,218,622 / 1,741,012,570 = 1.585410×; 58.5410% above the recorded prefix maximum, not a completion cost |
| Worst nominal live total excess | -2,097,152; no above-charge reading |
| First refusal | 268,435,456 bytes, query, sequence 8063 |
| Result rows / held buffer capacity | No completed result; partial path |
| Charges at every unregistration | input #0 @688: input 0, query 1,785,833,273, H 448,622,089<br>query #2 @8075: input 0, query 2,760,218,622, H 448,857,371<br>input #1 @8084: input 0, query 2,760,218,622, H 375,695 |
| query retirement @8087 | Allocator 113,409; H 113,409 ±262,144; charge before 2,760,218,622; supported |
| Frozen checker verdict | supported |

### varying-3g-unified-r3

[Raw trace](evidence/input-consumer/varying-3g-unified-r3/stdout.log) · [Analysis](evidence/input-consumer/varying-3g-unified-r3/analysis.json) · [Stderr](evidence/input-consumer/varying-3g-unified-r3/stderr.log)

| Quantity | Observed value |
|---|---|
| Outcome / process exit / checker exit | cooperative_refusal / 2 / 0 |
| Coverage / release path | Partial prefix; no completed-query peak; refusal/error |
| Baseline allocator / bound / cgroup | 0 / ±131,072 / 3,837,952; pool 0 |
| Input retained grant / charge | Not a separate account; recorded fields are 0, input belongs to query |
| Query retained grant / charge | 1,388,704,516 / 2,760,218,622 (includes input) |
| Largest attained ledger / plus margin | 2,760,218,622 / 2,827,327,486 |
| Ledger limit / remaining room | 3,221,225,472 / 393,897,986 |
| Largest recorded pool reservation | 1,388,704,516 |
| Largest pool-effect allocator / H | 1,740,946,050 / 1,740,946,050; sequence 8667, Refused, 54,940,707 µs |
| At that pool effect | Pool 1,388,704,516; charge 2,760,218,622; cgroup 1,421,357,056 |
| Largest ordinary sample allocator / H | 1,741,012,570 / 1,741,012,570; sequence 8657, 54,884,643 µs |
| At that sample | Pool 1,388,704,516; charge 2,760,218,622; cgroup 1,421,094,912 |
| H counter bounds at those maxima | Pool effect ±262,144; sample ±262,144 |
| Largest recorded cgroup count | 1,587,818,496 (partial prefix) |
| Charge against ordinary sampled H | 2,760,218,622 / 1,741,012,570 = 1.585410×; 58.5410% above the recorded prefix maximum, not a completion cost |
| Worst nominal live total excess | -2,097,152; no above-charge reading |
| First refusal | 268,435,456 bytes, query, sequence 8667 |
| Result rows / held buffer capacity | No completed result; partial path |
| Charges at every unregistration | input #0 @692: input 0, query 1,785,833,273, H 448,622,089<br>query #2 @8676: input 0, query 2,760,218,622, H 448,857,371<br>input #1 @8685: input 0, query 2,760,218,622, H 375,695 |
| query retirement @8687 | Allocator 113,409; H 113,409 ±262,144; charge before 2,760,218,622; supported |
| Frozen checker verdict | supported |

### varying-3g-split-r1

[Raw trace](evidence/input-consumer/varying-3g-split-r1/stdout.log) · [Analysis](evidence/input-consumer/varying-3g-split-r1/analysis.json) · [Stderr](evidence/input-consumer/varying-3g-split-r1/stderr.log)

| Quantity | Observed value |
|---|---|
| Outcome / process exit / checker exit | cooperative_refusal / 2 / 0 |
| Coverage / release path | Partial prefix; no completed-query peak; refusal/error |
| Baseline allocator / bound / cgroup | 0 / ±131,072 / 3,960,832; pool 0 |
| Input retained grant / charge | 898,104,900 / 898,301,508 |
| Query retained grant / charge | 939,648,160 / 1,868,342,804 |
| Largest attained ledger / plus margin | 2,766,644,312 / 2,833,753,176 |
| Ledger limit / remaining room | 3,221,225,472 / 387,472,296 |
| Largest recorded pool reservation | 1,388,704,516 |
| Largest pool-effect allocator / H | 1,740,946,042 / 1,740,946,042; sequence 8781, Refused, 52,761,407 µs |
| At that pool effect | Pool 1,388,704,516; charge 2,766,644,312; cgroup 1,421,471,744 |
| Largest ordinary sample allocator / H | 1,741,012,562 / 1,741,012,562; sequence 8771, 52,704,598 µs |
| At that sample | Pool 1,388,704,516; charge 2,766,644,312; cgroup 1,421,176,832 |
| H counter bounds at those maxima | Pool effect ±262,144; sample ±262,144 |
| Largest recorded cgroup count | 1,585,197,056 (partial prefix) |
| Charge against ordinary sampled H | 2,766,644,312 / 1,741,012,562 = 1.589101×; 58.9101% above the recorded prefix maximum, not a completion cost |
| Worst nominal live total excess | -196,608; no above-charge reading |
| First refusal | 268,435,456 bytes, query, sequence 8781 |
| Result rows / held buffer capacity | No completed result; partial path |
| Before query registration | 737 live input readings; largest H 896,719,645 at sequence 491, input charge 898,301,508 |
| Worst input excess / upper excess | -196,608 / +65,536; nominal coverage supported, error-bounded coverage undecided |
| Charges at every unregistration | input #0 @736: input 898,301,508, query 0, H 448,622,081<br>query #2 @8788: input 898,301,508, query 1,868,342,804, H 448,857,363<br>input #1 @8793: input 898,301,508, query 1,868,342,804, H 375,687 |
| input retirement @8795 | Allocator 113,401; H 113,401 ±262,144; charge before 2,766,644,312; supported |
| query retirement @8796 | Allocator 113,401; H 113,401 ±262,144; charge before 1,868,342,804; supported |
| Frozen checker verdict | supported; input interval qualification remains undecided |

### varying-3g-split-r2

[Raw trace](evidence/input-consumer/varying-3g-split-r2/stdout.log) · [Analysis](evidence/input-consumer/varying-3g-split-r2/analysis.json) · [Stderr](evidence/input-consumer/varying-3g-split-r2/stderr.log)

| Quantity | Observed value |
|---|---|
| Outcome / process exit / checker exit | cooperative_refusal / 2 / 0 |
| Coverage / release path | Partial prefix; no completed-query peak; refusal/error |
| Baseline allocator / bound / cgroup | 0 / ±131,072 / 3,993,600; pool 0 |
| Input retained grant / charge | 898,104,900 / 898,301,508 |
| Query retained grant / charge | 939,648,160 / 1,868,342,804 |
| Largest attained ledger / plus margin | 2,766,644,312 / 2,833,753,176 |
| Ledger limit / remaining room | 3,221,225,472 / 387,472,296 |
| Largest recorded pool reservation | 1,388,704,516 |
| Largest pool-effect allocator / H | 1,740,946,042 / 1,740,946,042; sequence 8890, Refused, 53,633,758 µs |
| At that pool effect | Pool 1,388,704,516; charge 2,766,644,312; cgroup 1,420,992,512 |
| Largest ordinary sample allocator / H | 1,741,012,562 / 1,741,012,562; sequence 8880, 53,575,439 µs |
| At that sample | Pool 1,388,704,516; charge 2,766,644,312; cgroup 1,421,254,656 |
| H counter bounds at those maxima | Pool effect ±262,144; sample ±262,144 |
| Largest recorded cgroup count | 1,585,872,896 (partial prefix) |
| Charge against ordinary sampled H | 2,766,644,312 / 1,741,012,562 = 1.589101×; 58.9101% above the recorded prefix maximum, not a completion cost |
| Worst nominal live total excess | -196,608; no above-charge reading |
| First refusal | 268,435,456 bytes, query, sequence 8890 |
| Result rows / held buffer capacity | No completed result; partial path |
| Before query registration | 661 live input readings; largest H 896,719,645 at sequence 425, input charge 898,301,508 |
| Worst input excess / upper excess | -196,608 / +65,536; nominal coverage supported, error-bounded coverage undecided |
| Charges at every unregistration | input #0 @660: input 898,301,508, query 0, H 448,622,081<br>query #2 @8898: input 898,301,508, query 1,868,342,804, H 448,857,363<br>input #1 @8905: input 898,301,508, query 1,868,342,804, H 375,687 |
| input retirement @8907 | Allocator 113,401; H 113,401 ±262,144; charge before 2,766,644,312; supported |
| query retirement @8908 | Allocator 113,401; H 113,401 ±262,144; charge before 1,868,342,804; supported |
| Frozen checker verdict | supported; input interval qualification remains undecided |

### varying-3g-split-r3

[Raw trace](evidence/input-consumer/varying-3g-split-r3/stdout.log) · [Analysis](evidence/input-consumer/varying-3g-split-r3/analysis.json) · [Stderr](evidence/input-consumer/varying-3g-split-r3/stderr.log)

| Quantity | Observed value |
|---|---|
| Outcome / process exit / checker exit | cooperative_refusal / 2 / 0 |
| Coverage / release path | Partial prefix; no completed-query peak; refusal/error |
| Baseline allocator / bound / cgroup | 0 / ±131,072 / 4,001,792; pool 0 |
| Input retained grant / charge | 898,104,900 / 898,301,508 |
| Query retained grant / charge | 939,648,160 / 1,868,342,804 |
| Largest attained ledger / plus margin | 2,766,644,312 / 2,833,753,176 |
| Ledger limit / remaining room | 3,221,225,472 / 387,472,296 |
| Largest recorded pool reservation | 1,388,704,516 |
| Largest pool-effect allocator / H | 1,740,946,042 / 1,740,946,042; sequence 9187, Refused, 56,018,837 µs |
| At that pool effect | Pool 1,388,704,516; charge 2,766,644,312; cgroup 1,421,426,688 |
| Largest ordinary sample allocator / H | 1,740,946,042 / 1,740,946,042; sequence 9177, 55,962,269 µs |
| At that sample | Pool 1,388,704,516; charge 2,766,644,312; cgroup 1,421,426,688 |
| H counter bounds at those maxima | Pool effect ±262,144; sample ±262,144 |
| Largest recorded cgroup count | 1,585,528,832 (partial prefix) |
| Charge against ordinary sampled H | 2,766,644,312 / 1,740,946,042 = 1.589161×; 58.9161% above the recorded prefix maximum, not a completion cost |
| Worst nominal live total excess | -196,608; no above-charge reading |
| First refusal | 268,435,456 bytes, query, sequence 9187 |
| Result rows / held buffer capacity | No completed result; partial path |
| Before query registration | 712 live input readings; largest H 896,719,645 at sequence 467, input charge 898,301,508 |
| Worst input excess / upper excess | -196,608 / +65,536; nominal coverage supported, error-bounded coverage undecided |
| Charges at every unregistration | input #0 @711: input 898,301,508, query 0, H 448,622,081<br>query #2 @9194: input 898,301,508, query 1,868,342,804, H 448,857,363<br>input #1 @9201: input 898,301,508, query 1,868,342,804, H 375,687 |
| input retirement @9203 | Allocator 113,401; H 113,401 ±262,144; charge before 2,766,644,312; supported |
| query retirement @9204 | Allocator 113,401; H 113,401 ±262,144; charge before 1,868,342,804; supported |
| Frozen checker verdict | supported; input interval qualification remains undecided |

### boundary-1048576-unified-r1

[Raw trace](evidence/input-consumer/boundary-1048576-unified-r1/stdout.log) · [Analysis](evidence/input-consumer/boundary-1048576-unified-r1/analysis.json) · [Stderr](evidence/input-consumer/boundary-1048576-unified-r1/stderr.log)

| Quantity | Observed value |
|---|---|
| Outcome / process exit / checker exit | correct / 0 / 0 |
| Coverage / release path | Completed query; sampled extrema only; completion |
| Baseline allocator / bound / cgroup | 0 / ±131,072 / 3,997,696; pool 0 |
| Input retained grant / charge | Not a separate account; recorded fields are 0, input belongs to query |
| Query retained grant / charge | 258,097,152 / 578,514,125 (includes input) |
| Largest attained ledger / plus margin | 578,514,125 / 645,622,989 |
| Ledger limit / remaining room | 4,294,967,296 / 3,649,344,307 |
| Largest recorded pool reservation | 258,097,152 |
| Largest pool-effect allocator / H | 181,299,453 / 181,299,453; sequence 184, TryGrow, 964,298 µs |
| At that pool effect | Pool 175,251,456; charge 578,514,125; cgroup 191,700,992 |
| Largest ordinary sample allocator / H | 256,484,785 / 256,484,785; sequence 40, 212,077 µs |
| At that sample | Pool 258,097,152; charge 578,514,125; cgroup 256,946,176 |
| H counter bounds at those maxima | Pool effect ±262,144; sample ±262,144 |
| Largest recorded cgroup count | 256,946,176 |
| Charge against ordinary sampled H | 578,514,125 / 256,484,785 = 2.255549×; 125.5549% above |
| Worst nominal live total excess | -2,097,152; no above-charge reading |
| First refusal | None |
| Result rows / held buffer capacity | 1,048,576 / 16,777,216 |
| Charges at every unregistration | input #0 @42: input 0, query 578,514,125, H 128,449,420<br>query #2 @2617: input 0, query 578,514,125, H 145,462,382<br>input #1 @2619: input 0, query 578,514,125, H 17,095,646 |
| Charge retained by handle clone | OriginalHandleDroppedCloneHeld @2636: input 0, query 578,514,125, live=true |
| query retirement @2637 | Allocator 128,490; H 128,490 ±262,144; charge before 578,514,125; supported |
| Frozen checker verdict | supported |

### boundary-1048576-unified-r2

[Raw trace](evidence/input-consumer/boundary-1048576-unified-r2/stdout.log) · [Analysis](evidence/input-consumer/boundary-1048576-unified-r2/analysis.json) · [Stderr](evidence/input-consumer/boundary-1048576-unified-r2/stderr.log)

| Quantity | Observed value |
|---|---|
| Outcome / process exit / checker exit | correct / 0 / 0 |
| Coverage / release path | Completed query; sampled extrema only; completion |
| Baseline allocator / bound / cgroup | 0 / ±131,072 / 3,997,696; pool 0 |
| Input retained grant / charge | Not a separate account; recorded fields are 0, input belongs to query |
| Query retained grant / charge | 258,097,152 / 578,514,125 (includes input) |
| Largest attained ledger / plus margin | 578,514,125 / 645,622,989 |
| Ledger limit / remaining room | 4,294,967,296 / 3,649,344,307 |
| Largest recorded pool reservation | 258,097,152 |
| Largest pool-effect allocator / H | 181,299,453 / 181,299,453; sequence 178, TryGrow, 937,448 µs |
| At that pool effect | Pool 175,251,456; charge 578,514,125; cgroup 191,832,064 |
| Largest ordinary sample allocator / H | 255,696,145 / 255,696,145; sequence 36, 188,477 µs |
| At that sample | Pool 258,097,152; charge 578,514,125; cgroup 260,243,456 |
| H counter bounds at those maxima | Pool effect ±262,144; sample ±262,144 |
| Largest recorded cgroup count | 260,243,456 |
| Charge against ordinary sampled H | 578,514,125 / 255,696,145 = 2.262506×; 126.2506% above |
| Worst nominal live total excess | -2,097,152; no above-charge reading |
| First refusal | None |
| Result rows / held buffer capacity | 1,048,576 / 16,777,216 |
| Charges at every unregistration | input #0 @38: input 0, query 578,514,125, H 128,449,420<br>query #2 @2771: input 0, query 578,514,125, H 145,462,382<br>input #1 @2773: input 0, query 578,514,125, H 17,095,646 |
| Charge retained by handle clone | OriginalHandleDroppedCloneHeld @2791: input 0, query 578,514,125, live=true |
| query retirement @2792 | Allocator 128,490; H 128,490 ±262,144; charge before 578,514,125; supported |
| Frozen checker verdict | supported |

### boundary-1048576-unified-r3

[Raw trace](evidence/input-consumer/boundary-1048576-unified-r3/stdout.log) · [Analysis](evidence/input-consumer/boundary-1048576-unified-r3/analysis.json) · [Stderr](evidence/input-consumer/boundary-1048576-unified-r3/stderr.log)

| Quantity | Observed value |
|---|---|
| Outcome / process exit / checker exit | correct / 0 / 0 |
| Coverage / release path | Completed query; sampled extrema only; completion |
| Baseline allocator / bound / cgroup | 0 / ±131,072 / 4,091,904; pool 0 |
| Input retained grant / charge | Not a separate account; recorded fields are 0, input belongs to query |
| Query retained grant / charge | 258,097,152 / 578,514,125 (includes input) |
| Largest attained ledger / plus margin | 578,514,125 / 645,622,989 |
| Ledger limit / remaining room | 4,294,967,296 / 3,649,344,307 |
| Largest recorded pool reservation | 258,097,152 |
| Largest pool-effect allocator / H | 181,299,453 / 181,299,453; sequence 192, TryGrow, 1,018,080 µs |
| At that pool effect | Pool 175,251,456; charge 578,514,125; cgroup 191,541,248 |
| Largest ordinary sample allocator / H | 256,484,785 / 256,484,785; sequence 40, 211,709 µs |
| At that sample | Pool 258,097,152; charge 578,514,125; cgroup 221,282,304 |
| H counter bounds at those maxima | Pool effect ±262,144; sample ±262,144 |
| Largest recorded cgroup count | 256,286,720 |
| Charge against ordinary sampled H | 578,514,125 / 256,484,785 = 2.255549×; 125.5549% above |
| Worst nominal live total excess | -2,097,152; no above-charge reading |
| First refusal | None |
| Result rows / held buffer capacity | 1,048,576 / 16,777,216 |
| Charges at every unregistration | input #0 @42: input 0, query 578,514,125, H 128,449,420<br>query #2 @2778: input 0, query 578,514,125, H 145,462,382<br>input #1 @2780: input 0, query 578,514,125, H 17,095,646 |
| Charge retained by handle clone | OriginalHandleDroppedCloneHeld @2797: input 0, query 578,514,125, live=true |
| query retirement @2798 | Allocator 128,490; H 128,490 ±262,144; charge before 578,514,125; supported |
| Frozen checker verdict | supported |

### boundary-1048576-split-r1

[Raw trace](evidence/input-consumer/boundary-1048576-split-r1/stdout.log) · [Analysis](evidence/input-consumer/boundary-1048576-split-r1/analysis.json) · [Stderr](evidence/input-consumer/boundary-1048576-split-r1/stderr.log)

| Quantity | Observed value |
|---|---|
| Outcome / process exit / checker exit | correct / 0 / 0 |
| Coverage / release path | Completed query; sampled extrema only; completion |
| Baseline allocator / bound / cgroup | 0 / ±131,072 / 3,997,696; pool 0 |
| Input retained grant / charge | 258,097,152 / 258,293,760 |
| Query retained grant / charge | 46,202,880 / 105,283,584 |
| Largest attained ledger / plus margin | 363,577,344 / 430,686,208 |
| Ledger limit / remaining room | 4,294,967,296 / 3,864,281,088 |
| Largest recorded pool reservation | 258,097,152 |
| Largest pool-effect allocator / H | 181,299,445 / 181,299,445; sequence 174, TryGrow, 912,813 µs |
| At that pool effect | Pool 175,251,456; charge 363,577,344; cgroup 191,778,816 |
| Largest ordinary sample allocator / H | 256,024,687 / 256,024,687; sequence 33, 170,204 µs |
| At that sample | Pool 258,097,152; charge 258,293,760; cgroup 260,538,368 |
| H counter bounds at those maxima | Pool effect ±262,144; sample ±262,144 |
| Largest recorded cgroup count | 260,538,368 |
| Charge against ordinary sampled H | 363,577,344 / 256,024,687 = 1.420087×; 42.0087% above |
| Worst nominal live total excess | -196,608; no above-charge reading |
| First refusal | None |
| Result rows / held buffer capacity | 1,048,576 / 16,777,216 |
| Before query registration | 36 live input readings; largest H 256,024,687 at sequence 33, input charge 258,293,760 |
| Worst input excess / upper excess | -196,608 / +65,536; nominal coverage supported, error-bounded coverage undecided |
| Charges at every unregistration | input #0 @35: input 258,293,760, query 0, H 128,449,412<br>query #2 @2676: input 258,293,760, query 105,283,584, H 145,462,374<br>input #1 @2678: input 258,293,760, query 105,283,584, H 17,095,638 |
| Charge retained by handle clone | OriginalHandleDroppedCloneHeld @2695: input 258,293,760, query 105,283,584, live=true |
| input retirement @2696 | Allocator 128,482; H 128,482 ±262,144; charge before 363,577,344; supported |
| query retirement @2697 | Allocator 128,482; H 128,482 ±262,144; charge before 105,283,584; supported |
| Frozen checker verdict | supported; input interval qualification remains undecided |

### boundary-1048576-split-r2

[Raw trace](evidence/input-consumer/boundary-1048576-split-r2/stdout.log) · [Analysis](evidence/input-consumer/boundary-1048576-split-r2/analysis.json) · [Stderr](evidence/input-consumer/boundary-1048576-split-r2/stderr.log)

| Quantity | Observed value |
|---|---|
| Outcome / process exit / checker exit | correct / 0 / 0 |
| Coverage / release path | Completed query; sampled extrema only; completion |
| Baseline allocator / bound / cgroup | 0 / ±131,072 / 4,001,792; pool 0 |
| Input retained grant / charge | 258,097,152 / 258,293,760 |
| Query retained grant / charge | 46,202,880 / 105,283,584 |
| Largest attained ledger / plus margin | 363,577,344 / 430,686,208 |
| Ledger limit / remaining room | 4,294,967,296 / 3,864,281,088 |
| Largest recorded pool reservation | 258,097,152 |
| Largest pool-effect allocator / H | 181,299,445 / 181,299,445; sequence 180, TryGrow, 944,098 µs |
| At that pool effect | Pool 175,251,456; charge 363,577,344; cgroup 191,901,696 |
| Largest ordinary sample allocator / H | 256,484,727 / 256,484,727; sequence 32, 160,613 µs |
| At that sample | Pool 258,097,152; charge 258,293,760; cgroup 202,563,584 |
| H counter bounds at those maxima | Pool effect ±262,144; sample ±262,144 |
| Largest recorded cgroup count | 255,598,592 |
| Charge against ordinary sampled H | 363,577,344 / 256,484,727 = 1.417540×; 41.7540% above |
| Worst nominal live total excess | -196,608; no above-charge reading |
| First refusal | None |
| Result rows / held buffer capacity | 1,048,576 / 16,777,216 |
| Before query registration | 35 live input readings; largest H 256,484,727 at sequence 32, input charge 258,293,760 |
| Worst input excess / upper excess | -196,608 / +65,536; nominal coverage supported, error-bounded coverage undecided |
| Charges at every unregistration | input #0 @34: input 258,293,760, query 0, H 128,449,412<br>query #2 @2745: input 258,293,760, query 105,283,584, H 145,462,374<br>input #1 @2747: input 258,293,760, query 105,283,584, H 17,095,638 |
| Charge retained by handle clone | OriginalHandleDroppedCloneHeld @2764: input 258,293,760, query 105,283,584, live=true |
| input retirement @2765 | Allocator 128,482; H 128,482 ±262,144; charge before 363,577,344; supported |
| query retirement @2766 | Allocator 128,482; H 128,482 ±262,144; charge before 105,283,584; supported |
| Frozen checker verdict | supported; input interval qualification remains undecided |

### boundary-1048576-split-r3

[Raw trace](evidence/input-consumer/boundary-1048576-split-r3/stdout.log) · [Analysis](evidence/input-consumer/boundary-1048576-split-r3/analysis.json) · [Stderr](evidence/input-consumer/boundary-1048576-split-r3/stderr.log)

| Quantity | Observed value |
|---|---|
| Outcome / process exit / checker exit | correct / 0 / 0 |
| Coverage / release path | Completed query; sampled extrema only; completion |
| Baseline allocator / bound / cgroup | 0 / ±131,072 / 4,001,792; pool 0 |
| Input retained grant / charge | 258,097,152 / 258,293,760 |
| Query retained grant / charge | 46,202,880 / 105,283,584 |
| Largest attained ledger / plus margin | 363,577,344 / 430,686,208 |
| Ledger limit / remaining room | 4,294,967,296 / 3,864,281,088 |
| Largest recorded pool reservation | 258,097,152 |
| Largest pool-effect allocator / H | 181,299,445 / 181,299,445; sequence 181, TryGrow, 938,484 µs |
| At that pool effect | Pool 175,251,456; charge 363,577,344; cgroup 191,639,552 |
| Largest ordinary sample allocator / H | 256,484,727 / 256,484,727; sequence 36, 185,243 µs |
| At that sample | Pool 258,097,152; charge 258,293,760; cgroup 181,694,464 |
| H counter bounds at those maxima | Pool effect ±262,144; sample ±262,144 |
| Largest recorded cgroup count | 256,946,176 |
| Charge against ordinary sampled H | 363,577,344 / 256,484,727 = 1.417540×; 41.7540% above |
| Worst nominal live total excess | -196,608; no above-charge reading |
| First refusal | None |
| Result rows / held buffer capacity | 1,048,576 / 16,777,216 |
| Before query registration | 39 live input readings; largest H 256,484,727 at sequence 36, input charge 258,293,760 |
| Worst input excess / upper excess | -196,608 / +65,536; nominal coverage supported, error-bounded coverage undecided |
| Charges at every unregistration | input #0 @38: input 258,293,760, query 0, H 128,449,412<br>query #2 @2706: input 258,293,760, query 105,283,584, H 145,462,374<br>input #1 @2708: input 258,293,760, query 105,283,584, H 17,095,638 |
| Charge retained by handle clone | OriginalHandleDroppedCloneHeld @2724: input 258,293,760, query 105,283,584, live=true |
| input retirement @2725 | Allocator 128,482; H 128,482 ±262,144; charge before 363,577,344; supported |
| query retirement @2726 | Allocator 128,482; H 128,482 ±262,144; charge before 105,283,584; supported |
| Frozen checker verdict | supported; input interval qualification remains undecided |

### boundary-1048577-unified-r1

[Raw trace](evidence/input-consumer/boundary-1048577-unified-r1/stdout.log) · [Analysis](evidence/input-consumer/boundary-1048577-unified-r1/analysis.json) · [Stderr](evidence/input-consumer/boundary-1048577-unified-r1/stderr.log)

| Quantity | Observed value |
|---|---|
| Outcome / process exit / checker exit | correct / 0 / 0 |
| Coverage / release path | Completed query; sampled extrema only; completion |
| Baseline allocator / bound / cgroup | 0 / ±131,072 / 4,001,792; pool 0 |
| Input retained grant / charge | Not a separate account; recorded fields are 0, input belongs to query |
| Query retained grant / charge | 258,097,152 / 578,514,125 (includes input) |
| Largest attained ledger / plus margin | 578,514,125 / 645,622,989 |
| Ledger limit / remaining room | 4,294,967,296 / 3,649,344,307 |
| Largest recorded pool reservation | 258,097,152 |
| Largest pool-effect allocator / H | 198,076,733 / 198,076,733; sequence 197, TryGrow, 1,056,935 µs |
| At that pool effect | Pool 192,028,672; charge 578,514,125; cgroup 210,468,864 |
| Largest ordinary sample allocator / H | 256,484,785 / 256,484,785; sequence 33, 169,654 µs |
| At that sample | Pool 258,097,152; charge 578,514,125; cgroup 261,095,424 |
| H counter bounds at those maxima | Pool effect ±262,144; sample ±262,144 |
| Largest recorded cgroup count | 261,095,424 |
| Charge against ordinary sampled H | 578,514,125 / 256,484,785 = 2.255549×; 125.5549% above |
| Worst nominal live total excess | -2,097,152; no above-charge reading |
| First refusal | None |
| Result rows / held buffer capacity | 1,048,577 / 33,554,432 |
| Charges at every unregistration | input #0 @35: input 0, query 578,514,125, H 128,449,420<br>query #2 @2669: input 0, query 578,514,125, H 162,239,598<br>input #1 @2672: input 0, query 578,514,125, H 33,872,862 |
| Charge retained by handle clone | OriginalHandleDroppedCloneHeld @2688: input 0, query 578,514,125, live=true |
| query retirement @2690 | Allocator 128,490; H 128,490 ±262,144; charge before 578,514,125; supported |
| Frozen checker verdict | supported |

### boundary-1048577-unified-r2

[Raw trace](evidence/input-consumer/boundary-1048577-unified-r2/stdout.log) · [Analysis](evidence/input-consumer/boundary-1048577-unified-r2/analysis.json) · [Stderr](evidence/input-consumer/boundary-1048577-unified-r2/stderr.log)

| Quantity | Observed value |
|---|---|
| Outcome / process exit / checker exit | correct / 0 / 0 |
| Coverage / release path | Completed query; sampled extrema only; completion |
| Baseline allocator / bound / cgroup | 0 / ±131,072 / 3,997,696; pool 0 |
| Input retained grant / charge | Not a separate account; recorded fields are 0, input belongs to query |
| Query retained grant / charge | 258,097,152 / 578,514,125 (includes input) |
| Largest attained ledger / plus margin | 578,514,125 / 645,622,989 |
| Ledger limit / remaining room | 4,294,967,296 / 3,649,344,307 |
| Largest recorded pool reservation | 258,097,152 |
| Largest pool-effect allocator / H | 198,076,733 / 198,076,733; sequence 196, TryGrow, 1,042,400 µs |
| At that pool effect | Pool 192,028,672; charge 578,514,125; cgroup 210,165,760 |
| Largest ordinary sample allocator / H | 256,484,785 / 256,484,785; sequence 32, 163,795 µs |
| At that sample | Pool 258,097,152; charge 578,514,125; cgroup 158,593,024 |
| H counter bounds at those maxima | Pool effect ±262,144; sample ±262,144 |
| Largest recorded cgroup count | 259,215,360 |
| Charge against ordinary sampled H | 578,514,125 / 256,484,785 = 2.255549×; 125.5549% above |
| Worst nominal live total excess | -2,097,152; no above-charge reading |
| First refusal | None |
| Result rows / held buffer capacity | 1,048,577 / 33,554,432 |
| Charges at every unregistration | input #0 @34: input 0, query 578,514,125, H 128,449,420<br>query #2 @2533: input 0, query 578,514,125, H 162,239,598<br>input #1 @2535: input 0, query 578,514,125, H 33,872,862 |
| Charge retained by handle clone | OriginalHandleDroppedCloneHeld @2550: input 0, query 578,514,125, live=true |
| query retirement @2552 | Allocator 128,490; H 128,490 ±262,144; charge before 578,514,125; supported |
| Frozen checker verdict | supported |

### boundary-1048577-unified-r3

[Raw trace](evidence/input-consumer/boundary-1048577-unified-r3/stdout.log) · [Analysis](evidence/input-consumer/boundary-1048577-unified-r3/analysis.json) · [Stderr](evidence/input-consumer/boundary-1048577-unified-r3/stderr.log)

| Quantity | Observed value |
|---|---|
| Outcome / process exit / checker exit | correct / 0 / 0 |
| Coverage / release path | Completed query; sampled extrema only; completion |
| Baseline allocator / bound / cgroup | 0 / ±131,072 / 4,083,712; pool 0 |
| Input retained grant / charge | Not a separate account; recorded fields are 0, input belongs to query |
| Query retained grant / charge | 258,097,152 / 578,514,125 (includes input) |
| Largest attained ledger / plus margin | 578,514,125 / 645,622,989 |
| Ledger limit / remaining room | 4,294,967,296 / 3,649,344,307 |
| Largest recorded pool reservation | 258,097,152 |
| Largest pool-effect allocator / H | 198,076,733 / 198,076,733; sequence 179, TryGrow, 1,043,433 µs |
| At that pool effect | Pool 192,028,672; charge 578,514,125; cgroup 210,370,560 |
| Largest ordinary sample allocator / H | 256,484,785 / 256,484,785; sequence 30, 165,017 µs |
| At that sample | Pool 258,097,152; charge 578,514,125; cgroup 173,162,496 |
| H counter bounds at those maxima | Pool effect ±262,144; sample ±262,144 |
| Largest recorded cgroup count | 258,899,968 |
| Charge against ordinary sampled H | 578,514,125 / 256,484,785 = 2.255549×; 125.5549% above |
| Worst nominal live total excess | -2,097,152; no above-charge reading |
| First refusal | None |
| Result rows / held buffer capacity | 1,048,577 / 33,554,432 |
| Charges at every unregistration | input #0 @32: input 0, query 578,514,125, H 128,449,420<br>query #2 @2272: input 0, query 578,514,125, H 162,239,598<br>input #1 @2274: input 0, query 578,514,125, H 33,872,862 |
| Charge retained by handle clone | OriginalHandleDroppedCloneHeld @2299: input 0, query 578,514,125, live=true |
| query retirement @2300 | Allocator 128,490; H 128,490 ±262,144; charge before 578,514,125; supported |
| Frozen checker verdict | supported |

### boundary-1048577-split-r1

[Raw trace](evidence/input-consumer/boundary-1048577-split-r1/stdout.log) · [Analysis](evidence/input-consumer/boundary-1048577-split-r1/analysis.json) · [Stderr](evidence/input-consumer/boundary-1048577-split-r1/stderr.log)

| Quantity | Observed value |
|---|---|
| Outcome / process exit / checker exit | correct / 0 / 0 |
| Coverage / release path | Completed query; sampled extrema only; completion |
| Baseline allocator / bound / cgroup | 0 / ±131,072 / 3,997,696; pool 0 |
| Input retained grant / charge | 258,097,152 / 258,293,760 |
| Query retained grant / charge | 62,980,096 / 142,752,700 |
| Largest attained ledger / plus margin | 401,046,460 / 468,155,324 |
| Ledger limit / remaining room | 4,294,967,296 / 3,826,811,972 |
| Largest recorded pool reservation | 258,097,152 |
| Largest pool-effect allocator / H | 198,076,725 / 198,076,725; sequence 184, TryGrow, 1,087,507 µs |
| At that pool effect | Pool 192,028,672; charge 401,046,460; cgroup 210,546,688 |
| Largest ordinary sample allocator / H | 256,484,727 / 256,484,727; sequence 29, 161,007 µs |
| At that sample | Pool 258,097,152; charge 258,293,760; cgroup 261,173,248 |
| H counter bounds at those maxima | Pool effect ±262,144; sample ±262,144 |
| Largest recorded cgroup count | 261,173,248 |
| Charge against ordinary sampled H | 401,046,460 / 256,484,727 = 1.563627×; 56.3627% above |
| Worst nominal live total excess | -196,608; no above-charge reading |
| First refusal | None |
| Result rows / held buffer capacity | 1,048,577 / 33,554,432 |
| Before query registration | 32 live input readings; largest H 256,484,727 at sequence 29, input charge 258,293,760 |
| Worst input excess / upper excess | -196,608 / +65,536; nominal coverage supported, error-bounded coverage undecided |
| Charges at every unregistration | input #0 @31: input 258,293,760, query 0, H 128,449,412<br>query #2 @2606: input 258,293,760, query 142,752,700, H 162,239,590<br>input #1 @2608: input 258,293,760, query 142,752,700, H 33,872,854 |
| Charge retained by handle clone | OriginalHandleDroppedCloneHeld @2624: input 258,293,760, query 142,752,700, live=true |
| input retirement @2625 | Allocator 128,482; H 128,482 ±262,144; charge before 401,046,460; supported |
| query retirement @2626 | Allocator 128,482; H 128,482 ±262,144; charge before 142,752,700; supported |
| Frozen checker verdict | supported; input interval qualification remains undecided |

### boundary-1048577-split-r2

[Raw trace](evidence/input-consumer/boundary-1048577-split-r2/stdout.log) · [Analysis](evidence/input-consumer/boundary-1048577-split-r2/analysis.json) · [Stderr](evidence/input-consumer/boundary-1048577-split-r2/stderr.log)

| Quantity | Observed value |
|---|---|
| Outcome / process exit / checker exit | correct / 0 / 0 |
| Coverage / release path | Completed query; sampled extrema only; completion |
| Baseline allocator / bound / cgroup | 0 / ±131,072 / 3,993,600; pool 0 |
| Input retained grant / charge | 258,097,152 / 258,293,760 |
| Query retained grant / charge | 62,980,096 / 142,752,700 |
| Largest attained ledger / plus margin | 401,046,460 / 468,155,324 |
| Ledger limit / remaining room | 4,294,967,296 / 3,826,811,972 |
| Largest recorded pool reservation | 258,097,152 |
| Largest pool-effect allocator / H | 198,076,725 / 198,076,725; sequence 213, TryGrow, 1,328,434 µs |
| At that pool effect | Pool 192,028,672; charge 401,046,460; cgroup 210,546,688 |
| Largest ordinary sample allocator / H | 256,484,727 / 256,484,727; sequence 51, 320,328 µs |
| At that sample | Pool 258,097,152; charge 258,293,760; cgroup 261,173,248 |
| H counter bounds at those maxima | Pool effect ±262,144; sample ±262,144 |
| Largest recorded cgroup count | 261,173,248 |
| Charge against ordinary sampled H | 401,046,460 / 256,484,727 = 1.563627×; 56.3627% above |
| Worst nominal live total excess | -196,608; no above-charge reading |
| First refusal | None |
| Result rows / held buffer capacity | 1,048,577 / 33,554,432 |
| Before query registration | 55 live input readings; largest H 256,484,727 at sequence 51, input charge 258,293,760 |
| Worst input excess / upper excess | -196,608 / +65,536; nominal coverage supported, error-bounded coverage undecided |
| Charges at every unregistration | input #0 @54: input 258,293,760, query 0, H 128,449,412<br>query #2 @3525: input 258,293,760, query 142,752,700, H 162,239,590<br>input #1 @3529: input 258,293,760, query 142,752,700, H 33,872,854 |
| Charge retained by handle clone | OriginalHandleDroppedCloneHeld @3547: input 258,293,760, query 142,752,700, live=true |
| input retirement @3549 | Allocator 128,482; H 128,482 ±262,144; charge before 401,046,460; supported |
| query retirement @3550 | Allocator 128,482; H 128,482 ±262,144; charge before 142,752,700; supported |
| Frozen checker verdict | supported; input interval qualification remains undecided |

### boundary-1048577-split-r3

[Raw trace](evidence/input-consumer/boundary-1048577-split-r3/stdout.log) · [Analysis](evidence/input-consumer/boundary-1048577-split-r3/analysis.json) · [Stderr](evidence/input-consumer/boundary-1048577-split-r3/stderr.log)

| Quantity | Observed value |
|---|---|
| Outcome / process exit / checker exit | correct / 0 / 0 |
| Coverage / release path | Completed query; sampled extrema only; completion |
| Baseline allocator / bound / cgroup | 0 / ±131,072 / 3,993,600; pool 0 |
| Input retained grant / charge | 258,097,152 / 258,293,760 |
| Query retained grant / charge | 62,980,096 / 142,752,700 |
| Largest attained ledger / plus margin | 401,046,460 / 468,155,324 |
| Ledger limit / remaining room | 4,294,967,296 / 3,826,811,972 |
| Largest recorded pool reservation | 258,097,152 |
| Largest pool-effect allocator / H | 198,076,725 / 198,076,725; sequence 795, TryGrow, 5,851,477 µs |
| At that pool effect | Pool 192,028,672; charge 401,046,460; cgroup 210,530,304 |
| Largest ordinary sample allocator / H | 256,484,727 / 256,484,727; sequence 184, 1,383,024 µs |
| At that sample | Pool 258,097,152; charge 258,293,760; cgroup 135,815,168 |
| H counter bounds at those maxima | Pool effect ±262,144; sample ±262,144 |
| Largest recorded cgroup count | 257,085,440 |
| Charge against ordinary sampled H | 401,046,460 / 256,484,727 = 1.563627×; 56.3627% above |
| Worst nominal live total excess | -196,608; no above-charge reading |
| First refusal | None |
| Result rows / held buffer capacity | 1,048,577 / 33,554,432 |
| Before query registration | 187 live input readings; largest H 256,484,727 at sequence 184, input charge 258,293,760 |
| Worst input excess / upper excess | -196,608 / +65,536; nominal coverage supported, error-bounded coverage undecided |
| Charges at every unregistration | input #0 @186: input 258,293,760, query 0, H 128,449,412<br>query #2 @5014: input 258,293,760, query 142,752,700, H 162,239,590<br>input #1 @5016: input 258,293,760, query 142,752,700, H 33,872,854 |
| Charge retained by handle clone | OriginalHandleDroppedCloneHeld @5032: input 258,293,760, query 142,752,700, live=true |
| input retirement @5033 | Allocator 128,482; H 128,482 ±262,144; charge before 401,046,460; supported |
| query retirement @5034 | Allocator 128,482; H 128,482 ±262,144; charge before 142,752,700; supported |
| Frozen checker verdict | supported; input interval qualification remains undecided |

### cancel-8000000-unified-r1

[Raw trace](evidence/input-consumer/cancel-8000000-unified-r1/stdout.log) · [Analysis](evidence/input-consumer/cancel-8000000-unified-r1/analysis.json) · [Stderr](evidence/input-consumer/cancel-8000000-unified-r1/stderr.log)

| Quantity | Observed value |
|---|---|
| Outcome / process exit / checker exit | cancelled_at_target / 0 / 0 |
| Coverage / release path | Partial prefix; no completed-query peak; cancellation |
| Baseline allocator / bound / cgroup | 0 / ±131,072 / 3,997,696; pool 0 |
| Input retained grant / charge | Not a separate account; recorded fields are 0, input belongs to query |
| Query retained grant / charge | 498,212,864 / 1,114,772,549 (includes input) |
| Largest attained ledger / plus margin | 1,114,772,549 / 1,181,881,413 |
| Ledger limit / remaining room | 4,294,967,296 / 3,113,085,883 |
| Largest recorded pool reservation | 498,212,864 |
| Largest pool-effect allocator / H | 548,286,661 / 548,286,661; sequence 3511, TryGrow, 24,507,593 µs |
| At that pool effect | Pool 498,212,864; charge 1,114,772,549; cgroup 537,382,912 |
| Largest ordinary sample allocator / H | 690,959,541 / 690,959,541; sequence 3362, 23,469,699 µs |
| At that sample | Pool 380,772,352; charge 852,488,739; cgroup 404,492,288 |
| H counter bounds at those maxima | Pool effect ±262,144; sample ±262,144 |
| Largest recorded cgroup count | 680,534,016 (partial prefix) |
| Charge against ordinary sampled H | 1,114,772,549 / 690,959,541 = 1.613369×; 61.3369% above the recorded prefix maximum, not a completion cost |
| Worst nominal live total excess | -2,097,152; no above-charge reading |
| First refusal | None |
| Result rows / held buffer capacity | No completed result; partial path |
| Charges at every unregistration | input #0 @45: input 0, query 578,514,125, H 128,449,412<br>query #2 @3514: input 0, query 1,114,772,549, H 548,190,269<br>input #1 @3519: input 0, query 1,114,772,549, H 328,726 |
| Charge retained by handle clone | CancelledCloneHeld @3521: input 0, query 1,114,772,549, live=true |
| query retirement @3522 | Allocator 131,866; H 131,866 ±262,144; charge before 1,114,772,549; supported |
| Frozen checker verdict | supported |

### cancel-8000000-unified-r2

[Raw trace](evidence/input-consumer/cancel-8000000-unified-r2/stdout.log) · [Analysis](evidence/input-consumer/cancel-8000000-unified-r2/analysis.json) · [Stderr](evidence/input-consumer/cancel-8000000-unified-r2/stderr.log)

| Quantity | Observed value |
|---|---|
| Outcome / process exit / checker exit | cancelled_at_target / 0 / 0 |
| Coverage / release path | Partial prefix; no completed-query peak; cancellation |
| Baseline allocator / bound / cgroup | 0 / ±131,072 / 3,993,600; pool 0 |
| Input retained grant / charge | Not a separate account; recorded fields are 0, input belongs to query |
| Query retained grant / charge | 498,212,864 / 1,114,772,549 (includes input) |
| Largest attained ledger / plus margin | 1,114,772,549 / 1,181,881,413 |
| Ledger limit / remaining room | 4,294,967,296 / 3,113,085,883 |
| Largest recorded pool reservation | 498,212,864 |
| Largest pool-effect allocator / H | 548,286,661 / 548,286,661; sequence 3508, TryGrow, 24,599,950 µs |
| At that pool effect | Pool 498,212,864; charge 1,114,772,549; cgroup 537,632,768 |
| Largest ordinary sample allocator / H | 690,959,541 / 690,959,541; sequence 3354, 23,555,712 µs |
| At that sample | Pool 380,772,352; charge 852,488,739; cgroup 405,532,672 |
| H counter bounds at those maxima | Pool effect ±262,144; sample ±262,144 |
| Largest recorded cgroup count | 679,473,152 (partial prefix) |
| Charge against ordinary sampled H | 1,114,772,549 / 690,959,541 = 1.613369×; 61.3369% above the recorded prefix maximum, not a completion cost |
| Worst nominal live total excess | -2,097,152; no above-charge reading |
| First refusal | None |
| Result rows / held buffer capacity | No completed result; partial path |
| Charges at every unregistration | input #0 @30: input 0, query 578,514,125, H 128,449,412<br>query #2 @3511: input 0, query 1,114,772,549, H 548,190,269<br>input #1 @3516: input 0, query 1,114,772,549, H 328,726 |
| Charge retained by handle clone | CancelledCloneHeld @3518: input 0, query 1,114,772,549, live=true |
| query retirement @3519 | Allocator 131,866; H 131,866 ±262,144; charge before 1,114,772,549; supported |
| Frozen checker verdict | supported |

### cancel-8000000-unified-r3

[Raw trace](evidence/input-consumer/cancel-8000000-unified-r3/stdout.log) · [Analysis](evidence/input-consumer/cancel-8000000-unified-r3/analysis.json) · [Stderr](evidence/input-consumer/cancel-8000000-unified-r3/stderr.log)

| Quantity | Observed value |
|---|---|
| Outcome / process exit / checker exit | cancelled_at_target / 0 / 0 |
| Coverage / release path | Partial prefix; no completed-query peak; cancellation |
| Baseline allocator / bound / cgroup | 0 / ±131,072 / 4,165,632; pool 0 |
| Input retained grant / charge | Not a separate account; recorded fields are 0, input belongs to query |
| Query retained grant / charge | 498,212,864 / 1,114,772,549 (includes input) |
| Largest attained ledger / plus margin | 1,114,772,549 / 1,181,881,413 |
| Ledger limit / remaining room | 4,294,967,296 / 3,113,085,883 |
| Largest recorded pool reservation | 498,212,864 |
| Largest pool-effect allocator / H | 548,286,661 / 548,286,661; sequence 3372, TryGrow, 22,769,029 µs |
| At that pool effect | Pool 498,212,864; charge 1,114,772,549; cgroup 537,812,992 |
| Largest ordinary sample allocator / H | 690,959,541 / 690,959,541; sequence 3231, 21,796,376 µs |
| At that sample | Pool 380,772,352; charge 852,488,739; cgroup 411,742,208 |
| H counter bounds at those maxima | Pool effect ±262,144; sample ±262,144 |
| Largest recorded cgroup count | 678,866,944 (partial prefix) |
| Charge against ordinary sampled H | 1,114,772,549 / 690,959,541 = 1.613369×; 61.3369% above the recorded prefix maximum, not a completion cost |
| Worst nominal live total excess | -2,097,152; no above-charge reading |
| First refusal | None |
| Result rows / held buffer capacity | No completed result; partial path |
| Charges at every unregistration | input #0 @31: input 0, query 578,514,125, H 128,449,412<br>query #2 @3375: input 0, query 1,114,772,549, H 548,190,269<br>input #1 @3380: input 0, query 1,114,772,549, H 328,726 |
| Charge retained by handle clone | CancelledCloneHeld @3382: input 0, query 1,114,772,549, live=true |
| query retirement @3383 | Allocator 131,866; H 131,866 ±262,144; charge before 1,114,772,549; supported |
| Frozen checker verdict | supported |

### cancel-8000000-split-r1

[Raw trace](evidence/input-consumer/cancel-8000000-split-r1/stdout.log) · [Analysis](evidence/input-consumer/cancel-8000000-split-r1/analysis.json) · [Stderr](evidence/input-consumer/cancel-8000000-split-r1/stderr.log)

| Quantity | Observed value |
|---|---|
| Outcome / process exit / checker exit | cancelled_at_target / 0 / 0 |
| Coverage / release path | Partial prefix; no completed-query peak; cancellation |
| Baseline allocator / bound / cgroup | 0 / ±131,072 / 3,993,600; pool 0 |
| Input retained grant / charge | 258,097,152 / 258,293,760 |
| Query retained grant / charge | 369,164,288 / 826,564,062 |
| Largest attained ledger / plus margin | 1,084,857,822 / 1,151,966,686 |
| Ledger limit / remaining room | 4,294,967,296 / 3,143,000,610 |
| Largest recorded pool reservation | 498,212,864 |
| Largest pool-effect allocator / H | 548,286,653 / 548,286,653; sequence 3321, TryGrow, 22,578,520 µs |
| At that pool effect | Pool 498,212,864; charge 1,084,857,822; cgroup 537,849,856 |
| Largest ordinary sample allocator / H | 690,959,533 / 690,959,533; sequence 3180, 21,597,372 µs |
| At that sample | Pool 380,772,352; charge 822,574,012; cgroup 407,400,448 |
| H counter bounds at those maxima | Pool effect ±262,144; sample ±262,144 |
| Largest recorded cgroup count | 680,390,656 (partial prefix) |
| Charge against ordinary sampled H | 1,084,857,822 / 690,959,533 = 1.570074×; 57.0074% above the recorded prefix maximum, not a completion cost |
| Worst nominal live total excess | -196,608; no above-charge reading |
| First refusal | None |
| Result rows / held buffer capacity | No completed result; partial path |
| Before query registration | 32 live input readings; largest H 256,484,639 at sequence 29, input charge 258,293,760 |
| Worst input excess / upper excess | -196,608 / +65,536; nominal coverage supported, error-bounded coverage undecided |
| Charges at every unregistration | input #0 @31: input 258,293,760, query 0, H 128,449,404<br>query #2 @3325: input 258,293,760, query 826,564,062, H 548,190,261<br>input #1 @3329: input 258,293,760, query 826,564,062, H 328,718 |
| Charge retained by handle clone | CancelledCloneHeld @3331: input 258,293,760, query 826,564,062, live=true |
| input retirement @3332 | Allocator 131,858; H 131,858 ±262,144; charge before 1,084,857,822; supported |
| query retirement @3333 | Allocator 131,858; H 131,858 ±262,144; charge before 826,564,062; supported |
| Frozen checker verdict | supported; input interval qualification remains undecided |

### cancel-8000000-split-r2

[Raw trace](evidence/input-consumer/cancel-8000000-split-r2/stdout.log) · [Analysis](evidence/input-consumer/cancel-8000000-split-r2/analysis.json) · [Stderr](evidence/input-consumer/cancel-8000000-split-r2/stderr.log)

| Quantity | Observed value |
|---|---|
| Outcome / process exit / checker exit | cancelled_at_target / 0 / 0 |
| Coverage / release path | Partial prefix; no completed-query peak; cancellation |
| Baseline allocator / bound / cgroup | 0 / ±131,072 / 4,001,792; pool 0 |
| Input retained grant / charge | 258,097,152 / 258,293,760 |
| Query retained grant / charge | 369,164,288 / 826,564,062 |
| Largest attained ledger / plus margin | 1,084,857,822 / 1,151,966,686 |
| Ledger limit / remaining room | 4,294,967,296 / 3,143,000,610 |
| Largest recorded pool reservation | 498,212,864 |
| Largest pool-effect allocator / H | 548,286,653 / 548,286,653; sequence 3333, TryGrow, 22,710,321 µs |
| At that pool effect | Pool 498,212,864; charge 1,084,857,822; cgroup 537,706,496 |
| Largest ordinary sample allocator / H | 690,959,533 / 690,959,533; sequence 3191, 21,734,649 µs |
| At that sample | Pool 380,772,352; charge 822,574,012; cgroup 401,936,384 |
| H counter bounds at those maxima | Pool effect ±262,144; sample ±262,144 |
| Largest recorded cgroup count | 680,857,600 (partial prefix) |
| Charge against ordinary sampled H | 1,084,857,822 / 690,959,533 = 1.570074×; 57.0074% above the recorded prefix maximum, not a completion cost |
| Worst nominal live total excess | -196,608; no above-charge reading |
| First refusal | None |
| Result rows / held buffer capacity | No completed result; partial path |
| Before query registration | 32 live input readings; largest H 253,330,079 at sequence 29, input charge 258,293,760 |
| Worst input excess / upper excess | -196,608 / +65,536; nominal coverage supported, error-bounded coverage undecided |
| Charges at every unregistration | input #0 @31: input 258,293,760, query 0, H 128,449,404<br>query #2 @3337: input 258,293,760, query 826,564,062, H 548,190,261<br>input #1 @3341: input 258,293,760, query 826,564,062, H 328,718 |
| Charge retained by handle clone | CancelledCloneHeld @3343: input 258,293,760, query 826,564,062, live=true |
| input retirement @3344 | Allocator 131,858; H 131,858 ±262,144; charge before 1,084,857,822; supported |
| query retirement @3345 | Allocator 131,858; H 131,858 ±262,144; charge before 826,564,062; supported |
| Frozen checker verdict | supported; input interval qualification remains undecided |

### cancel-8000000-split-r3

[Raw trace](evidence/input-consumer/cancel-8000000-split-r3/stdout.log) · [Analysis](evidence/input-consumer/cancel-8000000-split-r3/analysis.json) · [Stderr](evidence/input-consumer/cancel-8000000-split-r3/stderr.log)

| Quantity | Observed value |
|---|---|
| Outcome / process exit / checker exit | cancelled_at_target / 0 / 0 |
| Coverage / release path | Partial prefix; no completed-query peak; cancellation |
| Baseline allocator / bound / cgroup | 0 / ±131,072 / 4,259,840; pool 0 |
| Input retained grant / charge | 258,097,152 / 258,293,760 |
| Query retained grant / charge | 369,164,288 / 826,564,062 |
| Largest attained ledger / plus margin | 1,084,857,822 / 1,151,966,686 |
| Ledger limit / remaining room | 4,294,967,296 / 3,143,000,610 |
| Largest recorded pool reservation | 498,212,864 |
| Largest pool-effect allocator / H | 548,286,653 / 548,286,653; sequence 3288, TryGrow, 22,606,666 µs |
| At that pool effect | Pool 498,212,864; charge 1,084,857,822; cgroup 537,489,408 |
| Largest ordinary sample allocator / H | 690,959,533 / 690,959,533; sequence 3144, 21,629,864 µs |
| At that sample | Pool 380,772,352; charge 822,574,012; cgroup 409,321,472 |
| H counter bounds at those maxima | Pool effect ±262,144; sample ±262,144 |
| Largest recorded cgroup count | 678,805,504 (partial prefix) |
| Charge against ordinary sampled H | 1,084,857,822 / 690,959,533 = 1.570074×; 57.0074% above the recorded prefix maximum, not a completion cost |
| Worst nominal live total excess | -196,608; no above-charge reading |
| First refusal | None |
| Result rows / held buffer capacity | No completed result; partial path |
| Before query registration | 30 live input readings; largest H 256,484,639 at sequence 27, input charge 258,293,760 |
| Worst input excess / upper excess | -196,608 / +65,536; nominal coverage supported, error-bounded coverage undecided |
| Charges at every unregistration | input #0 @29: input 258,293,760, query 0, H 128,449,404<br>query #2 @3291: input 258,293,760, query 826,564,062, H 548,190,261<br>input #1 @3296: input 258,293,760, query 826,564,062, H 328,718 |
| Charge retained by handle clone | CancelledCloneHeld @3298: input 258,293,760, query 826,564,062, live=true |
| input retirement @3299 | Allocator 131,858; H 131,858 ±262,144; charge before 1,084,857,822; supported |
| query retirement @3300 | Allocator 131,858; H 131,858 ±262,144; charge before 826,564,062; supported |
| Frozen checker verdict | supported; input interval qualification remains undecided |

## Post hoc uncertainty analysis: input startup

This section was written after the runs. It does not revise a prediction,
candidate, checker or tolerance. No nominal excess or numerical ledger
prediction was contradicted. No contradiction post-mortem is needed for those
checks. The stronger input-coverage conclusion remains undecided.

The frozen derivation chose input s=196608 from the earlier baseline's 65536
counter bound plus a later reading's 131072 bound. The new binary starts its
sampler with a handshake before recording the baseline. That baseline reports
131072, as do the later readings. Their sum is 262144. This differs from the
older trace used to propose s.

Every split attempt has a worst nominal input excess of -196608 and a worst
upper excess of +65536. The tight point is startup, not the largest bulk input
reading. Thus all nominal input readings fit, but their intervals do not
establish that the real allocator growth fits. The frozen checker implements
the explicit nominal-excess rejection. Its “supported” result does not encode
this stronger interval claim. The frozen derivation explicitly calls a crossing
interval undecided; that limitation is retained here.

The input is not established as a step-zero cooperative consumer. Source grants
precede bulk payload factories, but metadata can exist before those grants.
The positive fixed part remains a measured candidate, not a contractual bound.
The source inventory contains layout parameters and separately disclosed
runtime/metadata gaps. Neither passing reads nor grant padding resolves them.

## Interpretation and historical costs

The ordinary sampler often sees more than the pool boundary. For varying-4g
unified, the largest pool-effect H is 2294594178, while the ordinary sample is
2848308834 in each run. Split records 2294594170 and 2848308826, but refuses.
The refusal prefix cannot be described as a successful query using less charge.

Split cancellation preserves input charge 258293760 and query charge 826564062
through aggregate and owned-input unregistration, then through the cancelled
clone. The original input's earlier unregistration occurs before query
registration; its retained input charge already remains. Final retirement is
input then query, with H=131858 ±262144 in each split cancellation attempt.
The pool callback did not retire either consumer.

The first variant's historical near-37% COUNT+SUM and approximately 126%
capacity costs remain in their original reports. Historical varying-16M charge
4226360887 against H=2848307591 was 48.38% over. This series uses its own
baseline and reports each new comparison above. No historical number was
replaced by a favorable average. Removing the factor from input changes the
accounting justification; it is not described as an optimization.

## What is still unknown

- A contractual bound for input metadata, query residuals or background charge.
  The input startup interval does not establish even this measured candidate
  with the recorded uncertainty.
- Continuous allocator peaks, unsampled transients, physical cgroup protection
  and allocator page-return behavior. Kernel counts are not interchangeable
  with requested allocation bytes.
- Completed-run behavior or costs for refused/cancelled prefixes. No retry or
  counterfactual continuation was run.
- Proof that every possible engine allocation is covered by watched owners.
  Retirement reads exclude large surviving state in these traces, but the
  ±2 MiB acceptance window cannot prove zero holdings or exclude small leaks.
- Large-run evidence for split COUNT+SUM or fixed strings in this stage.
  Those shapes passed tiny correctness checks and inherit source arithmetic;
  the measured schedule exercised count and varying strings only.
- Host integration, concurrency, re-cover, unsupported shapes and other
  versions/partitions/spill modes. Those remain outside authorization.
- A formal Rust-to-Lean refinement. Existing Lean hypotheses and transitions
  were mapped and tested; no new unconditional engine theorem was proved.

## Offline checker after review

The original checker and its outputs remain frozen. For offline reading of
Stage 6 traces, run
`cargo run --locked --offline --manifest-path experiments/input-consumer/Cargo.toml --bin check_v2 -- TRACE`.
The corrected reader checks that completion, refusal, and cancellation keep
their charge until the recorded last owner is dropped. Cancellation also
requires the predicted reservation at the pre-drop marker. Only samples
inside the live lease contribute to the charge comparison. This reader
does not run queries or change the uncertainty qualification above.

## Stage close

The authorized schedule is complete. No control failed. No nominal profile
violation or stated ledger obligation failed. Input uncertainty is an open
result, not a reason to tune s or repeat the series. The implementation and
reports stop here. No further stage is started.
