# Retained-query admission: frozen experiment results

## Observed

All 18 scheduled attempts ran once, in the frozen order. The three present-guard
controls passed. All 15 experimental checker verdicts are supported: nine
completions, three pre-engine input refusals and three deliberate cancellations.
There were no unexpected refusals, kills, timeouts, retries or tuning.
Every process exit matched its expected outcome. Every checker exited zero.

The [prediction](experimental-admission-prediction.md), checker, schedule and
source hashes were frozen and pushed in
`92c13fb1812168bee4bff6cb61feaaf41111cc3a`, before the first control.
Implementation source is `68aa461`; `3a2fe16` corrects gate inputs only.
The freeze record was pushed in `04e5165`.
All hashes in [the manifest](evidence/experimental-admission/preparation/frozen-sha256.txt)
still match after the schedule. Frozen files were not edited.

The experiment is an isolated, unpublished package. Present admission and the
pressure adapter are unchanged. The host and existing Lean files are unchanged.
This is experimental cooperative admission, not an OOM shield.

## Conditions and coverage

Linux aarch64, Rust 1.97.1, DataFusion 55.2.0 and the frozen dependency graph.
Each attempt ran alone in a 4 GiB, zero-swap cgroup, with a 3 GiB inner pool,
64 MiB margin, 2 MiB measured candidate s and a 300-second timeout.
Inputs have 16000000 rows, owned 8192-row batches, one partition and no temporary
files. The single-batch rejection intentionally violates the input byte bound.
The recorded preflight had 5784047616 bytes available.

The opaque result validates every key and value, then writes to std::io::sink.
Sink-owned allocations are the caller's and are outside the query lease.
The measured completion paths use one Single hash aggregate with a DataSourceExec
leaf. Cancellation uses the declared gated streaming leaf, not a clock trigger.
Each engine-execution attempt's stderr.log records the plan. The pre-engine
refusals record the rejection instead.

**New-mode baseline:** the Baseline pool-effect reading precedes registration and
all input allocation. Its pool count is zero. H=A−A0 includes whole-process
growth, including input, not just aggregate storage. Each recorded A0 is zero
with a 65536-byte counter bound. This is a bounded counter reading, not a claim
of an allocation-free process. The sampler has its own baseline; it is not
substituted for A0.

Pool-effect readings record synchronous grow, shrink, refusal, register and
unregister effects, plus explicitly named lease milestones. Nonzero free appears
as shrink. Zero-byte free is **not observable**. Callback caller identity is
**not observable**. The intended release path comes from the scheduled experiment,
not from inference from a callback. No engine-internal instrumentation was added.

The ordinary sampler has a nominal 5 ms interval. Its extrema are sampled observations, not
continuous peaks. A cgroup maximum and allocator maximum need not occur together.
No exact call-time cgroup reading is claimed.

## Present-guard controls

These controls use their unchanged **post-input** baseline. Their H is therefore
not directly comparable with the new-mode H. All reproduced the complete frozen
reservation sequence, including the known R=31522816 point, and held
16777216 output-buffer bytes.

| Attempt | Outcome | Sequence / known R / output capacity | Sampled maximum H | Sampled maximum memory.current | Verdict |
|---|---|---|---:|---:|---|
| [control-r1](evidence/experimental-admission/control-r1/analysis.json) | correct | match / seen / match | 70518270 | 209260544 | supported |
| [control-r2](evidence/experimental-admission/control-r2/analysis.json) | correct | match / seen / match | 70518270 | 209518592 | supported |
| [control-r3](evidence/experimental-admission/control-r3/analysis.json) | correct | match / seen / match | 70518270 | 208506880 | supported |

## Experimental attempts, individually

All values below are bytes. P is the largest recorded query reservation.
Q=ceil(nP/d)+2097152 is its kept charge. The table's allocator column is the
ordinary sampler's absolute allocator counter maximum. A0=0 in these records,
so its point value also equals baseline-relative sampled growth.

