# Frozen first opt-in schedule and predictions

This file and the checker are frozen before any sampled query of this series.
Implementation: 68aa461. No new sampled or predicted-size query preceded this
freeze. Native unit tests use only 48 rows and 19 groups without measurement.
This is an experimental hypothesis, not an OOM protection claim.

## Versions, paths and scope

Use the isolated experiments/retained-query binary, CountingAllocator<System>,
Rust 1.97.1, DataFusion 55.2.0, Arrow 59.3.2, hashbrown 0.17.1, foldhash 0.2.0,
common-runtime 55.3.0, Linux aarch64 little endian. Cargo.lock pins the graph.
Only the four hardcoded fixture shapes are supported. One partition, 16M total
input rows, owned 8192-row batches, non-null keys, temporary files disabled.
The oversized rejection deliberately violates the byte bound and never reaches
the engine. Cancellation uses the source-derived reservation event, not time.

All attempts use cgroup limit L=4294967296, inner pool=3221225472, M=67108864,
no swap, 300-second timeout. The new mode fixes s=2097152 per query. The present
guard controls retain their original 64 MiB margin and 250 ms observation age.
No limit, factor, allowance, selection rule or implementation changes after freeze.

## Source arithmetic and accounting

Source citations and original formulas are in the four [datasheets](datasheets/).
Relevant pinned sites: physical-plan 55.2.0 aggregate_hash_table/common.rs,
aggregate_batch_inner 188–213 and memory_size 271–287; single_stream.rs,
reservation_size_for_table 393–407 and handle_reading_input 438–479.
COUNT and Utf8 reported-size/output formulas are indexed in their sheets.
The new ledger sums **all grants of this query**, including original input and
owned-copy input. It never subtracts an input baseline from the charged peak.

Let I be the owned-input reservation, J the original-input reservation, and
R the aggregate reservation. The total peak is max(I+J, I+Rmax). Both input
grants include the existing 1048576-byte construction allowance. That allowance
is part of P; it is not s or M. The original input is dropped before execution.
The new rule charges Q=ceil(n*P/d)+s. Shrink never lowers P or Q.

For Int64, I=J=129048576. At the capacity boundary, Rmax is 46202880 then
62980096, so input setup dominates both peaks: P=258097152. The source's
retained outputs are 16777216 then 33554432 bytes. These are capacities, not
only logical row bytes (primitive.rs emit 192–239; count.rs evaluate 700–707).

For varying strings at 16M, values occupy 383999964 bytes. Owned offsets occupy
64007816 bytes. Thus I=449056356 and J=449048544. At b=16777216,
Rmax=100*b+124064=1677845664, so P=2126902020. Retained output is 44*b=738197504.
The Utf8 source uses binary_map.rs into_state 485–525 and moves capacities.

For COUNT cancellation at 8M, cancel after successful aggregate R=369164288.
The next input poll remains pending, then the execution future is destroyed.
P=I+R=498212864. A cloned cancellation handle retains the same query charge
after future destruction and until the final clone drops.

The oversized Int64 request is rejected by the preconstruction byte calculation:
128000000 bytes exceeds the 65536-byte per-batch bound. No input or aggregate
grant occurs. The query lease is still retained by its opaque failure handle.

## Predictability table

| Quantity | Kind | Reason |
|---|---|---|
| Scheduled grant peaks and rounded charges | Exact conditional source prediction | Pinned fixture/container arithmetic plus new integer ledger |
| Output capacities at completion | Exact conditional source prediction | Moved Arrow buffers retain source capacities |
| Named result/input buffers at retirement | Exact zero prediction | Private owners drop before lease; weak-owner check must report zero |
| Hidden aggregate state at retirement | Source lifetime inference, tested by counter | Execution future is destroyed before lease; no engine instrumentation |
| Absolute allocator count after destruction | Not derivable from source | Runtime, sampling, allocator-counter residuals and administrative objects remain |
| Retirement counter delta | Empirical test interval, not source-derived | The explicit hypothesis below uses the approved 2 MiB candidate |
| Physical cgroup peak or return time | Not predictable from source | Allocation and physical charging differ; report observed samples only |

## Baselines and counter comparisons

**New-mode baseline A0:** allocator reading in the single Baseline pool-effect
record, after diagnostic/runtime/sampler setup and before QueryRegister and
every input construction/grant. Baseline pool must be zero. H=A−A0 is whole-
process growth, not isolated aggregate memory. Record absolute A as well.
Input construction and storage are therefore included in H and P alike.

For every live pool-effect reading through Retirement, predict **H≤Q**. Any
point reading above Q contradicts the profile, even if the process completes
and even if the counter interval overlaps Q. Report that interval; do not use
it to erase the user's stricter negative-result rule. No excess is permitted.
Post-retirement background readings are not mislabeled as live-query charges.

