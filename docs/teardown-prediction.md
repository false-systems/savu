# Stage 1 pool-effect predictions and frozen schedule

The user accepted pool-effect coverage. Nonzero free is recorded as shrink;
zero-byte free and caller identity are not observable. Register and unregister
callbacks are recorded with allocator readings. Path attribution comes from
the experiment design: teardown mode triggers completion, cancel mode triggers
cancellation. A failed attempt is labelled error, not inferred completion.

Freeze this file, [the derivation](teardown-derivation.md), diagnostic and
[checker](evidence/program-stage1/analyze.rs) together. Do not edit them after
the preregistration push. Record the commit and content hashes separately.

## Predictability

All byte predictions below are conditional on the source and path conditions
in the derivation. None is a whole-process OOM bound.

| Quantity | Kind | Prediction or reason |
|---|---|---|
| Int64 control reservation sequence | Exact | Checker enumerates pinned table/Vec capacities after each batch; first value 425984, pre-final-growth 31522816, final 46202880; final release to input-only P0=129048576. |
| Result buffer capacities at 1M/8M | Exact | COUNT 16777216/134217728; SUM 25165824/201326592; fixed Utf8 29360128/234881024; varying Utf8 46137344/369098752. |
| Named input payload released | Exact | Int64 128000000; fixed Utf8 320007816; varying Utf8 448007240 at 1M and 448007764 at 8M. |
| Cancellation reservation at trigger | Exact | COUNT 369164288; varying Utf8 838984864. |
| Cancellation named state still alive at aggregate release | Exact | COUNT 419495944; varying Utf8 922877960. Pool after release is input-only P0. |
| Capacity boundary output buffers | Exact | G=1048576:16777216; G=1048577:33554432; exactly 2×. |
| Absolute allocator count after any drop | Not predictable from audited source alone | Metadata and whole-process activity remain. Counter also has a recorded error bound. No residual point is substituted. |
| Whole-process allocator drop | Not exact | Named payload is a derived component. Test the additional empirical prediction that the net drop is at least that component, using counter intervals. Concurrent/observer growth can contradict this net-drop prediction without refuting buffer layout. |
| H at cancellation release | Not predictable from source alone | Named state above plus unknown whole-process residual. Record it; do not assign the old 200000-byte value. |
| Cgroup fall and settlement time | Not predictable | libc retention, residency and kernel accounting are outside the buffer arithmetic. |

Whole-process deltas use error sum U from the two counter readings. For the
empirical lower-bound prediction F (named buffers), supported means
`delta-U >= F`, contradicted means `delta+U < F`, otherwise undecided.
No empirical residual tolerance is added to a source-derived byte count.
Direct Arrow output-capacity equality is checked separately. A mismatch is
a contradiction even if the whole-process interval contains the prediction.

## Capacity includes the governor

The [preflight](evidence/program-stage1/preparation/environment.txt) recorded
5,502,840 KiB available and zero swap. The largest scheduled shape is varying
Utf8 at 8M groups. Its named rehash overlap is 1,199,702,032 bytes. Input P0 is
449,056,340. Largest aggregate reservation is 838,984,864. A conservative
named-storage planning sum including the guard's promises is:

`1199702032 + 449056340 + (449056340+838984864) + 67108864 = 3003908440`.

This adds named process storage, input planning overhead, outstanding promises
including the next grant, and the margin. It is below 4 GiB by 1,291,058,856
bytes. The pool peak 1,288,041,204 is below 3 GiB. Original+copy setup is smaller.
The gap to the limit is capacity headroom, not a proven bound on all omitted
metadata/kernel charges. Record actual refusal/kill if one occurs. Check free
memory and ancestor limits before the series. Do not tune limits or resize runs.

The [resumption preflight](evidence/program-stage1/resumption/environment.txt)
recorded 5,610,936 KiB available, zero swap, and `system.slice/memory.max=max`.
The cgroup root has no memory.max/current files. Each experiment receives its
own explicit 4 GiB child limit. The native binary and source hashes are in
that preflight. Native tests passed after the pool-effect rename.

Settings: 4 GiB dedicated cgroup, zero swap, 3 GiB pool, 64 MiB guard margin,
250 ms observation-age bound, 300-second timeout, current-thread Tokio runtime.
Owned 8192-row input batches; 16M rows; one partition; no temporary files.
The same native diagnostic example is used throughout. No new release dependency.

## One schedule, 39 attempts

Each row's order is fixed. For each listed shape and size, attempts 1, 2 and 3
run in that order. All attempts are sequential. There are no replacements.

| Order | Purpose | Mode and shape order | Group order | Attempts |
|---|---|---|---|---:|
| 1 | Control | teardown count | 1000000 | 3 |
| 2 | Result/input/scope teardown | teardown count, sum, string-fixed, string-varying | 1000000, then 8000000 for each shape | 24 |
| 3 | Cancellation | cancel count, then string-varying | 8000000 | 6 |
| 4 | Held capacity boundary | teardown count | 1048576, then 1048577 | 6 |

Control acceptance: correct completed output, all required telemetry, one
Single aggregate, exact complete reservation sequence, known pre-growth
31522816 reading, exact output-buffer capacity. A failed or undecided control
stops the entire program. This control does not require a periodic sampler to
catch a transient rehash; the new pool-effect readings validate its sequence.

Non-control refusal, kill or timeout is an attempt, never a full peak. Record
the partial evidence. A missing instrument channel that prevents the stage's
required observation is a stage block; stop. A contradicted measurement gets
a separate post-hoc explanation. Do not modify frozen source or checker.

## Reading and settlement rules

Capture result_held, result_dropped, before_input_drop, input_dropped,
before_scope_drop and scope_ended. Cancellation replaces result markers with
before_cancel_drop and cancelled_future_dropped. Read cgroup charge immediately
after each drop and during 400 further readings, sleeping 5 ms before each.
Actual elapsed timestamps, not 400×5 ms, determine the observed window length.

Operational settlement is the first post-drop reading whose remaining window
spans at least 200 ms and stays in a band no wider than 65536 bytes. If absent,
report right-censored. Report immediate fall and fall at window end separately.
Neither establishes future stability or a source prediction of libc behavior.

The unchanged ordinary 5 ms sampler also runs until workload scope ends.
Its baseline includes input, runtime and diagnostic setup. Its allocator H
always means whole-process growth, not the aggregate alone. The old sampled
witness rule remains available for comparison, but does not select the new
synchronous pool-effect release readings or replace failed control checks.

## Before freeze

Four tiny executions, one per shape: 48 rows, 19 groups, eight-row batches,
sampling disabled. All output keys/counts/sums checked. Plans show one Single
aggregate. Logs are under evidence/program-stage1/preparation. No sampled or
predicted-size query preceded the freeze. Unit tests and source arithmetic
are not memory experiments. The cancellation input gate has a timer-free unit
test; its large execution plan will be recorded in its scheduled attempt.
