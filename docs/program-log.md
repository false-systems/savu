# Savu admission-design program log

## First whole-query program: native closure, 2026-12-02

q0 has ledger rows with no bound, so its tier stays **no bound**.
The study tests derived terms on one real file and observes the remainder.
It covers one query, one file, one partition and one q0 limit. It produces
no benchmark result or timing.

### Observed

The [Stage 3 freeze](evidence/q0-native/freeze.sha256) was pushed to draft
PR #19 at `e05e0de326163db25218bc83cbaa9c08de247900`. The launch check passed.
All [28 frozen inputs](q0-result.md#checking-the-freeze-after-integration)
verify against the original commit. Repository gate run
`99f40e08b81200ca2c0f384fe1a6dbf16b7b29e76100af9f44b58143482466bb`
passed all 17 tasks and verified against that exact commit. The receipt
SHA-256 is `85ecc4e784f42215c015fac6d0fda2dfaed996bd0b5edd9437e30d7afd762631`.

On `fedora.fritz.box` (x86_64), both Int64 + COUNT targets passed in
individual `MemoryMax=4294967296`, `MemorySwapMax=0` services. The three
case S runs then passed at `MemoryMax=536870912`, `MemorySwapMax=0`, with
zero hits-file resident pages at each pre-exec check. Each run returned
99,997,497, recorded 12,218 zero-growth requests and kept an 8-byte
result backing. Each saw the two predicted footer reads. The cooperative
wrapper inside the executable leaf is accepted as a plan match with the
saved schema-only tree. Case M remained a planning record. There were no
retries or replacements. [Individual attempts](q0-result.md)

### Proved or derived

The final 23-row ledger records five derived and matched, one conditional
on the file and matched, three observed only, two undecided, and twelve
missing. The direct anchor witnesses match the native source formulas at
both group counts. Every whole-process comparison remains undecided. The
cgroup values are samples. They show a larger pre-registration file-backed
charge in run 1 than in runs 2 and 3. The trace cannot attribute that charge
to a file or owner. [Final ledger](q0-ledger.md)

### Unknown

Footer parsing, cache and reader lifetimes, simultaneous batch owners and
the physical background still lack complete bounds. Retain is accepted as
the paper attribution rule. Last-owner and I/O teardown have no complete
witness, so enforcement remains unestablished. The [ledger form](whole-query-ledger-template.md)
records what a future authorized study would need to capture.

### Blocked

Stages 3 and 4 are closed. Resume point is the completed q0 report and its
ledger of missing bounds. The whole-query admission claim remains blocked
by that ledger. The program stops here with the five attempts recorded.

## First whole-query program: native-host decision, 2026-12-02

q0 has ledger rows with no bound, so its tier stays **no bound**
regardless of what is measured. The study covers one query, one file,
one partition and one q0 limit. It produces no benchmark result or timing.

### Observed

The owner selected the current Linux host for the continuation of
draft PR #19. This supersedes the requirement for `linux-dev` and
amends the December 2 gate decision 4. The control limit is
`MemoryMax=4294967296` and `MemorySwapMax=0`, one transient systemd
unit per attempt. The q0 limit is `MemoryMax=536870912` and
`MemorySwapMax=0`. Reports name the native host and architecture as
well as both limits.

### Proved or derived

Re-derive both Int64 + COUNT anchor controls from the pinned source
and the native build before using data or running a control. Compare
the resulting values with the saved aarch64 numbers. Only the native
predictions, frozen with Stage 3, are pass criteria. Whole-process
residual and counter uncertainty concern the native host and
allocator. The earlier tolerance does not transfer.

Use a file-specific cache protocol with recorded starting state.
Host-wide cache dropping is outside the authorized scope.

### Unknown

The [native preflight](q0-native-preflight.md) records
`fedora.fritz.box` (x86_64), Linux 7.3.6-300.fc45.x86_64, glibc
2.44, Rust 1.97.1 and cgroup v2. Disk-backed workspace storage
fits the file and builds. Two settings-only transient user units
confirmed both memory limits, zero leaf swap and unlimited parent
memory.max values. No engine ran. Source arithmetic carries the
historical pool and held values over unchanged. SSE2 adds 16
requested bytes at the named two-table overlap.

Only the HTTP metadata has been confirmed at this entry. Its size
and ETag agree with the saved record. File bytes and footer still
need verification before any workload planning check.

### Blocked

Platform and control preflight cleared the previous B.1 stop.
B.2 verifies the downloaded file with a full SHA-256 and a
separate capped footer/trailer comparison. The exact file, case S,
retain attribution and all remaining freeze, gate and stop
conditions still apply.

## First whole-query program: native pre-freeze checks, 2026-12-02

q0 has ledger rows with no bound, so its tier stays **no bound**
regardless of what is measured. The study covers one query, one file,
one partition and one q0 limit. It produces no benchmark result or timing.

### Observed

On `fedora.fritz.box` (x86_64), the exact full file downloaded to
disk-backed workspace storage. [Identity](evidence/q0-native/file-identity.json)
records size, ETag, new full SHA-256 and the saved footer match.
The [full-file EXPLAIN](evidence/q0-native/explain.json) matches case S.
The cooperative wrapper inside the executable leaf is accepted as a
plan match with the saved schema-only tree. The only query executed
in this preparation used the [same-schema tiny file](evidence/q0-native/tiny-visibility.jsonl)
with sampling disabled. It returned 32 and exposed exactly two
fallible zero-growth calls. The settings-only cache probe verified
zero resident pages for the full input inode.

### Proved or derived

[Native schedule](q0-native-schedule.md) applies the source-derived
x86_64 anchor values. Its controls each use `MemoryMax=4294967296`
and `MemorySwapMax=0`. q0 uses `MemoryMax=536870912` and
`MemorySwapMax=0`. Pinned-file geometry gives 12,218 COUNT updates
and the 99,997,497-row oracle. The whole-process counter cannot
contradict these payload terms by a shortfall. No historical
allocator tolerance is used.

The current gate declares the new diagnostic's inputs in an additive
task and is re-locked on this continuation. All 16 earlier task
definitions and historical freeze objects remain intact.

### Unknown

Phase observations cannot establish a parser bound or complete
last-owner attribution. Case M stays a saved planning note.

### Blocked

Only a committed, pushed freeze with a passing exact-commit
repository gate can authorize launch. Controls precede the three
case S attempts. No full-file q0, anchor control, or scheduled
attempt has started at this entry.

## First whole-query program: gate decisions, 2026-12-02

q0 has ledger rows with no bound, so its tier stays **no bound**
regardless of what is measured. The study tests derived terms on one
real file and observes the remainder. It covers one query, one file,
one partition and one limit. It produces no benchmark result or timing.

### Observed

The owner authorized Steps A and B and Stages 3–4 on draft PR #19
from `5e1c1e7`. The chosen data is the exact full hits file named by
the benchmark. Record its size, ETag and SHA-256 and compare its footer
with the saved PR #18 record after the environment check.

The chosen path is case S with statistics off, one partition,
Projection, Single COUNT and the file data source. The cooperative
wrapper inside the executable leaf is accepted as a plan match with
the saved schema-only tree. Case M stays a note: with statistics on,
the recorded tree is a literal projection of 99,997,497 over one
placeholder row. Case M will not run.

### Proved or derived

Settings and validated footer quantities may enter a bound. Footer
acquisition and validation must be separately bounded. Label a bound
that uses footer quantities **conditional on the file**. A quantity
discovered while reading may enter a bound only if it can be checked
before the allocation it governs.

Retain through the last accountable owner is accepted as the
attribution rule. Enforcement requires last-owner and I/O teardown
evidence. The accepted paper rule does not establish that enforcement.

### Unknown

Step A rechecked all 16 missing rows. The [ledger](q0-ledger.md)
keeps the Stage 1 column and adds the case S disposition. The 23
rows now comprise 7 derived, 1 conditional on the file, and 15 missing.
The placeholder holder is absent in case S. The raw footer range
formula awaits bounded file validation.

The ledger records an observation channel or a visibility gap for
each missing row. Process samples describe phase totals and cannot
assign each holder a size. Anything first measured in this run is
observed only for this run. No data was fetched and no query ran in
Step A.

### Blocked

**Stopped at Step B.1 on 2026-12-02.** Step A was committed and pushed
as `485f1ad` before the environment check. `limactl list` returned no
instances. The native Linux process is in a user-session cgroup with
`memory.max=max` and `memory.swap.max=max`. The accessible cgroup v2
hierarchy contained no group with both required limits.

Resume at B.1 when an accessible isolated Linux environment and
cgroup exist with `memory.max=536870912` and `memory.swap.max=0`.
It needs room to store the 14,779,976,446-byte file and must allow the
file-cache protocol to be applied within the isolation boundary.
Keep the fixed limit. Stop on a footer mismatch or a governor or
control that cannot fit.

No dataset bytes were fetched. File identity validation and the cache
protocol freeze are pending. No q0 or control ran. Stages 3–4 are
unstarted and Stages 0–2 remain closed.

## First whole-query program: human gate reached

### Observed

[Draft PR #19](https://github.com/false-systems/savu/pull/19) continues
housekeeping PR #16. Stage 0 inherits the single passing gate at
`6f81864`. PR #15 still points to `4891ef5`. Its 39 frozen hashes match.
The 37 non-gate paths match here, with the gate contract and lock
different by design. Stages 1 and 2 reused the records, including the
separate PR #18 plans, and inspected the pinned source. No workload
or control ran, and no dataset bytes, freeze or attempt directory were
created in this program.

### Proved or derived

[Stage 1 ledger](q0-ledger.md) has 23 rows: 7 derived, 0 measured only,
16 missing. Shared backing stays attributed once to its original
consumer through the last holder under retain. Any change of attribution
requires the existing checked re-cover transition. The paper rule fits
the current Lean model. The stock run has no verified lease wired
through registration, cache, late I/O and collected results.

[Stage 2 audit](q0-scan-audit.md) distinguishes the two one-partition
paths. Statistics-on q0 returns a footer count over one placeholder
row. Statistics-off q0 opens the Parquet scan but uses an empty
projection, so its scan emits row counts without requesting column
pages. Neither path tests page decoding. Cold metadata acquisition and
decode still lack a complete source byte bound.

### Unknown

Neither path has a whole-life bound. Parser peak, metadata/cache
overlap, administrative allocations, background and physical charge
remain open. The saved S tree puts cooperative yielding inside the
file stream, while the schema-only plan shows an explicit
`CooperativeExec`. The current evidence cannot establish the literal
Stage 3 plan-match condition.

### Blocked

Stop at the human gate. Decisions for any prospective Stage 3:

1. Allow settings only, allow validated footer/trailer quantities, or
   also allow quantities discovered during reads. Recommend footer
   quantities after separately bounded acquisition and validation.
   Require a separate pre-allocation check for any read-time quantity.
2. Choose the exact full hits file or a smaller file with matching
   schema and writer settings. Recommend the full file for this
   file-specific question. A smaller one can test the path and ownership
   but cannot establish full-file metadata and group coverage.
3. Choose statistics-on M or statistics-off S. Recommend S for the
   saved Single COUNT pipeline and decide explicitly whether its
   internal cooperative wrapper meets the leaf-equivalence condition.
   M would require a separate expected execution tree. Both paths
   exclude column-page decode.
4. Choose a fixed limit and isolated Linux machine. Recommend a
   512 MiB zero-swap cgroup in `linux-dev` if available, or choose
   an equivalent Linux VM and an explicit larger limit if the
   prospective governor/control capacity checks require it. The
   limit must be chosen before freeze.
5. Accept retain through the last accountable owner or stop for a
   revised attribution decision. Recommend retain and require evidence
   of last-owner and I/O teardown before claiming enforcement.

Resume only after those decisions and express run authorization. The
unchanged Stage 3 conditions still apply. Stages 3 and 4 are unstarted.

## First whole-query program: Stage 0 complete

### Observed

The q0 continuation starts from housekeeping PR #16 head `e7851d6` on
`research/q0-whole-query`. The November 30 decisions and both procedure
additions are in `b4d550c`. Commit `6f81864` declares
`boundary_round2_case.rs` in both affected tasks and refreshes the lock.
The completed Stage 0 gate is the one 16-task macOS pass verified against
`6f81864` and 298 inputs, recorded below. This continuation inherits that
receipt record. Its head has no new exact-commit gate receipt.

### Proved or derived

PR #15 remains at `4891ef5f198be01602f06e020740363461b6e9b5`. All 39
manifest entries match at that commit. All 37 non-gate paths match in
the continuation, including the prediction, checker, schedule and
evidence. The gate contract and lock differ on this branch by design.

### Unknown

Whether the existing contract can state shared-buffer ownership for the
file-backed q0 path, and whether source supplies an end-to-end bound.

### Blocked

Stages 3 and 4 require a human decision. Resume with the Stage 1 paper
ledger, then the Stage 2 source audit if ownership can be stated.
Target: ClickBench q0, file-backed, one partition. No workload execution,
data fetch, freeze, new attempt directory or closed-stage gate repeat.

## Savu's goal, 2026-11-30

Savu gives programs a checkable way to decide, before accepting work, whether
it will fit under a hard memory limit—and to say when it cannot make that
promise. Establish how much memory is actually available, bound what each
component can hold from its first allocation until its last owner lets go,
and admit work only when those bounds fit. The method is the product: Ahti is
the first user, and ClickBench tests it on a public workload others can check.

The q0 audit is one step toward that goal. DataFusion can skip the scan, but
planning uses memory before it knows the scan can be skipped. Until that
memory is accounted for, q0 is not covered. Explaining exactly why a promise
cannot be made is part of the method.

## ClickBench q0 Parquet plan audit, 2026-11-30

The [audit](clickbench-q0-parquet-audit.md) uses the real single-file
ClickBench footer, verified against the earlier public workload study, with
DataFusion 55.2.0's normal Parquet table provider. The [recorded plans](clickbench-q0-plan.json)
replace the COUNT with `99,997,497` and no scan at one and twelve target
partitions. Turning statistics collection off restores the scan and aggregate.
Only footer and trailer bytes were fetched; q0 was not executed.

Cold metadata acquisition and decode remain outside an established memory
bound; a later execution plan with no scan does not pay for planning. There is
no new datasheet, coverage entry, measurement, prediction freeze or re-score.

## Decisions, 2026-11-30

**Gate, draft PR #15.** Leave the PR unchanged. The schedule is complete,
all 39 frozen hashes match, and there is no exact-commit gate pass. The
gate stopped at input validation before any task ran. Do not edit the
frozen contract or lock on that branch and do not retry the gate there.

On the next authorized branch, before its freeze, declare
`crates/savu/examples/support/boundary_round2_case.rs` as an input of both
the `input-consumer` and `retained-query` tasks, re-lock, and run the gate
once. Record the outcome separately from round 2. This is a declaration-only
change after round 2 closed; no round-2 prediction, checker, schedule or
evidence file changes. The [procedure](contract-procedure.md) now requires
checking the gate input declarations for every new source file before freezing.

**Whole-process counter verdicts.** From the next freeze onward, use the
[new comparison rule](contract-procedure.md#whole-process-counter-comparisons):
consistent, contradicted or undecided. Report excess without judging it.
A shortfall outside counter uncertainty can contradict a prediction only
if the witness and baseline rule out unrelated frees and a missed peak.
Freeze those conditions in advance or mark the prediction as unable to be
contradicted by that counter. Direct checks keep their own verdicts.

**Round 2 stays closed.** All 30 allocator verdicts stay undecided. The
exact pool and held-backing checks stand on their own. No closed round is
re-scored. These decisions authorize no new branch, run or freeze.

### Housekeeping gate, 2026-11-30

Draft PR #16 starts at PR #15 head `4891ef5`. After round 2 closed, a
declaration-only change added `boundary_round2_case.rs` to `input-consumer`
and `retained-query` and refreshed `sykli.lock`. No round-2 prediction,
checker, schedule or evidence file changed.

The single repository gate invocation passed all 16 tasks on macOS.
`sykli verify --commit` verified the receipt and 298 declared inputs against
`6f81864212a505d518989996d5eb6b6785ec0f56`. Run ID:
`e106e862dcc2d72a34497c18d49fea94dacc006985c50326d62b2f42da2d4c5d`.
The pass applies only to that housekeeping commit, not to this later log
entry or to PR #15. No round-2 verdict was re-scored.

## Boundary round 2: closed

Branch `research/boundary-round-2` starts from PR #14 at `051eabe`.
This continuation tests FilterExec and non-grouped COUNT on synthetic
in-memory input. No public query, file scan, or additional operator
family is authorized. Only tiny unsampled correctness and visibility
checks may precede the freeze. Freeze and push the source derivation,
predictions, checker and schedule before both controls. A failed
control stops the round. No measured attempt is repeated or replaced.

Draft PR #15. Five native tiny checks passed with intended Single COUNT
and/or FilterExec and one StreamingTableExec partition, sampling disabled.
Tiny COUNT callbacks requested zero; the standalone filters emitted no
query pool effects. T3 held 16 distinct tiny backings; T4 held one common
backing through 16 slices. No optimizer shortcut or substitute shape
was used. Three pure checker tests passed and reversing the residual
test made its targeted check fail. The unchanged earlier anchor binary
rebuilt to the exact round-1 binary hash.

Freeze `d797582a6c023c1f37c1dcad4f69328f7571aa84` was pushed and
confirmed before launch. All 39 hashes match in
`docs/evidence/boundary-round-2/freeze.sha256`. The two controls passed
with the unchanged round-1 v2 checker, then all 30 shape attempts completed once.
All process and checker exits were zero; all 32 analysis files replayed
byte-for-byte from saved evidence. There were no refusals, retries,
replacements, or measured contradictions.

Exact zero-positive-growth and held-backing checks passed 30/30.
The allocator comparison was undecided 30/30, including six expected
low-mask cases: all counter intervals overlap the lower edge of the
frozen historical residual range. T4's 16 output slices pinned one
complete allocation after source plan drop and through result hold.
The source terms fit a batch-count model for named transients; there
is no complete allocator/cgroup bound or new admission guarantee.
See [every run](boundary-round-2-result.md) and the [boundary map](boundary-map.md).
No public workload or scan ran. No new round is authorized. Never
reuse an attempt directory or edit the freeze.

Closure gate at `018ec7a` stopped before running tasks: Sykli requires
`boundary_round2_case.rs` in the existing input-consumer and retained-query
task input lists because they declare neighboring support files. The
contract and lock are frozen, so there was no correction or retry.
The draft preserves the evidence without an exact-commit gate pass.

## Operator audit round 2: source audit complete

Branch `research/operator-audit-round-2` starts from PR #13's source head
`53f033f2d6b2b70deb6f894403cf5f27b75d741c`. The scope is source inspection of
FilterExec, non-grouped AggregateStream and TopK in DataFusion 55.2.0, and
read-only analysis of the saved PR #12 ClickBench q0 plan and index. No
queries, EXPLAIN, new fixtures or measurements are authorized. No whole-query
test is selected. Earlier schedules, frozen files and implementation stay
unchanged. Only the existing gate exception of 22 November applies.

Draft PR #14 targets the PR #13 source branch. Results:
[operator audit](operator-audit-round-2.md),
[candidate plan comparison](first-query-candidates.md), and the plain-language
section in [gap explained](gap-explained.md). FilterExec reserves nothing;
scalar AggregateStream asks for positive accumulator changes after
updating, so ordinary COUNT uses a zero-byte callback; TopK resizes after
retaining/compacting batches and only when winners change. Conditional
named payload terms are derived; no complete consumer step is assigned.

Read-only q0 records match PR #12 at `6367810`. At one partition q0 has
only S050 as a retained-sheet blocker; q1 and q20 require S050 and S523.
The default q0 plan adds Partial/Final COUNT, repartition and fan-in.
No executable scan, input/backing, background, handoff, or whole-query
bound is established. The candidate list does not pick or prepare a test.
No runtime evidence, prediction freeze, datasheet or implementation change
was added. Resume only on a new decision.

Start: draft PR #10, `6c29b301d23997558d14fb433578a561045e8ccb`.
The remote branch head was checked before work. No prior program log existed.
Existing reports are the authority for historical numbers. Closed stages must
not be repeated. The original program ended at the human gate after Stage 4.
The user subsequently authorized a bounded opt-in implementation and test
series, with a separate approval gate for host result-ownership changes.

## Boundary round 1: preparation, 2026-11-23

Authorized source-first continuation from PR #12 at
6367810b98b9ad1a0ecfaeb49bf06de02e934493.
Branch: research/boundary-round-1. Draft PR #13 is stacked on
docs/public-workload-coverage. Preparation commit: cd7f27b.

The coverage study is closed. Its single gate passed all 16 tasks and
exact-commit verification at that head. Run:
dc0b7788be06eb41537e5187fe18641e7d99f56493746091dced42d40e277505.
Its historical gate-next entry below predates that result. No closed stage,
raw plan or earlier measurement attempt is repeated.

This round derives S1–S6 from pinned DataFusion 55.2.0 before measurement.
Only tiny unsampled correctness/event-visibility runs may precede the freeze.
The derivation, predictions, checker and schedule must be committed and pushed
before controls or sampled runs. Controls run once at each selected group
count; any control failure stops the round. Shape contradictions remain as
results, with separate post-hoc explanations. Spill observations are outside
the relevant step. Kill and refusal traces are partial.

Present admission, pressure adapter, host, existing experimental packages,
existing Lean files and DataFusion stay unchanged. No new unsafe code.
No public-workload query runs. Nothing is merged, published or deployed.
Current status: closed after the one frozen schedule. All 38 measured attempts
completed. Closure and limits are recorded below. No next round is started.

### Boundary round 1: preflight and freeze preparation

Two sizes selected from earlier predictions: 1000000 and 2000000 groups.
Eight tiny Linux checks passed, 48 rows/19 groups, measurement disabled:
anchor, S1–S6 and nullable declaration without actual nulls. Each plan has
one Single aggregate, one partition and no repartition. Each aggregate's
registration, growth, shrink and unregistration is visible. Zero-byte free
and caller identity remain unobservable. No engine instrumentation was added.

The source derivation distinguishes primitive and multi-column key storage.
Multi-column scratch/collision state prevents an unconditional b,n-only
formula. S4/S6 retain a conditional collision-free forecast and that explicit
edge. S6's numbers are substituted from its source inventory, not from S4 runs.
Source uncertainty and the historical measured residual tolerance stay separate.

The native Linux build passed. New pure checks: five diagnostic/support tests
and four checker tests passed. Removing count validation and reversing the
primary R comparison each made its targeted test fail. Both files were
restored byte-for-byte and all nine tests passed again. New examples passed
Clippy with warnings denied. The gate includes the new compiling inputs and
pure tests; no existing test was removed or weakened.

Freeze manifest: docs/evidence/boundary-round-1/freeze.sha256 (12 entries).
Derivation SHA-256: 9dfb24f8adac930011d0b426b293e3369d493775a1da9c0e64ac4eada52bc7b0.
Predictions SHA-256: 9b0a93de6a2948f998293774b9c690b6575a0a80d7d69f8850500ae2224580e4.
Checker SHA-256: c66f443725f90adf3e96d8eb8db905b5c952ae87a15fe6b481b7896869029a93.
The next commit freezes these files before the 38-attempt schedule. Record its
pushed hash and gate result before starting the two controls. No attempt
directory exists outside preflight. No earlier attempt is repeated.

### Boundary round 1: freeze pushed; controls next

Freeze commit pushed: 7234e1845dd4dbd36b912a58ac52558a53b03517.
All 12 frozen hashes still match. Gate run
50eca430f2faa8e0fc6411ffb8bd4aa247ca78701728e5c0cbfb93d40ba42f31
passed all 16 tasks and verified against that exact commit. No gate memory
figure is used as boundary evidence. Existing gate warnings about undeclared
possible dynamic reads and large macOS unwind sections remain visible.

Linux source/lock hashes match the freeze. Binary SHA-256:
961848f8cf010f763fea79dd7256e8342da3ee0f5408cd713621bb7ceb62163b.
Pre-launch available memory: 5606024 KiB; no swap. Audited Single stream,
AVG and multi-key source hashes also match the Linux build cache.
The next action is the one frozen schedule, controls first. No sampled
attempt has started at this entry. A failed control stops immediately.

### Boundary round 1: results and closure

The one 38-attempt schedule finished without replacement. Both anchor controls
passed first, including the exact reservation sequence, primary interval,
largest query reservation and held capacity. All 36 changed-shape attempts
then completed. Each of S1–S6 has three observations at each of 1000000 and
2000000 groups. All 38 frozen primary verdicts are supported. All 38 peak-query
reservation checks and all 38 held-buffer checks match exactly. All process
and checker exits are zero. Every spill count is zero. There is no refusal,
kill, retry, tuning, contradiction or contradiction post-mortem.

Raw evidence and each independent checker result are under
docs/evidence/boundary-round-1/. schedule-complete.txt closes the schedule.
No existing attempt directory may be reused. All twelve frozen hashes still
match. No frozen source, prediction or checker changed after 7234e18.
The pre-run log and Linux source verification were pushed at 8c28a53.

docs/boundary-round-1-result.md reports both primary and secondary quantities
per attempt, including full pool peaks, sampled and pool-effect H, cgroup
readings and handoff. At every result-held marker the aggregate's R is zero
while the predicted result buffers remain alive. Whole-process X at the
primary witnesses ranges from 313343 to 441698 bytes. Its error intervals fit
the unchanged measured tolerance; no old 200000-byte residual was predicted.
No measurement is averaged away or presented as a continuous peak.

docs/boundary-map.md records six held axes, with six runs each. S6's frozen
multi-key substitution matched all six attempts. The single steps and S6 are
consistent with the branch-specific additive inventory. A universal b,n-only
formula remains unjustified. Collision lists and scratch allocations prevent
removing the explicitly unproved collision-free condition for S4/S6.

Open problems: a source bound on residual process growth; collision-dependent
multi-key storage; unsampled transient maxima; physical charge and retention;
different capacities, input orders, null patterns, modes and partitions.
No existing datasheet or admission profile is extended. Present admission,
pressure adapter, host, experimental packages, existing Lean and DataFusion
are unchanged. No new unsafe code or dependency was added. No public workload
query ran. Nothing is merged, published, deployed or posted upstream.

Validation before measurements: the 16-task gate at 7234e18 and its exact-commit
verification passed, along with the native build, eight tiny checks and the
recorded pure-test fault controls. The final documentation/evidence commit
receives its own exact-commit gate; its receipt is identified in the handover.
The requested round ends here. No later stage is authorized or started.

## Earlier stage status

| Stage | Status | Commits / frozen hashes | Verdict | Open problems |
|---|---|---|---|---|
| 1: decision points, teardown, cancellation, capacity | Closed | Freeze `ee9ddecdabb9aab438225040a90ddad0be43e9e4`; controls `adcffa6`; Int64 `fc515d5`; fixed strings `06e852f`; varying strings `9a0c1ce`; cancellation `1b7263e`; capacity `2698b67`; hashes below | Controls 3/3 passed; direct output capacities 33/33 supported; cancellation triggers 6/6 matched; net result/cancel drop lower bounds undecided; input lower bounds supported | Absolute allocator residuals and physical settlement remain unknown; no more Stage 1 runs |
| 2: datasheets and procedure | Closed | b318656; Stage 1 closure c47a0e6 | Four conditional sheets; historical evidence counts reconciled; no new measurements | No source bound for all residuals or physical charge; sheets are not yet contractual |
| 3: new abstract model and present guard | Closed after authorized re-cover continuation | Negative result c4d28c6 preserved; choices d35cfe0; proofs/report 175a448 | Re-cover guarantees proved; forward refused, reverse rise two; guard disagreements and invalid retirement checked; 12-task exact-input gate passed | Real consumer bounds, physical readings and runtime refinement remain conditional/unknown |
| 4: replay and design note | Closed with explicit partial replay coverage; human gate reached | Replay method/checker ed21266; results and note 879e78c | 208 traces inventoried, 39 complete pool-effect streams; both numerical ledger benchmarks pass all recorded requests; factor-only s=0 fails whole-process coverage in 39/39 | 169 traces lack complete usable calls; no call-time kernel observation for guard replay; no justified s; stop before implementation |
| 5: bounded opt-in first version and frozen tests | Closed | Source 68aa461; freeze 92c13fb; results b371bd3; verified head a813df4 | Three controls and 15 experimental attempts supported; no retries or above-charge pool effects | Measured s, physical/continuous safety and host integration remain open; no repeat attempts |
| 6: separate input consumer | Closed; authorized schedule complete | PR #11, experimental-input-consumer; starts a813df4; negative 97da88a; resumption feade9b; implementation acac35e; gate d78781b; freeze 8938270; pre-run log 6289cf5; results in this closure | Three controls passed; 30 frozen checker verdicts supported: 15 completions, nine refusals, six cancellations; 45 retirement intervals supported | Input nominal coverage passes, but error-bounded coverage is undecided; no contractual input step; host integration and further stages remain unauthorized |

## Public workload coverage: preparation

Authorized as a plans-only side study after Stage 6. Start:
2f403d11eaa4c4da7e256621190c7d8f91ed9512, inherited from PR #11.
Branch: docs/public-workload-coverage. Draft PR #12 is opened against
experimental-input-consumer so this study does not repeat the earlier changes.
The program log, four datasheets and all frozen evidence are inherited, not copied.
No earlier stage or attempt is reopened. No plan has been read or generated for
this study. Next: freeze the sorting rules, commit and push, then EXPLAIN only.
No memory runs, query execution, tuning or admission changes are authorized.

Sorting rules: docs/coverage-map-rules.md. The next commit freezes this file
before any workload plan is read. Its SHA-256 and commit are recorded after
the push. Query execution, memory experiments and earlier attempts remain out
of scope. Stage 6 stays closed.

Rules freeze pushed before any plan: 931cf7767e4a447064dc0fc4c846c8289a1828c3.
Rules SHA-256: be06fe5d075d512dce670f35e40f68f2a2944263a881a33d35ac36d718edea0f.
Pinned engine: DataFusion 55.2.0. Upstream tag resolves to source commit
500744d5c25499055e3b2ca46b022bc425989203. Benchmark query provenance and
schema-only planning are the next checks. No plan has run at this entry.

### Coverage map: blocked after plan recording

All 65 queries now have two EXPLAIN records: 43 ClickBench and 22 derived
from TPC-H, target_partitions=1 and default=12. No workload execution or
memory measurement occurred. Schemas, unknown statistics, SQL configuration
and source revision are recorded. The rules freeze remains unchanged.

A recorder splitter failed on a semicolon in q27's comment. The pinned SQL
parser replaced it. The regression failed under deliberate restoration of
the bug and passed after restoration of the fix. The first 27 files were
preserved byte-for-byte; recording resumed without replacing them. All three
pure recorder checks passed, with fault failures recorded. No prior program
stage or measurement attempt was repeated.

Block: the read-only Sykli plan reports no cached retained-query pass. Its
required test executes tiny queries. The current task forbids any query
execution. The gate has not run; no task was disabled. A decision is needed
before continuing. The frozen rules explicitly require stopping in this case.
The new pure helper gate is declared and re-locked, not substituted for the
repository gate. Details and saved validation evidence: docs/coverage-map.md.

Coverage classification, spill inventory, counts and priority list remain
unfinished. Resume from those steps after the gate decision. Keep all 130
recorded plans; do not repeat closed stages or edit the frozen rules.

### Coverage map: gate decision, 2026-11-22

The user authorized the existing repository gate. The query-execution ban
applies to the 65 workload queries. None may execute, and no memory may be
measured for this study. Existing gate tests may run unchanged: no test is
added, removed, changed or skipped; no test may run a workload query; no
memory figure from a gate test is recorded or used. A gate failure stops the
stage without a fix or retry. The sorting rules remain frozen and unchanged.

Resume from the saved plans: complete the retention/spill inventory, sorting,
counts and candidate priorities. No plans or earlier attempts are regenerated.

### Coverage map: analysis complete, gate next

The read-only report applies the frozen rules to all 130 saved plan units.
Totals are A=0, B=0, C=44, D=86. ClickBench one/default counts C=19/16 and
D=24/27; derived-from-TPC-H one/default counts C=8/1 and D=14/21. All groups
sum to 43 or 22 queries per setting. The complete per-node spill inventory,
typed combinations and query decisions are in docs/coverage-map.md and the
separate coverage-index.json. The original plan files and rules are unchanged.

The 680 narrowly typed candidate shapes are ordered by whole-query immediate
gain. Six each cover one ClickBench query at one partition: buffered Int64
filter, and five non-grouped aggregate shapes. All other immediate gains are
zero. Candidate details preserve every affected query and its other required
sheets and bounds. S050+S523 is an explicit two-sheet bundle for q0/q1/q20;
its three-query coverage is not credited to the COUNT sheet alone.

Judgments are recorded, not hidden: filter output rather than input is buffered;
hash join's build state is retained while current probe batches remain outside
the scoped map; finite literal filters and bounded substring lengths propagate
value-width constraints. Default temporary-file support differs from the four
sheets even when no spill executes. D means missing bounds, not impossibility.

The offline Rust reporter adds no gate test and changes no existing test. Its
binary has test=false; the existing gate commands remain unchanged. Its source
is declared as an additional build input. No new workload plan or measurement
is made. A single gate execution follows the report commit. Its outcome will
be recorded in the PR and working-copy handover. On failure, stop without a
fix or retry. No gate memory figure is retained as study evidence.

## Stage 1 preparation

- Four permitted tiny correctness/plan checks passed: 48 rows, 19 groups,
  measurement disabled. No sampled or predicted-size query has run.
  No predictions are frozen yet.
- A separate diagnostic is planned. Historical frozen harnesses, derivations
  and checkers stay unchanged. Library admission, the pressure adapter and
  existing Lean files are outside the mutation scope.
- Source boundary: DataFusion 55.2.0 `MemoryPool` exposes `grow`, `try_grow`
  and `shrink`. A nonzero `MemoryReservation::free` calls `shrink`; a zero-byte
  free makes no pool call. The callback cannot identify whether its caller
  was `free`, resize, explicit shrink or drop. Records must label the actual
  pool effect, not invent that caller.
- A synchronous read of the existing counting allocator still has an
  unsettled-byte bound. Decision-point readings do not make that uncertainty
  vanish and are not atomic snapshots of pool, allocator and kernel charge.
- The proposed trace buffer is preallocated. Logging must not allocate or
  change the delegated result inside a pool callback. A parity test must state
  exactly what admission equivalence it exercises; no universal absence of
  physical observer effects is assumed.
- The existing pressure-guard rule must be included in the capacity check.
  Physical footprint fitting the cgroup and reservation fitting the inner
  pool were insufficient for the previous B16M attempts.

### Preparation validation

- Diagnostic lives in a new example binary, `program_probe`. Historical
  harnesses remain unchanged. `decision_trace` is diagnostic-only support.
- Eight diagnostic unit tests passed. The parity test failed under a deliberate
  one-byte delegation fault and passed after restoration. The initial sandbox
  build-lock failure was not a test execution; it was resolved through normal
  tool approval for the shared Cargo target.
- Three read-only checker tests passed, including rejection of missing values,
  duplicate baselines, broken event order and incorrect pool effects.
- Native Linux build and all four tiny checks passed. The repository's ten-task
  gate passed. No memory-series attempt is hidden inside that gate.
- Derivation: docs/teardown-derivation.md. Predictions and 39-attempt schedule:
  docs/teardown-prediction.md. Checker: docs/evidence/program-stage1/analyze.rs.
- Source cannot predict absolute process allocator counts after each drop.
  Named buffer sizes are separate exact predictions. Counter intervals and
  unknown metadata remain explicit. Physical settlement is a finite-window
  observation, not a promise that no later change occurs.
- Nonzero free effects are observable as shrink. Zero free and the caller's
  method identity are not visible at the MemoryPool boundary. This limitation
  blocks the literal instrumentation requirement. It must not be silently
  replaced with a pool-effect-only requirement.

## Historical stop: Stage 1a observation boundary (resolved below)

The source check establishes a mismatch with the requested instrument contract.
DataFusion 55.2.0 `memory_pool/mod.rs`, MemoryPool 188–228, has no free method.
MemoryReservation::free 393–398 calls pool.shrink only when the released size
is nonzero. A zero free has no observable pool event. Explicit shrink,
smaller resize and drop can produce the same callback as a nonzero free.

The current diagnostic records every actual pool effect, with synchronous
allocator readings. It cannot record every free invocation or identify its
caller. The user prohibited patching DataFusion. Accepting this narrower
observation contract needs a decision not supplied by the program prompt.
The source limitation had been noted during preparation, but preparation
continued before it was recognized as a stop condition. No experimental
control or large query ran during that preparation.

**Decision needed:** accept pool-effect records, with nonzero free labelled
shrink and zero free explicitly unobserved; or retain the literal every-call
requirement and specify an authorized instrumentation boundary that exposes it.
No alternative boundary was implemented. No DataFusion code was patched.

The derivation, schedule and checker are **unfrozen preparation**, not an
approved preregistration. No frozen file hashes exist for this stage.
The 39-attempt schedule is not authorized to start under this unresolved
interpretation. Stages 2–4 remain unstarted. The Stage 4 human gate was not reached.
See docs/teardown-result.md for the stop report. Resume from this blocked stage,
not from Stage 2. Do not rerun the already completed tiny checks without reason.

## Resumption decision

The user explicitly accepted pool-effect coverage. This resolves the prior
Stage 1a stop; the historical stop above is retained as history, not current
status. No sampled or predicted-size query preceded this decision.

- Rename the instrument and records to pool-effect readings.
- Record grow, shrink, refused requests, registration and unregistration.
  The pinned interface exposes both lifetime callbacks. Each record includes
  the allocator count and its uncertainty bound at that instant.
- Nonzero free is reported as shrink. Zero-byte free is **not observable**,
  never inferred. Callback caller identity is **not observable**.
- Attribute completion, error or cancellation from experiment design/outcome,
  not from the callback. Carry all three limits into the Stage 1 report and
  every datasheet using these records.
- Keep “verify event visibility before freezing” in the Stage 2 procedure.
- No instrumentation inside DataFusion. No existing production or Lean edits.

### Resumption validation before freeze

- Nine diagnostic unit tests passed on both native Linux and the Mac. The new
  lifecycle test observes register/unregister, waits for the final split handle,
  and checks that a zero free produces no reading.
- Three read-only checker tests passed. Complete runs must have matching
  registration/unregistration coverage and the intended release-path label.
- The four earlier tiny SQL checks were not repeated. No sampled query has run.
- Fresh capacity and allocator environment: evidence/program-stage1/resumption/.
  Native example SHA-256:
  `90243ccf2e4565f1a8e2452bf48ee7b6e70697e68507cd60df817886a5c3da6c`.

## Stage 1 preregistration

Derivation, predictions, checker and diagnostic were frozen and pushed in
`ee9ddecdabb9aab438225040a90ddad0be43e9e4`, before any sampled query.
The manifest `docs/evidence/program-stage1/frozen-files.sha256` records all
13 frozen inputs. All hashes were checked after the push.

| Frozen artifact | SHA-256 |
|---|---|
| docs/teardown-derivation.md | ed71a7d263fb0cbda91ced8de92d6f032227266eba8040e489e55416ba5182fd |
| docs/teardown-prediction.md | 1c55a75b89e73db409384d942a1d6a78e25dc2d63a3b072be45cf6ee81b69bd6 |
| docs/evidence/program-stage1/analyze.rs | 8c9d7c11e1f94cdd7d6551e121ea563b35b0ea2451b7db80ba72b24416099389 |

The native binary hash is in the resumption validation above. Its two changed
source hashes match the frozen manifest. There are no retries, replacements or
changes to selection after this freeze. The first failed control stops the
program, including the remaining control attempts.

## Stage 1 controls

Control attempts 1, 2 and 3 completed once each. The frozen checker passed each:
exact full Int64 reservation sequence, the 31,522,816-byte pre-growth value,
one Single aggregate, 16,777,216-byte result buffers, required phase readings
and register/unregister coverage. Intended and observed path: completion.
Raw evidence and analysis are in `evidence/program-stage1/control-r{1,2,3}/`.
All process and checker exit codes were zero. No replacement attempt ran.

The ten-task gate passed on the frozen code. A verification during concurrent
documentation preparation found a tree mismatch, not a failed test. A new
input-matched cached receipt verified the stable preregistration checkout.

## Stage 1 Int64 teardown progress

All twelve scheduled teardown attempts for COUNT and COUNT+SUM completed:
1M and 8M groups, three attempts for each shape/size. Frozen checker exit zero
for each. Output buffer capacities matched all twelve exact predictions.
No refusal, kill, timeout or replacement. Paths: completion in every attempt.
Raw evidence is in `evidence/program-stage1/teardown-{count,sum}-g*-r*/`.

Net allocator result-drop readings repeat per configuration. Their lower-bound
comparison with the named payload is **undecided** because the counter interval
crosses the predicted component, despite the exact Arrow capacity match.
Input-payload lower bounds are supported. Cgroup fall and finite-window
settlement vary. No cgroup point prediction was made.

Fixed Utf8 subsequently completed all six scheduled attempts. Its exact output
capacities matched: 29,360,128 bytes at 1M and 234,881,024 at 8M, three times
each. Result-drop lower bounds remain undecided within counter uncertainty;
input-payload lower bounds are supported. Cgroup falls and settlement vary.
No refusal, kill, timeout, missing channel or replacement occurred.

Varying Utf8 also completed all six scheduled attempts. Exact output capacities
matched: 46,137,344 bytes at 1M and 369,098,752 at 8M, three times each.
All 24 teardown result-drop net lower bounds are undecided under counter
uncertainty. All 24 input-payload net lower bounds are supported. The direct
capacity checks are separate exact observations. All 13 frozen hashes still
match. No refusal, kill, timeout, missing channel or replacement occurred.

All six cancellation attempts then completed at their exact frozen triggers.
Each retained one Single aggregate; its input node was StreamingTableExec as
declared. COUNT trigger R=369164288; varying-string trigger R=838984864.
At aggregate shrink and unregister, query R was zero. Whole-process H was
419500288 for COUNT and 922882240 for varying strings, in each of three runs.
The respective ±196608 intervals contain the source-derived named state
419495944 and 922877960. Attribution is cancellation by experiment design.
Unregistration did not establish buffer destruction. Net whole-process drop
lower-bound tests remain undecided; input-payload lower bounds are supported.
No refusal, kill, timeout, missing channel or replacement occurred.

All six capacity-boundary attempts completed. Three at G=1048576 retained
16777216 bytes of output buffers. Three at G=1048577 retained 33554432.
All exact predictions and reservation sequences matched. Result-drop net
lower bounds remain undecided; input-payload lower bounds are supported.
The 39-attempt schedule is finished. No refusal, kill, timeout, missing
channel or replacement occurred. All 13 frozen hashes still match.
Never re-execute an existing attempt directory, including a partial one;
its presence is an attempt record even if a later summary is missing.
Existing raw files are not scratch output.

## Stage 1 closure

All 39 committed analyses were reproduced byte-for-byte by the unchanged
read-only checker. The 13 frozen files still match. SHA256SUMS records the
raw evidence, preparation, checker and analyses; every entry verified.
No measurement was repeated during this validation. The complete per-run
and per-drop report is docs/teardown-result.md. Plain-language findings are
in docs/gap-explained.md. No prediction was contradicted. Source cannot
predict all-process after-drop counts or physical page-return timing.

Procedure change: establish event visibility before freezing. Preserve the
three accepted boundary limits in all datasheets. Registration and
unregistration are visible but do not establish destruction of all buffers.
Stage 2 is clear to start. No further Stage 1 attempt is authorized by its
completed schedule.

## Stage 2 closure

Four standalone datasheets record source conditions, formulas, kinds, evidence,
birth/handoff/teardown coverage and all three accepted pool-effect limitations.
Procedure v2 includes event visibility before freeze, governor-aware capacity,
judgment alternatives, stopping rules and the prior per-shape record as an
appendix. No new runs. Historical completed supported predictions total 54:
COUNT 21, COUNT+SUM 12, fixed Utf8 12, varying Utf8 nine. The three B16M
refused prefixes remain full-run undecided. The initial COUNT ratio test and
smaller limits are distinguished from the later residual test and raised limits.

Stage 1 exact-commit gate: ten tasks passed; 187 declared inputs verified
against c47a0e644939 in the clean verification worktree. Frozen artifacts and
raw evidence remain unchanged. Stage 2 is documentation only. Source quantities
and empirical tolerances remain distinct; no datasheet is promoted into an
all-times whole-process bound. Stage 3 may use explicitly assumed valid
datasheets, not claim those assumptions were established by measurements.

## Stage 3 stop: transferred bytes do not transfer equal coverage

No measurement ran. Choices were recorded and pushed in 935b0e1 before proof.
New namespace PeakContractV2 and directory peak-contract-spec leave all old
Lean files unchanged. The first model fragment checks the literal
byte-preserving transfer branch with fixed positive integer factors.

Lean proves this concrete counterexample: L=1, M=s=0; register A(k=1) and
B(k=2); grant A P=1; A holds one byte; atomically move that byte and P=1 to B
and retire empty A. Ledger charge becomes two, violating authorization.
B can then hold two bytes within its envelope, violating conditional safety.
Every forward trace state satisfies the envelope. The reverse factor order,
with L=2 and A holding two bytes against P=1, immediately breaks the receiver's
envelope when that P and memory move to B(k=1).

The source and proofs build on Lean 4.35.0 / Std, with no dependencies and an
empty-axiom-dependency audit over the entire namespace. A deliberately false
expected charge failed; restoration passed. The new gate task includes every
Lean input. No weakened transfer theorem or new compatibility rule was added.
See docs/contract-model-v2-report.md for interpretation, exact claims and traces.

This triggers the program's false-obligation stop rule. Do not continue to
the general rational model, guard comparison, replay, design note or later
implementation. The required decision is what commitment/coverage transfers
between consumers with different fixed factors. Keeping sender commitments
until destruction is a different allowed branch, not proof of this branch.
Stages 1 and 2 are closed and must not be rerun. The Stage 4 gate was not reached.

Final proof validation: the eleven-task gate passed at c4d28c6e6fd6.
Exact-commit verification checked 195 declared inputs in the clean verification
worktree. The new peak-contract-check task executed; ten unchanged tasks reused
input-matched passes. Receipt and verification are committed under
docs/evidence/program-stage3/gate-c4d28c6*. No new query experiment was run.

## Stage 3 resumption and closure: re-cover, no moved commitment

The user supplied the missing decision: retain attribution or re-cover at the
receiver's own terms, with an atomic final-ledger check and empty-giver retirement.
This resolves the historical stop above. The old model and traces are unchanged.
Choices for rational factors and rounded charge were pushed in d35cfe0 before proof.

New recover-contract-spec proves rounded-charge authorization, exact-envelope
conditional safety, re-cover/retain envelope preservation, minimal receiver peak,
same-state detection, exact retirement charge, holdings conservation and peak
monotonicity. The forward example is refused; reverse is granted with rise two.
Retirement-on-unregistration breaks the ownership envelope before a subsequent
grant can make true charge exceed the limit. Zero holdings remains a hypothesis.

The current guard model follows saturating observed room minus margin minus
outstanding promises. It proves the positive-request budget and a sufficient
coverage bridge for scaled safety. Concrete traces show a safe ledger grant
that the guard refuses and a guard grant that fails scaled future coverage.
Zero/infallible bypass and sequential inner-pool rollback are explicit.
These requested counterexamples do not refute the new re-cover invariant.

Std-only Lean build passes with declared standard foundations and no proof
placeholders or new axioms. The dependency audit was not widened after detecting
Classical.choice in convenience proofs; constructive proofs replaced them.
Removing the candidate-ledger check made the authorization proof fail;
byte-identical restoration passed. No query measurement or production edit.
Stage 4 may now use existing traces, retaining unknowns instead of reconstructing
unrecorded events or observations. The next stop is the human gate.

## Stage 3 validation receipt

The twelve-task gate passed on 175a448fac5b. Exact-commit verification checked
206 declared inputs in the clean verification checkout. The receipt and its
verification text are in docs/evidence/recover-model/gate-175a448.*.
No existing Lean file or production source changed. The new rounding model
allows only the declared standard foundations propext and Quot.sound; it
does not add axioms or accept Classical.choice. Prior audits stay unchanged.

## Stage 4 closure and human gate

Replay interpretation and Rust analyzer were committed and pushed in ed21266
before analysis. No new query run occurred. Source inputs are that commit's
canonical trace blobs and three unchanged raw archives. Results are in
docs/evidence/program-replay/results.json; every attempt is listed in
docs/replay-result.md. Source commit and excluded non-measurement logs are
recorded. The analyzer exited 4, with its warning preserved: coverage is partial.
One damaged group-count trace remains malformed, not silently repaired.

There are 208 measured attempts, including 39 complete pool-effect streams.
Both ledger comparisons accept all requests in those 39 recorded paths.
Thirty-three paths complete; six are deliberate cancellations, not evidence
of counterfactual completion. Numerical replay of the present guard is unknown
without its call-time kernel observation. Older prefix-only logs are not a
complete decision stream. These limits are reported as the Stage 4 task permits.

All 39 instrumented traces exceed factor-only s=0 charge beyond counter bounds
at some point. Maximum point excess: 1434412 bytes before first query growth
in varying Utf8 8M r3, with summed counter bound 196608. This is whole-process
growth H, not isolated aggregate memory. It refutes a factor-only all-times
H bound, not the conditional proof or the earlier tolerance at a different
witness. No residual constant is selected. The capacity-boundary cost reaches
99.4597% over recorded H maximum; it is retained without tuning.

The proposed rule, adapter requirements, unchanged default, measured costs,
unknowns and later refutation tests are in docs/admission-design.md.
The plain-language update is in docs/gap-explained.md. No new datasheet claim
or enforcement design was silently substituted for missing evidence.

Validation: four replay unit tests pass; formatting and Clippy pass. A deliberate
one-byte allowance fault made two tests fail, then byte-identical restoration
passed. The first fault-test invocation was blocked by the shared Cargo cache
sandbox; it ran normally after tool approval. This was not a measurement retry.
The renderer only turns existing JSON into tables. The required gate now also
covers its source. Existing frozen experiment artifacts remain unchanged.

Procedure change: separate complete decision coverage from periodic samples,
peak overcharge from all-times coverage, and a numerical s=0 benchmark from
a justified contract. Do not infer retirement or kernel observations.
No next stage is authorized. **Stop at the human gate.** A human must decide
whether to authorize a separate opt-in prototype and the next frozen tests.

Closure validation: all 13 gate tasks passed at 879e78cc34ef. The replay task
executed; 12 unchanged tasks reused input-matched passes. Exact-commit
verification checked all 211 declared inputs. The receipt and verification are
saved under docs/evidence/program-replay/gate-879e78c.*. All 13 Stage 1 frozen
artifact hashes still match. No production or existing Lean diff from 27d09b9.
The factor-only H finding does not establish an excess over charge plus M;
assigning residual process bytes between query slack and background is unresolved.

## Stage 5 authorization and retirement-design stop

The user authorized a separate opt-in experimental mode, with the present
behavior unchanged by default. Exactly four datasheet shapes, one query at a
time, rounded factor times kept peak plus explicit measured s, retain only,
zero-held retirement and pre-engine input byte validation. A fixed experiment
schedule must be frozen and pushed before measuring. No re-cover, concurrency
feature, second consumer or outside review is authorized.

Step a is written in docs/experimental-admission-plan.md and
docs/experimental-retirement-design.md. The proposed s is 2097152 bytes:
the recorded startup excess 1434412 plus counter bound 196608 gives 1631020;
rounding up to MiB is explicitly a judgment, not a source bound. It remains
separate from M. Input grants belong to the one query; the freeze must not
silently reuse a post-input baseline as if input were a second consumer.

The host result interface was inspected read-only. It exposes cloneable Arrow
owners and has response buffers that can outlive the original result. A plain
wrapper around a borrowed RecordBatch cannot enforce retirement: clones escape.
Arrow's custom buffer owner could address that alternative but requires unsafe
construction. No unsafe-code safeguard was relaxed. No host code was changed.
Private host source references remain in the local handover, not public docs.

Proposed safe design: opaque execution/result owners share one query lease.
No raw Arrow owner escapes. Owned state is destroyed before the final lease
retires. Cancellation, error and retained output keep that same lease. This
changes the host-facing result ownership contract, so the user's explicit
point-6 approval condition applies. A Savu-only closed runner could test the
design while deferring host integration, but that boundary is stated for
approval, not silently substituted for compatibility with the existing API.

**Stopped before step b.** No implementation, frozen predictions, sampled
controls, measured attempts, retries or new runtime dependencies. Existing
Stage 1–4 results and frozen artifacts are unchanged. The requested decision
is whether to approve this opaque ownership contract for a Savu-only first
implementation with host integration deferred, or revise the design.

## Stage 5 point-6 decision and implementation preparation

The user approved opaque execution/result handles in Savu only. A shared query
lease must cover completion, cancellation and error until every owner is gone.
No public handle may expose a cloneable Arrow owner. Sink allocations belong to
the caller and are not covered. The approved s is 2097152 bytes, separate from M.
Custom Arrow owners and copy-out with re-cover are documented deferred alternatives.

The isolated unpublished experiments/retained-query package leaves the released
library, pressure adapter, existing Lean files and all frozen harnesses unchanged.
It uses existing dependency versions, not a new release dependency. Its closed
fixture runner accepts only the four named profiles/settings and checks the
physical path. The original default has no new execution path or option enabled.

Policy tests cover integer rounding, overflow, refusal rollback, monotone peak,
two requests racing for one grant, registration exclusion and retained lifetime.
Opaque results validate every key/count/sum and write only to a supplied sink.
Eight compile-fail checks prevent raw batch/schema/private-field/inner access.
Adding a batch getter made a compile-fail test fail; moving the result lease
before its batches made the retirement test fail; a one-byte allowance fault
made the refusal test fail. All faults were restored byte-for-byte.

Retirement requires zero current reservation and zero live watched input/result
array owners. It reads the allocator before removing the old charge. Cancelled
and error owners keep the lease; unregister does not retire. Named buffers and
administrative residual memory are distinguished in the retirement design.
No sampled or predicted-size query has run in this preparation. Only 48-row,
19-group correctness fixtures have executed, with measurement disabled.

## Stage 5 freeze and completed schedule

Stage 5 freeze: 92c13fb1812168bee4bff6cb61feaaf41111cc3a was committed and
pushed before any sampled control or experimental attempt. Implementation is
68aa461; 3a2fe16 corrects gate input declarations without changing implementation.
Prediction SHA-256: 8f3a4fbfca6dc2113fec32b5fbf48f94f5d845b6c16a38c10af3760b7cd4644d.
Checker SHA-256: 89c30f1cf2d4f52615bdcc8a2f679a0628f958a5b98a8a3a9ca473d98bc118b7.
Schedule SHA-256: e544744db9fc2a828a876cb060ce4f02a8f93a500456bb5fe592a77111d7ba2c.
The full manifest and rebuilt native binary hashes are committed under
docs/evidence/experimental-admission/preparation/. Frozen files must not change.
The scheduled attempts are three present-guard controls followed by three each
of varying strings 16M, oversized input refusal, both capacity boundaries and
COUNT cancellation at 8M. No measured attempt had started when this entry was
written. Native tests and tiny unmeasured fixtures passed. A preliminary archive
used the previous commit after a commit command failed; its build stopped with
an absent manifest before any query. That preparation error is recorded, not
counted as a measurement or control. The gate also caught undeclared task inputs;
the declarations were fixed before running the complete gate.

The schedule completed all 18 attempts once. Three present-guard controls passed.
All 15 experimental verdicts are supported: nine correct completions, three
pre-engine byte refusals and three deliberate cancellations. No retries, tuning,
kills, timeouts, unexpected refusals or above-charge pool-effect readings.
Every exact predicted peak grant, charge and completed output capacity matched.
Every retirement recorded zero current reservation and live watched arrays.
All retirement counter intervals are inside the frozen ±2097152-byte range.
No frozen file changed; the manifest check passed after the runs.

Raw stdout/stderr, process exit, checker exit and per-attempt analysis are under
docs/evidence/experimental-admission/. The per-run report is
docs/experimental-admission-result.md. This includes partial-path labels for
refusal/cancellation and the cost of keeping the input-inclusive peak.
No contradicted prediction required a post-mortem. No s or factor was tuned.

Before controls, clean verifier run
4a33673d645aa6cabf7c5ddf4c6d79f57790e090a9474186d7e59071511f5563
passed all 14 gate tasks and verified 236 declared inputs against 3a2fe16.
Native tests passed 13 library, three checker, one sampler and eight compile-fail
checks. Source/API/drop-order/admission fault controls are preserved in preparation.
Result commit b371bd3 passed all 14 tasks and exact-commit verification with
236 declared inputs. Run:
ace71171726f8e63b87a4c30bcd87e50127418b2e3c5a3f3c258906b122f7fd2.
The result receipt is retained in .sykli/program/experimental/result-gate.json
in the active worktree. The final documentation-close commit is also checked;
its exact-head receipt is in the clean verifier's .sykli/receipt.json and its
identity is recorded in the final handover and PR description.

**Stage 5 steps a–e are complete. Stop here.**
The isolated unpublished package is not a release dependency. The default guard,
adapter, existing Lean files and host remain unchanged. Deferred/open: host
integration, contractual s, continuous/physical safety, hidden sub-resolution
allocations and large new-mode tests for the other two shapes. No concurrency,
re-cover, second consumer or outside review starts under this authorization.

## Stage 6 authorization and branch provenance

The user authorized a second experimental variant with input and aggregate-query
consumers in one ledger. Input has factor 1. The query keeps its datasheet factor
and measured 2097152-byte fixed part. Retain only, one query, four closed shapes,
input byte bound and no fallback. The first variant and default admission stay
unchanged. No host, existing Lean, pressure adapter or engine edits are allowed.

Starting commit: a813df4fff3fcbd1a30840e1b6e1995cc86e87cc, the current head of
PR #10's feat/flight-control branch. GitHub reports PR #10 already merged; it is
not changed by this continuation. New branch: experimental-input-consumer.
The new draft targets the same base name, feat/pressure-proof, currently at
86142e1e4d947c6b4ba2160719ab4eee52c20fd2. GitHub assigned draft PR #11:
https://github.com/false-systems/savu/pull/11. Bootstrap commit 3d8a258 supplied
the continuation's first diff before creation; no number was assumed.
Nothing in this new continuation is merged, published or deployed.

The program log was read before preparation. The Stage 5 freeze commit
92c13fb1812168bee4bff6cb61feaaf41111cc3a is an ancestor. All nine Stage 5 manifest
entries and all 13 Stage 1 frozen entries verified in the new worktree. Evidence
was inherited by Git ancestry, not copied or recreated. Closed stages and old
attempt directories remain untouched. No Stage 6 freeze or measured attempt exists.

Before coding: derive the input's buffers/capacities and overlapping lifetimes;
classify grant-before-allocation coverage; check the existing multi-consumer
Lean transitions; verify consumer identity at every observable pool effect.
Stop and record any missing hypothesis, observation or required decision.

### Stage 6 source-only stop

The existing constructor holds the entire original and all owned copies at once.
Their varying-Utf8 16M payload is 447999968+448007780=896007748 bytes.
Factor-1 coverage requires input peak plus fixed part to cover at least that
overlap. The unchanged Lean model retains this charge until all input holdings
are zero. Copied input remains alive when the aggregate reaches its final grant.
The aggregate-only charge is ceil(143*1677845664/72)+2097152=3334485068.
With the existing 67108864 margin, total charge is at least 4297601680:
2634384 above 4 GiB, before extra metadata. This is 4131929 above the old
variant's 4293469751 total-with-margin. No lowered shared limit produces the
requested old-refuses/new-completes result under these conditions.

This is derived arithmetic, not a new measured refusal or a new Lean theorem.
The model supports two consumers, but does not reduce a live input consumer's
retained peak when only the original buffer is destroyed. No new transition,
constructor, attribution change or input fixed part was silently selected.
The stage stops for a decision about the retained construction peak.

Documents: input-consumer-derivation.md, input-consumer-prediction.md and
input-consumer-result.md. Prediction status: **not frozen**. No new checker,
schedule, source-hash freeze, attempt directory or measurement. Predictions
a–f are not attempted; b's requested separation is source-incompatible under
the unchanged construction. Full input cooperation is unverified: payload
factories are grant-first, but schema/registration overhead can precede grants.
No complete numerical input step is established.

Preliminary visibility finding: the first variant's combined records omit
consumer identity; the existing Stage 1 pool-effect wrapper exposes it.
No two-account mapping or sampler synchronization has been validated. No
missing identity is reconstructed. All frozen files and earlier costs stay
unchanged. Required repository gates may run existing unmeasured unit fixtures;
they do not execute the blocked Stage 6 experiment or repeat any attempt folder.

Validation: stop-report commit 97da88af62963e10f21002793d00821c1d80fdf6
passed the 14-task repository gate and exact-commit verification of 236 inputs.
Run e4f3a944e12e67dc517fbf9a069064969d26397a3807f8d81ef399974263f565.
The changed program log caused existing retained-query tests to execute; other
tasks reused input-matched passes. No new test or measured experiment was added.
The receipt is retained locally at .sykli/input-consumer/stop-gate.json in the
new worktree. Both frozen manifests still match. The final documentation head
also receives exact-commit verification, recorded in the handover and draft PR.

## Current stop rules

### Stage 6 resumption decision

The user selected: "Keep the rule; revise prediction (b) to allow the derived
refusals." The historical negative derivation above remains intact. It does not
authorize shrinking a live peak, changing input construction, re-cover or
re-attributing input memory. Prediction b no longer requires an admission split.
Resume from the remaining source and visibility checks, then implementation,
validation and a new frozen schedule. No closed stage or existing attempt repeats.

### Stage 6 implementation preparation

An isolated unpublished package, experiments/input-consumer, implements the
two-account comparison. Original admission, pressure adapter, host, Lean files
and experiments/retained-query are unchanged. Its unified diagnostic mode is
checked against the original policy source over all four factors and three
limits. This is tested decision parity, not proof of identical observer overhead.

Input s=196608 is a measured startup candidate. It is separate from query
s=2097152 and margin=67108864. Both accounts retain peaks until the shared
opaque session ends. Input retires before query. Weak watchers are cleared
before readings because they otherwise retain allocation headers.

The new policy records consumer IDs and explicit roles. The identity test checks
registration, successful growth, refusal, shrink and unregistration. Unsupported
infallible growth is recorded then rejected. A zero-byte free stays unobservable.
Tests cover summed registration, two consumers racing for one grant, retained
peaks, original-rule parity, inner refusal, lifetime and input-owner escape.
All fixtures use 48 rows / 19 groups or smaller, with measurement disabled.

Deliberate faults failed their assertions. Two initial fault-runner checks
stopped because a second cleanup panic prevented the usual FAILED summary.
Their assertion failures and abort logs remain in preparation/faults and
preparation/faults-authorization. The identity test now releases its diagnostic
mutex before asserting. Remaining faults and four input API escape mutations
failed normally; restored tests passed. These are unit checks, not retries of
any measured attempt. No sampled run or control has started.

### Stage 6 prospective freeze

Derivation: docs/input-consumer-derivation.md. Predictions:
docs/input-consumer-prediction.md and preparation/predictions.json. Checker and
schedule: experiments/input-consumer/src/bin/check.rs and schedule.rs. The text
schedule has 33 attempts: three controls, then five cases with three unified
and three split attempts each. Frozen file/source hashes are in
docs/evidence/input-consumer/preparation/frozen-sha256.txt. Native binary hashes,
versions and capacity are in native-preflight.txt. The freeze commit is
8938270376a81b81af380d308f8ff75ffd4c6593. Its push was confirmed against
PR #11's remote head before launching the schedule. All 22 entries verified.
Manifest SHA-256: 802976a94e21440b9a1c9d8371762dd50caa5ca3c1bd44618ac40251c956609d.
No sampled run preceded that push. Next: the one schedule, controls first.

Gate d78781b: 15 tasks, 265 inputs; run
30d4f1f5e680948ebdfd50f7c1dfbf5460e79e64e49c2d0ea8ca1b745cd386be,
verified against that commit. Native binaries were rebuilt from acac35e; the
subsequent change only fixed gate input declarations. Native 22 library,
three checker and 12 compile-fail checks passed. Free memory was 5765308416
bytes, total 6198554624, no swap. No sampled query preceded this freeze.

The original nine Stage 5 frozen file hashes still match. No admission library,
adapter, existing experiment or Lean file changed. Metadata inventory was
extended during implementation preparation, not completed entirely before
coding as requested. This procedural shortcoming is disclosed in the derivation.

### Stage 6 results and closure

The one 33-attempt schedule finished. Every attempt has its own directory under
docs/evidence/input-consumer. schedule-complete.txt records completion. No retry,
replacement or tuning occurred. All three present-guard controls passed, including
R=31522816 and the exact reservation sequence. All 30 experimental checker exits
were zero. Fifteen queries completed, nine refused at their predicted request,
and six cancelled at the frozen reservation trigger. Refusal and cancellation
observations are partial, not completed-query peaks.

At 4 GiB, unified varying-16M completes with charge 4226360887. Split refuses
469762048 at charge 3299786953. At a 3 GiB ledger limit, both refuse 268435456;
attained charges are 2760218622 and 2766644312. This supports the user's revised
prediction b, not the initially impossible admission separation.

Unified capacity charges stay 578514125. Split query charges are 105283584 and
142752700, a difference of 37469116. Total split charges are 363577344 and
401046460. The capacity predictions and result-buffer capacities matched all
12 attempts. Cancellation charges and clone retention matched all six attempts.
All 45 retirement intervals fit [-2097152,+2097152]; input retires before query
in split. No nominal live reading exceeds its total charge.

Prediction e needs a qualification. Every split input-only nominal reading fits.
The new baseline already includes the sampler thread: baseline and later bounds
are both 131072, summing to 262144. Input s remains the frozen 196608 candidate.
Worst input nominal excess is -196608; worst upper excess is +65536 in each split
run. Thus nominal coverage is supported, but error-bounded coverage is undecided.
The frozen checker rejects nominal excess; it does not prove this stronger bound.
The report retains that distinction. No candidate, tolerance or frozen file changed.

The result report has 33 per-run tables. It includes both pool-effect and sampled
extrema, individual charges, unregistrations, retirement bounds and partial-path
cost comparisons. The ordinary sampler again sees more than pool callbacks.
The four datasheets change only their input sections. Earlier 37%–126% cost
observations remain on record. This removes an underived multiplier; it is not
presented as an optimization. Present admission, adapter, first variant, host,
DataFusion and existing Lean files remain unchanged.

Closure checks: 22 current frozen entries, nine Stage 5 entries and 13 Stage 1
entries still match. The implementation gate at d78781b passed all 15 tasks.
Git's whitespace diagnostic flags the original plan-printing stderr logs for
their terminal blank line. Raw evidence is preserved byte-for-byte; handwritten
document diffs pass that check. No gate, checker or evidence file was weakened.
The final closure commit receives an exact-commit gate before the final report;
its receipt is kept by Sykli and identified in the working-copy handover.
Open problems: contractual fixed parts, continuous/physical safety, stronger
input coverage, complete ownership proof and host integration. No next stage
starts. No evidence was averaged, replaced or silently treated as complete.

Stop the whole program on a failed control, a false stated proof obligation,
a missing material decision, or a blocked stage. Record the evidence and stop
reason here. Do not replace a failed attempt or edit frozen files. The latest
bounded first-version scope and Savu-only ownership design are authorized;
concurrency, re-cover, consumer types beyond the input and outside review are
not authorized. Stage 6 is closed with the uncertainty stated above. Nothing in
this continuation is merged, published, deployed or posted upstream.