**Refusal and cancellation rows are partial query paths.** Their maxima describe
only the attempted prefix and cleanup. They are not full-query peaks and do not
establish counterfactual completion. The checker's full_observed_path field means
the declared diagnostic path ended with its expected outcome and retirement;
it does not turn a refusal or cancellation into a completed query.

| Attempt | Outcome | Recorded P maximum | Recorded Q maximum | Maximum pool-effect H | Sampled allocator maximum | Sampled cgroup maximum | Above-charge effects | Verdict |
|---|---|---:|---:|---:|---:|---:|---:|---|
| [varying-16000000-r1](evidence/experimental-admission/varying-16000000-r1/analysis.json) | correct | 2126902020 | 4226360887 | 2294592935 | 2848307591 | 2655457280 | 0 | supported |
| [varying-16000000-r2](evidence/experimental-admission/varying-16000000-r2/analysis.json) | correct | 2126902020 | 4226360887 | 2294592935 | 2848307591 | 2655621120 | 0 | supported |
| [varying-16000000-r3](evidence/experimental-admission/varying-16000000-r3/analysis.json) | correct | 2126902020 | 4226360887 | 2294592935 | 2848307591 | 2655449088 | 0 | supported |
| [single-batch-r1](evidence/experimental-admission/single-batch-r1/analysis.json) | input_refusal | 0 | 2097152 | 0 | 0 | 3985408 | 0 | supported |
| [single-batch-r2](evidence/experimental-admission/single-batch-r2/analysis.json) | input_refusal | 0 | 2097152 | 0 | 0 | 4100096 | 0 | supported |
| [single-batch-r3](evidence/experimental-admission/single-batch-r3/analysis.json) | input_refusal | 0 | 2097152 | 0 | 0 | 4222976 | 0 | supported |
| [boundary-1048576-r1](evidence/experimental-admission/boundary-1048576-r1/analysis.json) | correct | 258097152 | 578514125 | 181363802 | 256468361 | 261083136 | 0 | supported |
| [boundary-1048576-r2](evidence/experimental-admission/boundary-1048576-r2/analysis.json) | correct | 258097152 | 578514125 | 181298192 | 256468361 | 246591488 | 0 | supported |
| [boundary-1048576-r3](evidence/experimental-admission/boundary-1048576-r3/analysis.json) | correct | 258097152 | 578514125 | 181298203 | 256468361 | 260403200 | 0 | supported |
| [boundary-1048577-r1](evidence/experimental-admission/boundary-1048577-r1/analysis.json) | correct | 258097152 | 578514125 | 198075483 | 256205481 | 260931584 | 0 | supported |
| [boundary-1048577-r2](evidence/experimental-admission/boundary-1048577-r2/analysis.json) | correct | 258097152 | 578514125 | 198075472 | 255679721 | 260399104 | 0 | supported |
| [boundary-1048577-r3](evidence/experimental-admission/boundary-1048577-r3/analysis.json) | correct | 258097152 | 578514125 | 198075472 | 256468361 | 261165056 | 0 | supported |
| [cancel-8000000-r1](evidence/experimental-admission/cancel-8000000-r1/analysis.json) | cancelled_at_target | 498212864 | 1114772549 | 548285400 | 690958280 | 679206912 | 0 | supported |
| [cancel-8000000-r2](evidence/experimental-admission/cancel-8000000-r2/analysis.json) | cancelled_at_target | 498212864 | 1114772549 | 548285400 | 690958280 | 680022016 | 0 | supported |
| [cancel-8000000-r3](evidence/experimental-admission/cancel-8000000-r3/analysis.json) | cancelled_at_target | 498212864 | 1114772549 | 548285400 | 690958280 | 679755776 | 0 | supported |

Each exact P and Q matches the frozen prediction. Every live pool-effect reading
through Retirement satisfies the strict point comparison H≤Q. No excess was
discarded because it fell inside a counter error bound. No negative measurement
was hidden or replaced. No post-mortem was needed for a contradicted prediction.

