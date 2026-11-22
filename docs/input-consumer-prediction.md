# Frozen input-consumer comparison

This file, the derivation, checker, schedule and source hashes are committed and
pushed before any control or sampled attempt. Frozen files are never edited.
Preparation ran only tiny unmeasured fixtures. The user revised prediction b
to permit derived refusals. Construction and retained peaks did not change.

## Conditions and baselines

Implementation acac35e; gate-input fix d78781b. Linux aarch64 little endian,
Rust 1.97.1, DataFusion 55.2.0, Arrow 59.3.2, pinned Cargo.lock.
CountingAllocator<System>, glibc 2.39, default allocator settings. Each query
has 16M rows, owned 8192-row batches, one partition and no temporary files.
Backing-buffer byte bounds: Int64 65536, fixed Utf8 163844, varying Utf8 294916.

Each attempt uses a dedicated 4 GiB cgroup, zero swap, 3 GiB inner pool,
64 MiB margin and 300-second timeout. Only b lowers the ledger to 3221225472.
Query s=2097152. Input s=196608 is a measured startup candidate, not derived.
The original/copy grants retain their existing 1048576-byte padding each.
The original experiment stays unchanged. The new binary's unified comparison
decisions are tested against its source; observer overhead is not identical.

**Experimental baseline A0:** the Baseline allocator reading after runtime,
governor and sampler setup, before registration and input construction. Baseline
pool is zero. H=A−A0 includes all subsequent process growth, not isolated input
or aggregate memory. Both variants use it. Ledger and allocator readings share
the ledger lock. The cgroup reading follows; it is not atomic with the others.
The sampler requests a reading every 5 ms; contention may delay it.

**Control baseline:** unchanged program_probe reads after input setup.
R=pool−baseline pool must include 31522816 for count at 1M groups.
That post-input baseline must not be used for the experimental H.

## Arithmetic and exact conditional predictions

The derivation inventories input and cites the pinned sources and model.
The datasheets supply aggregate formulas. Let J be original-input grant,
I copied-input grant, and R aggregate reservation.
Unified charges ceil(n*max(I+J,I+R)/d)+2097152.
Split charges input I+J+196608 and query ceil(n*R/d)+2097152.
Int64 I=J=129048576. Varying 16M: J=449048544, I=449056356.

For varying b=16777216, successive source-derived levels are
56b+124064=939648160, 72b+124064=1208083616 and 100b+124064=1677845664.
Their jumps are 268435456 and 469762048. These follow the value-vector and
table growth accounting indexed in the varying Utf8 datasheet.

Each row has three attempts. P is retained grant. Refused/cancelled rows give
largest attained ledger values, not completed-query memory peaks.

| Case | Variant | Input P / charge | Query P / charge | Total charge | Total + margin | Room | Outcome |
|---|---|---:|---:|---:|---:|---:|---|
| a: varying 16M, 4 GiB | Unified | included in query | 2126902020 / 4226360887 | 4226360887 | 4293469751 | 1497545 | Complete |
| a: varying 16M, 4 GiB | Split | 898104900 / 898301508 | 1208083616 / 2401485445 | 3299786953 | 3366895817 | 928071479 | Refuse 469762048-byte query growth |
| b: varying 16M, 3 GiB ledger | Unified | included in query | 1388704516 / 2760218622 | 2760218622 | 2827327486 | 393897986 | Refuse 268435456-byte query growth |
| b: varying 16M, 3 GiB ledger | Split | 898104900 / 898301508 | 939648160 / 1868342804 | 2766644312 | 2833753176 | 387472296 | Refuse 268435456-byte query growth |
| c: count 1048576 | Unified | included in query | 258097152 / 578514125 | 578514125 | 645622989 | 3649344307 | Complete |
| c: count 1048576 | Split | 258097152 / 258293760 | 46202880 / 105283584 | 363577344 | 430686208 | 3864281088 | Complete |
| c: count 1048577 | Unified | included in query | 258097152 / 578514125 | 578514125 | 645622989 | 3649344307 | Complete |
| c: count 1048577 | Split | 258097152 / 258293760 | 62980096 / 142752700 | 401046460 | 468155324 | 3826811972 | Complete |
| d: count cancellation 8M | Unified | included in query | 498212864 / 1114772549 | 1114772549 | 1181881413 | 3113085883 | Cancel at R=369164288 |
| d: count cancellation 8M | Split | 258097152 / 258293760 | 369164288 / 826564062 | 1084857822 | 1151966686 | 3143000610 | Cancel at R=369164288 |

