# Boundary round 1: frozen predictions

Prospective predictions for PR #13. This file, the derivation, checker,
diagnostic, schedule and source hashes are frozen before sampled execution.
No boundary memory observation informed these numbers. Tiny correctness checks
used 48 rows and 19 groups with sampling and allocator readings disabled.

## Schedule and settings

First: anchor control at 1000000 groups, then at 2000000 groups, one attempt
each. Both must complete, reproduce the full derived reservation sequence,
match peak reservation and output capacity, and support the primary prediction.
Otherwise the schedule stops. Then S1 through S6, in that order. Within each
shape: 1000000 then 2000000 groups, attempts 1, 2, 3. Total: 38 attempts.
No retries, tuning, replacement or re-use of an attempt directory.

The executable schedule is `crates/savu/examples/boundary_round1_schedule.rs`.
The exact list is `docs/evidence/boundary-round-1/preflight/schedule.tsv`.
All attempts use 16000000 synthetic rows, owned 8192-row batches (short final
batch), one partition, output batch target 16000000, System allocator,
DataFusion 55.2.0, Arrow 59.3.2, hashbrown 0.17.1, Rust 1.97.1 on Linux aarch64.
Runtime: current-thread Tokio. Leaf: 4 GiB, no swap, sole process.
Greedy pool: 3 GiB. Unchanged pressure guard: 64 MiB margin, 250 ms age bound.
Timeout: 300 seconds. Temporary files enabled only for S1. Actual spill is
outside the step, not a failed no-spill arithmetic test.
No public ClickBench or derived-from-TPC-H query is executed.

S2-declaration (nullable schema, no null values) is a tiny-only path check.
The six S2 measured attempts contain actual nulls as defined in the derivation.
All measured runs trigger completion, not cancellation or a deliberate error.
If a request refuses or a process dies, its trace remains partial.

## Baseline, witness and acceptance

P0 and A0 are the pool and allocator baseline after owned input construction,
original input destruction and session/runtime setup, before planning and
execution. R=pool−P0; H=allocator−A0. **H includes all process growth**.
The baseline is taken by the reused sampler before its worker starts.
The worker samples every 5 ms; it is not a continuous peak measurement.

Use the historical sample selector: first maximum H−R among ordinary
`phase=sample` records before the first decrease in the sampled pool sequence.
Baseline and forced end are excluded. Pool effects supplement the trace;
they do not replace the ordinary-sample selector. Do not select by expected R.

At that witness, U is the sum of baseline and witness counter error bounds.
X=H−predicted containers; interval [X−U,X+U]. The range [0,857782] is a
**measured historical tolerance**, not a source bound or predicted residual.

* Supported: completed, no spill, exact R, entire X interval inside tolerance.
* Contradicted: on a completed no-spill run, R differs or the entire X interval
  is outside tolerance. A smaller discrepancy is undecided, not refuted.
* Undecided: interval straddles a boundary, incomplete execution or missing
  usable observation. Missing telemetry is never zero.
* Outside step: any recorded spill count above zero.

Secondary exact checks: largest aggregate reservation and direct retained
output buffer capacity. These are reported separately from primary acceptance.
For controls both secondary checks must also pass. A shape contradiction gets
a separate post-hoc explanation; it does not stop the remaining schedule.
An evidence/checker error stops rather than manufacturing a verdict.

## Predictability and exact conditional values

All bytes below are **source-derived conditional integers**. b and n and the
conditions are defined in the derivation. The observation of the predicted
growth event is inferred, not guaranteed. All cases predict completion without
spilling, subject to the capacity assumptions below.

| Shape | Groups | R at witness | Named containers | Largest query R | Held result buffers |
|---|---:|---:|---:|---:|---:|
| Anchor control | 1000000 | 31522816 | 70320144 | 46202880 | 16777216 |
| Anchor control | 2000000 | 62980096 | 140574736 | 92340224 | 33554432 |
| S1 | 1000000 | 35192832 | 70320144 | 50202880 | 16777216 |
| S1 | 2000000 | 70320128 | 140574736 | 100340224 | 33554432 |
| S2 | 1000000 | 31522816 | 70320144 | 46202880 | 16902272 |
| S2 | 2000000 | 62980096 | 140574736 | 92340224 | 33804480 |
| S3 | 1000000 | 27328512 | 66125840 | 42008576 | 12582912 |
| S3 | 2000000 | 54591488 | 132186128 | 83951616 | 25165824 |
| S4 | 1000000 | 39976768 | 78839824 | 54656832 | 25165824 |
| S4 | 2000000 | 79822656 | 157483024 | 109182784 | 50331648 |
| S5 | 1000000 | 48300080 | 87097360 | 62980144 | 25165824 |
| S5 | 2000000 | 96534576 | 174129168 | 125894704 | 50331648 |
| S6 | 1000000 | 60948336 | 99811344 | 75628400 | 37748736 |
| S6 | 2000000 | 121765744 | 199426064 | 151125872 | 75497472 |