The varying-string result retained 738197504 buffer bytes in each attempt.
The two COUNT boundaries retained 16777216 and 33554432 bytes, respectively,
three times each. Their identical query charges come from the earlier
original-plus-copy input grants, which dominate both query peaks.

The oversized request was rejected before constructing its 128000000-byte batch.
It made no input or aggregate grant. Its observed allocator zero still carries
the recorded error bound; its cgroup used roughly 4 MB. No OOM resistance beyond
this specific pre-engine refusal is inferred.

## Retirement at the final lease

Every experimental attempt recorded one retirement, zero current reservation, and zero live
watched input/result array owners. The old kept charge was still present at
that reading. It was cleared afterwards. Completion, input error and cancellation
all followed this same lease path.

The frozen nominal Hret interval is [−2097152,+2097152]. Every row uses the
recorded baseline bound 65536 and retirement bound 131072: the combined bound
is 196608 bytes. Each resulting interval is wholly inside the nominal range.

| Attempt | A0 | Allocator at retirement | Hret counter interval | Current reservation / live watched arrays | Raw stdout line | Verdict |
|---|---:|---:|---|---|---:|---|
| varying-16000000-r1 | 0 | 371184 | [174576, 567792] | 0 / 0 | 19420 | supported |
| varying-16000000-r2 | 0 | 371184 | [174576, 567792] | 0 / 0 | 18449 | supported |
| varying-16000000-r3 | 0 | 371184 | [174576, 567792] | 0 / 0 | 18380 | supported |
| single-batch-r1 | 0 | 0 | [-196608, 196608] | 0 / 0 | 7 | supported |
| single-batch-r2 | 0 | 0 | [-196608, 196608] | 0 / 0 | 7 | supported |
| single-batch-r3 | 0 | 0 | [-196608, 196608] | 0 / 0 | 8 | supported |
| boundary-1048576-r1 | 0 | 324237 | [127629, 520845] | 0 / 0 | 2846 | supported |
| boundary-1048576-r2 | 0 | 324237 | [127629, 520845] | 0 / 0 | 2980 | supported |
| boundary-1048576-r3 | 0 | 324237 | [127629, 520845] | 0 / 0 | 2929 | supported |
| boundary-1048577-r1 | 0 | 324237 | [127629, 520845] | 0 / 0 | 2841 | supported |
| boundary-1048577-r2 | 0 | 324237 | [127629, 520845] | 0 / 0 | 2893 | supported |
| boundary-1048577-r3 | 0 | 324237 | [127629, 520845] | 0 / 0 | 2849 | supported |
| cancel-8000000-r1 | 0 | 393155 | [196547, 589763] | 0 / 0 | 3929 | supported |
| cancel-8000000-r2 | 0 | 327545 | [130937, 524153] | 0 / 0 | 3867 | supported |
| cancel-8000000-r3 | 0 | 327545 | [130937, 524153] | 0 / 0 | 3838 | supported |

The capacity-boundary 1048577 r1 trace is a concrete clone-lifetime witness.
At ResultHeld and OriginalHandleDroppedCloneHeld, pool reserved is zero,
allocator bytes are 33879104 and charge is 578514125. At Retirement, allocator
bytes are 324237 and the old charge remains. Only LastResultHandleDropped
records live=false and charge=0.

Cancellation r1 shows why unregister is not retirement. At an earlier Unregister,
the allocator still records 548189008 bytes and charge remains 1114772549.
After execution state is destroyed, CancelledCloneHeld still has that charge.
Only the final cancelled clone's destruction retires the lease.
Release-path attribution comes from the cancellation experiment.

Weak owner checks do not enumerate every internal allocation. The counters
cannot identify particular buffers or exclude leaks below their resolution.
Lease and watcher bookkeeping still exists at the retirement reading.
These are positive tests of the stated lifetime design and empirical interval,
not a proof that every process allocation or physical page is gone.

## Recorded charge excess, without adjustment

The comparison here is peak Q against the ordinary sampler's maximum H for each
completed experimental query. It includes input grants and s, excludes M, and
uses the new pre-input baseline. It is not the earlier post-input factor-only
comparison. No cost is reduced by changing the factor or allowance.