**Control baseline:** unchanged program_probe baseline after input construction.
The control's R=pool−baseline pool is expected to include 31522816. Its baseline
must not be substituted for A0 in the new-mode comparisons.

## Retirement prediction, frozen before readings

At the Retirement callback, current reservation and live watched input/result
array owners are both zero. The old peak charge remains recorded at that instant.
Only afterwards is live charge cleared. Lease/watcher headers and diagnostic
objects are administrative memory and can still exist at the reading.

Predict the allocator's true baseline-relative change to lie in
**[−2097152,+2097152] bytes**, equivalently Aret in [max(0,A0−2097152),A0+2097152].
This is a deliberately explicit empirical hypothesis, not a derived absolute
after-drop count. Use U=recorded baseline counter bound + recorded retirement
counter bound. Compare [Aret−A0−U,Aret−A0+U] with that nominal delta interval:
wholly inside supports it; wholly outside contradicts it; overlap is undecided.
Missing bounds remain unknown. No bound is silently set to zero.

A live watched array or nonzero reservation blocks retirement and contradicts
the design. A clear excess over the retirement range is a negative result;
do not explain it away as metadata after seeing it. The counter does not
identify individual allocations. A passing interval cannot exclude leaks below
its resolution or prove that every physical page was returned. Direct ownership
tests and the recorded weak-owner check remain separate evidence.

## Exact scheduled predictions

Every row has three attempts, reported separately. No averaging or replacements.

| Series | Outcome | Peak P | Peak Q | Q+M | Result buffers |
|---|---|---:|---:|---:|---:|
| Varying Utf8, 16000000 groups | correct completion | 2126902020 | 4226360887 | 4293469751 | 738197504 |
| Int64 single batch, 16000000 groups | input-byte refusal before engine | 0 | 2097152 | 69206016 | none |
| COUNT, 1048576 groups | correct completion | 258097152 | 578514125 | 645622989 | 16777216 |
| COUNT, 1048577 groups | correct completion | 258097152 | 578514125 | 645622989 | 33554432 |
| COUNT cancellation, 8000000 groups | cancelled at target | 498212864 | 1114772549 | 1181881413 | no completed result |

All five predict zero above-charge live pool-effect readings and the same
retirement criterion. The fixed-point JSON from `check --predictions` records
these exact numbers independently of any run file.

## Governor-aware capacity check

The tightest new-mode ledger value is 4293469751, leaving **1497545 bytes**
under L. The peak raw reservation 2126902020 also fits the 3 GiB inner pool.
Original-plus-copied input coexistence is included in max(I+J,I+Rmax), not omitted.
The physical named-container maximum is roughly 2.85 GB including input at the
largest overlap; kernel charging and unexplained residuals are not exact.
The preflight environment records actual VM available memory before the series.
No other experiment/build is to run concurrently with the schedule.

The recorded Linux preflight has 5784047616 bytes available, total 6198554624,
and no swap. No Cargo/compiler/experiment process remained in that VM.
The root cgroup exposes no memory.max or memory.swap.max file; that absence
is not a zero limit. Each scheduled systemd unit sets and verifies its own
4 GiB, zero-swap leaf. Native binaries were rebuilt from source at 68aa461.
Their SHA-256 hashes are frozen in preparation/preflight.txt under the evidence
directory. Commit 3a2fe16 changes gate input declarations only.

The old pressure guard's additional observed-headroom check is **not** used
by the new mode. Controls still exercise that rule; their source/accounting
target is unchanged. A physically fitting trace is not assumed to pass it.
Any failed control stops the schedule before experimental attempts.

## Order and one-attempt rule

1. Present guard COUNT 1M controls r1, r2, r3. Unchanged program_probe and its
   strict Stage 1 checker must pass. These are new named controls, not repeats
   overwriting old experiment directories.
2. Varying Utf8 16M r1, r2, r3.
3. Oversized single-batch refusal r1, r2, r3.
4. COUNT 1048576 r1, r2, r3.
5. COUNT 1048577 r1, r2, r3.
6. COUNT 8M cancellation r1, r2, r3.

Each attempt directory is created once. Never overwrite it or retry its unit.
Save stdout, stderr, process exit and checker output. A non-control negative
prediction stays negative; no source or tolerance tuning. Kill/refusal traces
are partial. No full peaks are claimed for them. A control failure or false
core obligation stops the program. Stop and report after this schedule.

Checker: experiments/retained-query/src/bin/check.rs. The existing frozen
Stage 1 checker handles controls. No new measurement is authorized until the
freeze commit has been pushed and its hashes recorded in program-log.md.