For a's full path, split would need query P=1677845664 and charge=3334485068.
Total would be 4232786576; with margin 4299895440, exceeding 4 GiB by 4928144.
The table predicts the preceding attained state, not admission of that request.
In b the next requested totals with margin are 3360470128 unified and
3366895817 split. Both exceed 3 GiB. The old requested split is not predicted.

In c the split query charges differ by **37469116** bytes. Unified charges stay
equal because input construction dominates its peak. Completed result capacities
are 16777216 then 33554432 bytes. Varying a unified retains 738197504 bytes.
No completed result is predicted for refused or cancelled runs.

In d cancellation follows the successful reservation R=369164288, never a
timer. The next input poll stays pending. Cancelling drops the future and its
state. Both split charges remain through unregistration and cancelled-handle
clones. At final destruction input retires first, then query. Unified retires
only query. Neither unregistration nor completion is a retirement signal.

## e: input coverage and f: retirement

Before split QueryRegister, predict every live input reading has H at most its
own charge. This tests a positive-step candidate, not step-zero cooperation.
For both variants predict zero live readings above total charge, including
ordinary samples. **Any nominal excess refutes the profile**, even when the
counter interval overlaps the charge. Report the interval; keep the negative.

At each retirement all reservations and watched strong owners must be gone.
Clear weak watchers before reading. Read before removing the retiring charge.
Predict H at each retirement in **[−2097152,+2097152]**. This is a measured test
interval, not exact source arithmetic. Add baseline and reading counter bounds:
wholly inside supports, wholly outside contradicts, overlap is undecided.
Missing bounds stay unknown. Passing cannot exclude smaller leaks or establish
physical-page return. Post-retirement background is not compared against a
removed query charge. Failure/error payloads follow the same lease.

## Predictability and visibility

| Quantity | Kind | Reason |
|---|---|---|
| Ledger values, first refused request and charge difference | Exact conditional | Pinned formulas and integer ledger |
| Completed result capacities | Exact conditional | Buffers move with capacities |
| Named input payload and construction overlap | Exact derived bytes | Original and independent copies |
| Full input/runtime metadata | Not exact from this inventory | Compiler-layout terms, transient realloc and runtime administration |
| Input fixed part and retirement interval | Measured candidates | Startup counter bounds and approved query candidate; not contractual |
| Largest allocator or cgroup reading | Not predictable exactly | Sampling, counter uncertainty and physical charging |
| Retirement order and zero owners | Source lifetime inference and tests | Opaque lease and watched arrays |

The boundary exposes grow, shrink, refusal, registration and unregistration.
Zero-byte free is unobservable. A callback cannot distinguish shrink/free/resize/
drop callers. Allocator and kernel readings are not atomic together.
Each run attributes completion, refusal/error or cancellation from its design
and outcome, never from callback identity. DataFusion is not instrumented.

## Governor-aware capacity check

Unified a fits by 1497545 bytes. Split a must refuse the final jump; both b
variants refuse the earlier vector jump. Attained reservations and the full
unified path fit the 3 GiB inner pool; the largest successful current total is
2126902020. Named storage near the largest table overlap is roughly 2.85 GB
including input, below the cgroup limit. Physical charge is not exactly derived.
Native preflight reports 5765308416 bytes available, 6198554624 total, no swap.

Controls retain the present guard: observed remaining room minus margin minus
outstanding promises (pressure.rs, PressureGuard::reserve/status).
Count at 1M has construction grants 258097152 and aggregate Rmax=46202880.
The conditional capacity requirement is kernel charge plus pending promises
plus margin below 4 GiB. Exact call-time kernel charge is not source-predictable;
the controls test it. A failed control stops the stage. Native preflight freezes
both rebuilt binary hashes. No concurrent build or experiment runs in the VM.

## Schedule and stop rules

The Rust schedule and its text listing are frozen. Three present-guard controls
first; then a, b, c-small, c-large and d. Each case runs unified three times,
then split three times. Total: 33 attempts. Existing directories stop execution.
No retry, tuning or replacement. Each run is reported separately.
Refusal and cancellation are partial observations, never full-run memory peaks.
A contradiction gets a separate post-hoc report. Failed control or ledger
authorization failure stops the schedule. Nothing is merged, published or deployed.