S4/S6 add a condition not proved from source: no distinct tuples collide on
their full hash. Their b,n-only unconditional prediction is **not predictable
from this derivation**. The table tests the explicitly conditional forecast;
agreement cannot prove absence of all omitted collision allocation. This edge
is retained, not replaced with another shape. No interval is narrowed to fit
an earlier result. The individual Vec-reallocation intervals are source ranges,
not assumed simultaneously live. Their size does not select the primary witness.

Exact event ratios are containers/R for each row; no historical ratio is reused.
H/R has a range `[containers/R,(containers+857782)/R]` only if the measured
X tolerance applies. That is not a derived guarantee for whole-process growth.
Physical charge, allocator-retained pages and total process peak are not
predictable exactly from the container inventory.

## Governor-aware capacity check

The new diagnostic preserves separate original/copy input grants, each with
the existing 1 MiB padding. The original stays alive until all copies exist,
then is destroyed before the baseline. Query reservations are not multiplied.
For S2, construction grants conservatively add bitmap bytes rounded per batch.

| Shape | Original input grant | Copy grant P0 | Maximum setup pool total |
|---|---:|---:|---:|
| Anchor, S1 | 129048576 | 129048576 | 258097152 |
| S2 | 131048640 | 131173632 | 262222272 |
| S3 | 65048576 | 65048576 | 130097152 |
| S4, S5 | 257048576 | 257048576 | 514097152 |
| S6 | 321048576 | 321048576 | 642097152 |

Whole-run pool maximum is max(setup total,P0+largest query R). Every listed
value is below 3 GiB. Input payload plus original/copy overlap reaches at most
640000000 named bytes. The largest forecast aggregate overlap is 199426064.
These are container estimates, not a physical-page bound.

The present guard checks request <= observed remaining room−margin−pending,
with saturating subtraction (crates/savu/src/pressure.rs, reserve_with 178–197,
observe_status 199–214; PressurePool::try_grow 308–329). Merely fitting the
footprint is not sufficient. A conservative planning assumption is that leaf
physical charge remains below 2 GiB, including retained pages and process
overhead. With pending <=642097152 and a request <=321048576, the sufficient
sum is 2147483648+67108864+642097152+321048576=3177738240 bytes, below 4 GiB
by 1117229056. This check intentionally overcounts simultaneous maxima.
The 2 GiB ceiling is **inferred capacity planning**, not source-derived safety.
Any refusal is retained and reported; the guard is not bypassed or tuned.

Preflight recorded 6053276 KiB total, 4876800 KiB available during compilation,
zero swap, and no finite system.slice ancestor limit. The root cgroup has no
memory.max/current files; those absent files are not interpreted as zero.
The finite experiment limit is imposed on each systemd unit. Preflight source
and environment records live under docs/evidence/boundary-round-1/preflight/.

## Event visibility

Eight tiny checks completed correctly: anchor, S1–S6 and S2 declaration-only.
Each recorded aggregate registration, growth, shrink and unregistration.
Plans have one Single AggregateExec and one input partition, no repartition.
S5/S6 retain native AVG in the physical aggregate. Group-key implementation
is inferred from the pinned factory, not claimed to appear in plan text.

The reused pool-effect instrument has three limits: nonzero free is reported
as shrink; zero-byte free is not observable; caller identity is not observable.
Completion attribution comes from this fixture, not from the callback.
Unregistration is visible but is not proof that every buffer has died.
Hash resizing itself and collision-list capacity are private and unobserved.
No DataFusion instrumentation is added. Tiny runs did not read allocator
counts, run the sampler or produce memory figures for fitting these formulas.