| Completed attempt | Peak charge Q | Sampled maximum H | Charge above sampled maximum H |
|---|---:|---:|---:|
| varying-16000000-r1 | 4226360887 | 2848307591 | 48.38% |
| varying-16000000-r2 | 4226360887 | 2848307591 | 48.38% |
| varying-16000000-r3 | 4226360887 | 2848307591 | 48.38% |
| boundary-1048576-r1 | 578514125 | 256468361 | 125.57% |
| boundary-1048576-r2 | 578514125 | 256468361 | 125.57% |
| boundary-1048576-r3 | 578514125 | 256468361 | 125.57% |
| boundary-1048577-r1 | 578514125 | 256205481 | 125.80% |
| boundary-1048577-r2 | 578514125 | 255679721 | 126.27% |
| boundary-1048577-r3 | 578514125 | 256468361 | 125.57% |

A sampled maximum can miss a transient allocation. These percentages describe
the recorded comparisons only. A large final charge is not proof of coverage
at every earlier instant.

## Proved or derived

The source formulas and their conditions are frozen in the prediction and
linked datasheets. This series supports their specified query-grant and output
capacity predictions. The tightest ledger value, Q+M=4293469751 for varying
strings, leaves 1497545 bytes below L. Its raw pool maximum fits 3 GiB.

The earlier Lean model proves rounded authorization and conditional safety.
This implementation uses checked integer rounding, an atomic grant decision,
a nondecreasing peak and retain-only lifetime. The tests mirror those transitions;
there is no new theorem equating this Rust execution with the Lean model.

Native validation passed 13 library tests, three checker tests, one sampler
test and eight compile-fail cases. The latter prohibit the tested raw owner,
schema, private field, inner-owner and dereference escape routes.
Deliberate batch-getter, drop-order and one-byte-admission faults each made a
check fail. Restoring the implementation passed. The tiny fixture covers all
four profiles with 48 rows and 19 groups, without sampling.

Before controls, all 14 repository gate tasks passed and verified against
3a2fe16, with 236 declared inputs. Native binaries were rebuilt and their hashes
recorded before freeze. Result commit b371bd3 also passed all 14 tasks and
exact-commit verification, run
ace71171726f8e63b87a4c30bcd87e50127418b2e3c5a3f3c258906b122f7fd2.
The final documentation-close commit receives the same gate. Receipts remain
local under .sykli; the program log and final handover identify them.

## What is still unknown

- The 2 MiB s is a measured candidate, not a source-derived contractual bound.
  The passing retirement interval uses that empirical range.
- Pool-effect coverage does not observe every instant between calls. Sampling
  does not fill that gap or prove continuous physical-charge safety.
- No new sampled COUNT+SUM or fixed-string attempt ran in this schedule.
  Their tiny correctness/ownership tests and historical datasheets are distinct
  evidence, not new large-scale tests under this mode.
- No measured engine-error path beyond the pre-engine byte rejection ran.
  Error-payload destruction has unit-test coverage. Actual engine-panic capture
  was not exercised by this measured schedule or by a dedicated panic test.
- Host integration and response encoding remain deferred. Caller sink memory
  is outside the lease. No raw Arrow interoperability is promised.
- Weak array-owner checks and process counters cannot prove the absence of all
  hidden retained allocations. Exact physical reclamation is not predicted.
- Concurrency, re-cover, a second consumer, arbitrary inputs and unlisted
  plans/settings are outside this version. There is no fallback under its name.
- Unexpected infallible growth fails the closed profile; this is not a general
  MemoryPool implementation for arbitrary engine paths.

## Blocked and stop boundary

No control, scheduled prediction or core authorization check failed. There is
no active blocker in steps b–e. Host integration is an explicitly deferred item,
not a completed integration. The authorized work stops here after reporting.
No new runs, concurrency feature, re-cover, second consumer or outside review
are started. Nothing was merged, published, deployed or posted upstream.
