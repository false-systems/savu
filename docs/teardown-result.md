# Stage 1: pool-effect readings, teardown and capacity

Stage 1 is complete. All 39 frozen attempts ran once, in order.
There were 33 correct completions and six cancellations at their declared
triggers. There were no refused, killed, timed-out or replacement attempts.
No error-path experiment was scheduled. All figures below are bytes unless
a column explicitly says microseconds (µs).

## Preregistration and evidence

Freeze: `ee9ddecdabb9aab438225040a90ddad0be43e9e4`, pushed before any sampled
query. The [derivation](teardown-derivation.md), [prediction](teardown-prediction.md),
diagnostic and checker are unchanged. The [13-file manifest](evidence/program-stage1/frozen-files.sha256)
records their content hashes. The [program log](program-log.md) records commits.
Raw attempt directories contain stdout, stderr, process exit, preflight and
the frozen checker's analysis. Nothing is averaged.

Native binary SHA-256:
`90243ccf2e4565f1a8e2452bf48ee7b6e70697e68507cd60df817886a5c3da6c`.
All attempts used it. DataFusion 55.2.0, Arrow 59.3.2, hashbrown 0.17.1,
Rust 1.97.1, Linux aarch64 with NEON. The lockfile also has
datafusion-common-runtime 55.3.0. Input: 16M rows, owned 8192-row batches,
one partition, no temporary files. Output target: 16M rows.
Limits: 4 GiB cgroup, zero swap, 3 GiB inner pool, 64 MiB guard margin,
250 ms observation-age bound, 300 s timeout. The capacity check included
outstanding promises and the next grant, not only physical footprint.

Allocator: CountingAllocator<System>, glibc 2.39-0ubuntu8.12. No recorded
LD_PRELOAD, GLIBC_TUNABLES or listed MALLOC overrides. No trimming or tuning.
[Environment](evidence/program-stage1/resumption/environment.txt) records
the loader tunables; these are not claims about adaptive runtime thresholds.

## Observation boundary and attribution

The instrument and JSON records are **pool-effect readings**.

1. Nonzero free is reported as shrink, not separately identified as free.
2. Zero-byte free is **not observable**, never inferred.
3. Caller identity is **not observable**. Free, explicit shrink, smaller resize
   and drop may produce identical pool effects.

Read from source: DataFusion execution 55.2.0 `memory_pool/mod.rs`,
MemoryPool 188–228 exposes register/unregister and grow/try_grow/shrink.
MemoryConsumer::register 341–350 calls register before constructing shared
registration. SharedRegistration::drop 363–367 calls unregister after the
last shared reservation handle disappears. MemoryReservation::free 393–399
only calls shrink for nonzero size. Drop 518–522 calls free.
[Source links and full index](teardown-derivation.md#conditions-and-source).

Register and unregister readings include allocator count and its error bound.
All 39 attempts record three registrations and three unregistrations.
Unregistration is observable handle lifetime. It is **not** evidence that
associated buffers have been destroyed. No instrumentation is inside DataFusion.
Path attribution below is from the experiment and its outcome, not callback
identity. A completion uses MemTable; cancellation uses the declared
StreamingTableExec input and one Single aggregate. That input-node difference
is not concealed.

H is allocator growth since the query-start baseline: **the whole process**,
not aggregate-only bytes. R is pool minus baseline pool. Input remains in the
baseline until its explicit drop. Absolute allocator values below include
input, runtime, harness and observer. Pool, allocator and kernel readings are
sequential. A pool callback is synchronous, not an atomic three-counter snapshot.
Event, phase and periodic-sample clocks have different origins. Their timestamps
must not be subtracted across clock families.

## All attempts and direct result-capacity check

Each ID links to that attempt's complete checker output and neighboring raw
files. Cancellation has no result; “not applicable” is not zero capacity.
All process and checker exits were zero. All plans had one Single aggregate.

| ID / raw evidence | Shape | Groups | Triggered path | Output buffers: predicted / observed | Capacity verdict | Pool-effect records |
|---|---|---:|---|---|---|---:|
| [S01](evidence/program-stage1/control-r1/analysis.json) | Count | 1000000 | completion | 16777216 / 16777216 | supported | 25 |
| [S02](evidence/program-stage1/control-r2/analysis.json) | Count | 1000000 | completion | 16777216 / 16777216 | supported | 25 |
| [S03](evidence/program-stage1/control-r3/analysis.json) | Count | 1000000 | completion | 16777216 / 16777216 | supported | 25 |
| [S04](evidence/program-stage1/teardown-count-g1000000-r1/analysis.json) | Count | 1000000 | completion | 16777216 / 16777216 | supported | 25 |
| [S05](evidence/program-stage1/teardown-count-g1000000-r2/analysis.json) | Count | 1000000 | completion | 16777216 / 16777216 | supported | 25 |
| [S06](evidence/program-stage1/teardown-count-g1000000-r3/analysis.json) | Count | 1000000 | completion | 16777216 / 16777216 | supported | 25 |
| [S07](evidence/program-stage1/teardown-count-g8000000-r1/analysis.json) | Count | 8000000 | completion | 134217728 / 134217728 | supported | 31 |
| [S08](evidence/program-stage1/teardown-count-g8000000-r2/analysis.json) | Count | 8000000 | completion | 134217728 / 134217728 | supported | 31 |
| [S09](evidence/program-stage1/teardown-count-g8000000-r3/analysis.json) | Count | 8000000 | completion | 134217728 / 134217728 | supported | 31 |
| [S10](evidence/program-stage1/teardown-sum-g1000000-r1/analysis.json) | Sum | 1000000 | completion | 25165824 / 25165824 | supported | 25 |
| [S11](evidence/program-stage1/teardown-sum-g1000000-r2/analysis.json) | Sum | 1000000 | completion | 25165824 / 25165824 | supported | 25 |
| [S12](evidence/program-stage1/teardown-sum-g1000000-r3/analysis.json) | Sum | 1000000 | completion | 25165824 / 25165824 | supported | 25 |
| [S13](evidence/program-stage1/teardown-sum-g8000000-r1/analysis.json) | Sum | 8000000 | completion | 201326592 / 201326592 | supported | 31 |
| [S14](evidence/program-stage1/teardown-sum-g8000000-r2/analysis.json) | Sum | 8000000 | completion | 201326592 / 201326592 | supported | 31 |
| [S15](evidence/program-stage1/teardown-sum-g8000000-r3/analysis.json) | Sum | 8000000 | completion | 201326592 / 201326592 | supported | 31 |
| [S16](evidence/program-stage1/teardown-string-fixed-g1000000-r1/analysis.json) | Fixed (string-fixed) | 1000000 | completion | 29360128 / 29360128 | supported | 28 |
| [S17](evidence/program-stage1/teardown-string-fixed-g1000000-r2/analysis.json) | Fixed (string-fixed) | 1000000 | completion | 29360128 / 29360128 | supported | 28 |
| [S18](evidence/program-stage1/teardown-string-fixed-g1000000-r3/analysis.json) | Fixed (string-fixed) | 1000000 | completion | 29360128 / 29360128 | supported | 28 |
| [S19](evidence/program-stage1/teardown-string-fixed-g8000000-r1/analysis.json) | Fixed (string-fixed) | 8000000 | completion | 234881024 / 234881024 | supported | 37 |
| [S20](evidence/program-stage1/teardown-string-fixed-g8000000-r2/analysis.json) | Fixed (string-fixed) | 8000000 | completion | 234881024 / 234881024 | supported | 37 |
| [S21](evidence/program-stage1/teardown-string-fixed-g8000000-r3/analysis.json) | Fixed (string-fixed) | 8000000 | completion | 234881024 / 234881024 | supported | 37 |
| [S22](evidence/program-stage1/teardown-string-varying-g1000000-r1/analysis.json) | Varying (string-varying) | 1000000 | completion | 46137344 / 46137344 | supported | 33 |
| [S23](evidence/program-stage1/teardown-string-varying-g1000000-r2/analysis.json) | Varying (string-varying) | 1000000 | completion | 46137344 / 46137344 | supported | 33 |
| [S24](evidence/program-stage1/teardown-string-varying-g1000000-r3/analysis.json) | Varying (string-varying) | 1000000 | completion | 46137344 / 46137344 | supported | 33 |
| [S25](evidence/program-stage1/teardown-string-varying-g8000000-r1/analysis.json) | Varying (string-varying) | 8000000 | completion | 369098752 / 369098752 | supported | 45 |
| [S26](evidence/program-stage1/teardown-string-varying-g8000000-r2/analysis.json) | Varying (string-varying) | 8000000 | completion | 369098752 / 369098752 | supported | 45 |
| [S27](evidence/program-stage1/teardown-string-varying-g8000000-r3/analysis.json) | Varying (string-varying) | 8000000 | completion | 369098752 / 369098752 | supported | 45 |
| [S28](evidence/program-stage1/cancel-count-g8000000-r1/analysis.json) | Count | 8000000 | cancellation | not applicable | not applicable | 31 |
| [S29](evidence/program-stage1/cancel-count-g8000000-r2/analysis.json) | Count | 8000000 | cancellation | not applicable | not applicable | 31 |
| [S30](evidence/program-stage1/cancel-count-g8000000-r3/analysis.json) | Count | 8000000 | cancellation | not applicable | not applicable | 31 |
| [S31](evidence/program-stage1/cancel-string-varying-g8000000-r1/analysis.json) | Varying (string-varying) | 8000000 | cancellation | not applicable | not applicable | 45 |
| [S32](evidence/program-stage1/cancel-string-varying-g8000000-r2/analysis.json) | Varying (string-varying) | 8000000 | cancellation | not applicable | not applicable | 45 |
| [S33](evidence/program-stage1/cancel-string-varying-g8000000-r3/analysis.json) | Varying (string-varying) | 8000000 | cancellation | not applicable | not applicable | 45 |
| [S34](evidence/program-stage1/capacity-g1048576-r1/analysis.json) | Count | 1048576 | completion | 16777216 / 16777216 | supported | 25 |
| [S35](evidence/program-stage1/capacity-g1048576-r2/analysis.json) | Count | 1048576 | completion | 16777216 / 16777216 | supported | 25 |
| [S36](evidence/program-stage1/capacity-g1048576-r3/analysis.json) | Count | 1048576 | completion | 16777216 / 16777216 | supported | 25 |
| [S37](evidence/program-stage1/capacity-g1048577-r1/analysis.json) | Count | 1048577 | completion | 33554432 / 33554432 | supported | 26 |
| [S38](evidence/program-stage1/capacity-g1048577-r2/analysis.json) | Count | 1048577 | completion | 33554432 / 33554432 | supported | 26 |
| [S39](evidence/program-stage1/capacity-g1048577-r3/analysis.json) | Count | 1048577 | completion | 33554432 / 33554432 | supported | 26 |

## Controls: reservation sequence

S01, S02 and S03 each passed the exact sequence check, including the known
pre-growth reservation R=31522816. Each recorded the same increasing sequence:

`425984, 786432, 1048576, 1507328, 2031616, 2949120, 3997696, 5832704, 7929856, 11599872, 15794176, 23134208, 31522816, 46202880`.

The final query release returns the total to input-only P0=129048576.
Nine diagnostic unit tests passed on the Mac and Linux. A deliberate one-byte
delegation fault made the parity test fail, then restoration passed.
The test covers grow, refusal, shrink, resize, free, split and drop against a
fixed inner pool. It does not prove that observer overhead cannot affect a
physical-pressure decision. Three checker tests passed, including rejection
of missing readings and broken event order. Four earlier tiny correctness
checks ran without sampling. The ten-task repository gate passed on frozen
code. None of these validations substitutes for a scheduled attempt.

## Memory at query release and unregistration

Every row below has R=0 after query shrink. The absolute pool still contains
the input reservation. H intervals include baseline and event counter bounds.
The unregister allocator reading is shown separately; it is not assumed equal
to the shrink reading. Named state is a source component, not a prediction
of all H. For completion it is retained output; for cancellation it is the
unfinished aggregate state.

| ID | Pool after shrink | Allocator at shrink | H interval (whole process) | Named output/state | Allocator at query unregister |
|---|---:|---:|---|---:|---:|
| S01 | 129048576 | 146142251 | 16788830 [16592222, 16985438] | 16777216 | 146142251 |
| S02 | 129048576 | 146142251 | 16788830 [16592222, 16985438] | 16777216 | 146142251 |
| S03 | 129048576 | 146142251 | 16788830 [16592222, 16985438] | 16777216 | 146142251 |
| S04 | 129048576 | 146142331 | 16788830 [16592222, 16985438] | 16777216 | 146142331 |
| S05 | 129048576 | 146142331 | 16788830 [16592222, 16985438] | 16777216 | 146142331 |
| S06 | 129048576 | 146142331 | 16788830 [16592222, 16985438] | 16777216 | 146142331 |
| S07 | 129048576 | 263582843 | 134229342 [134032734, 134425950] | 134217728 | 263582843 |
| S08 | 129048576 | 263582843 | 134229342 [134032734, 134425950] | 134217728 | 263582843 |
| S09 | 129048576 | 263582843 | 134229342 [134032734, 134425950] | 134217728 | 263582843 |
| S10 | 129048576 | 154532395 | 25178906 [24982298, 25375514] | 25165824 | 154532395 |
| S11 | 129048576 | 154532395 | 25178906 [24982298, 25375514] | 25165824 | 154532395 |
| S12 | 129048576 | 154532395 | 25178906 [24982298, 25375514] | 25165824 | 154532395 |
| S13 | 129048576 | 330693163 | 201339674 [201143066, 201536282] | 201326592 | 330693163 |
| S14 | 129048576 | 330693163 | 201339674 [201143066, 201536282] | 201326592 | 330693163 |
| S15 | 129048576 | 330693163 | 201339674 [201143066, 201536282] | 201326592 | 330693163 |
| S16 | 321056392 | 350893492 | 29372029 [29175421, 29568637] | 29360128 | 350893492 |
| S17 | 321056392 | 350893492 | 29372029 [29175421, 29568637] | 29360128 | 350893492 |
| S18 | 321056392 | 350893492 | 29372029 [29175421, 29568637] | 29360128 | 350893492 |
| S19 | 321056392 | 556414388 | 234892925 [234696317, 235089533] | 234881024 | 556414388 |
| S20 | 321056392 | 556414388 | 234892925 [234696317, 235089533] | 234881024 | 556414388 |
| S21 | 321056392 | 556414388 | 234892925 [234696317, 235089533] | 234881024 | 556414388 |
| S22 | 449055816 | 495670144 | 46149245 [45952637, 46345853] | 46137344 | 495670144 |
| S23 | 449055816 | 495670144 | 46149245 [45952637, 46345853] | 46137344 | 495670144 |
| S24 | 449055816 | 495670144 | 46149245 [45952637, 46345853] | 46137344 | 495670144 |
| S25 | 449056340 | 818632076 | 369110653 [368914045, 369307261] | 369098752 | 818632076 |
| S26 | 449056340 | 818632076 | 369110653 [368914045, 369307261] | 369098752 | 818632076 |
| S27 | 449056340 | 818632076 | 369110653 [368914045, 369307261] | 369098752 | 818632076 |
| S28 | 129048576 | 548853769 | 419500288 [419303680, 419696896] | 419495944 | 548853769 |
| S29 | 129048576 | 548853769 | 419500288 [419303680, 419696896] | 419495944 | 548853769 |
| S30 | 129048576 | 548853769 | 419500288 [419303680, 419696896] | 419495944 | 548853769 |
| S31 | 449056340 | 1372403643 | 922882240 [922685632, 923078848] | 922877960 | 1372403643 |
| S32 | 449056340 | 1372403643 | 922882240 [922685632, 923078848] | 922877960 | 1372403643 |
| S33 | 449056340 | 1372403643 | 922882240 [922685632, 923078848] | 922877960 | 1372403643 |
| S34 | 129048576 | 146142301 | 16788830 [16592222, 16985438] | 16777216 | 146142301 |
| S35 | 129048576 | 146142301 | 16788830 [16592222, 16985438] | 16777216 | 146142301 |
| S36 | 129048576 | 146142301 | 16788830 [16592222, 16985438] | 16777216 | 146142301 |
| S37 | 129048576 | 162919517 | 33566046 [33369438, 33762654] | 33554432 | 162919517 |
| S38 | 129048576 | 162919517 | 33566046 [33369438, 33762654] | 33554432 | 162919517 |
| S39 | 129048576 | 162919517 | 33566046 [33369438, 33762654] | 33554432 | 162919517 |

### Cancellation interpretation

S28–S30 reached exactly R=369164288. S31–S33 reached exactly R=838984864.
The next input poll suspended before completion. The driver then dropped the
query future. No wall-clock timer chose this point. There was no output handoff.

Read from source: physical-plan 55.2.0 `aggregates/single_stream.rs`, fields
87–102 declare reservation before state. Rust drops fields in declaration
order. Inferred: after input and metrics destruction, reservation Drop invokes
free/shrink, then shared-registration destruction invokes unregister, while
the later state field still owns its allocations. State destruction follows
reservation-field destruction. This is a code lifetime, not a measured duration.

At both callbacks, each COUNT run still had H=419500288, and each varying-string
run H=922882240, both ±196608. The named source components 419495944 and
922877960 lie inside those intervals. This is consistency, not exact attribution
of H or a source bound on its residual. The readings show why unregister cannot
be used alone as “nothing remains held.”

Completion differs. Read from source: the same file,
handle_producing_output 665–697, drops the table and resizes to zero while
the returned batch remains alive. Arrow buffer 59.3.2
`buffer/immutable.rs`, Buffer::from_vec 128–132, keeps Vec capacity.
`bytes.rs`, Bytes::drop 200–210, deallocates at the last owner.
This accounts for output surviving the query's pool release.

## Drop readings, each attempt separately

The next three tables are whole-process readings. “Returned” is the **net
fall in requested live bytes**, not a count of every individual free.
Two phase-counter bounds give ±262144 here. A negative interval endpoint
means uncertainty, not negative deallocation. The source named component
excludes metadata. A net fall can differ because other process allocations
also change.

The frozen empirical test asks whether the net fall is at least that component.
It is supported only if the whole interval is at or above it; contradicted only
if the whole interval is below it. Otherwise it is undecided.
All 33 result-drop and six cancelled-state-drop lower-bound tests are undecided.
All 39 input-payload lower-bound tests are supported. These are distinct from
the 33 exact output-capacity checks, which are supported.
Absolute allocator counts after drops and scope metadata changes were **not
predictable** from the audited source.

Cgroup columns show immediate fall and fall by the end of the fixed window.
They count physical charge, not requested Rust bytes. A negative fall is an
increase and is retained as such. Settlement is the first post-drop sample
whose remaining window spans at least 200000 µs and varies by at most 65536
bytes. “Censored” means no such suffix was observed in that window. It does
not mean that memory never settles. No source prediction of the amount or
speed of physical release was made.

### Result or cancelled future dropped

| ID | Allocator before → after | Net bytes returned [lower, upper] | Named component | memory.current after | Cgroup fall: immediate / window end | Settled after / observed window (µs) |
|---|---|---|---:|---:|---|---|
| S01 | 146148998 → 129369796 | 16779202 [16517058, 17041346] | 16777216 | 157216768 | 0 / 8192 | 6055 / 2461045 |
| S02 | 146148998 → 129369796 | 16779202 [16517058, 17041346] | 16777216 | 157294592 | 0 / -4096 | 110282 / 2405041 |
| S03 | 146148998 → 129369796 | 16779202 [16517058, 17041346] | 16777216 | 157270016 | 0 / -36864 | censored / 2446317 |
| S04 | 146149078 → 129369876 | 16779202 [16517058, 17041346] | 16777216 | 157089792 | 0 / -389120 | censored / 2401826 |
| S05 | 146149078 → 129369876 | 16779202 [16517058, 17041346] | 16777216 | 157216768 | 0 / -266240 | 1642404 / 2467977 |
| S06 | 146149078 → 129369876 | 16779202 [16517058, 17041346] | 16777216 | 156999680 | 0 / -4096 | censored / 2403638 |
| S07 | 263589590 → 129369876 | 134219714 [133957570, 134481858] | 134217728 | 142200832 | 128008192 / 128245760 | 149331 / 2397804 |
| S08 | 263589590 → 129369876 | 134219714 [133957570, 134481858] | 134217728 | 142028800 | 128008192 / 128278528 | 5109 / 2414390 |
| S09 | 263589590 → 129369876 | 134219714 [133957570, 134481858] | 134217728 | 141733888 | 128008192 / 127750144 | 2075391 / 2437824 |
| S10 | 154537988 → 129369864 | 25168124 [24905980, 25430268] | 25165824 | 166719488 | 0 / -262144 | censored / 2412470 |
| S11 | 154537988 → 129369864 | 25168124 [24905980, 25430268] | 25165824 | 166907904 | 0 / 0 | 5956 / 2416130 |
| S12 | 154537988 → 129369864 | 25168124 [24905980, 25430268] | 25165824 | 166969344 | 0 / 4096 | 6002 / 2417062 |
| S13 | 330698756 → 129369864 | 201328892 [201066748, 201591036] | 201326592 | 134418432 | 203137024 / 203550720 | 1953849 / 2375499 |
| S14 | 330698756 → 129369864 | 201328892 [201066748, 201591036] | 201326592 | 134447104 | 203083776 / 203505664 | 10222 / 2428877 |
| S15 | 330698756 → 129369864 | 201328892 [201066748, 201591036] | 201326592 | 134430720 | 203137024 / 203550720 | censored / 2429941 |
| S16 | 350900032 → 321537838 | 29362194 [29100050, 29624338] | 29360128 | 328966144 | 35196928 / 35266560 | 5108 / 2429597 |
| S17 | 350900032 → 321537838 | 29362194 [29100050, 29624338] | 29360128 | 328790016 | 35213312 / 35287040 | 5254 / 2444183 |
| S18 | 350900032 → 321537838 | 29362194 [29100050, 29624338] | 29360128 | 328790016 | 35213312 / 35282944 | 1650383 / 2429525 |
| S19 | 556420928 → 321537838 | 234883090 [234620946, 235145234] | 234881024 | 337104896 | 224075776 / 224403456 | 1220827 / 2430182 |
| S20 | 556420928 → 321537838 | 234883090 [234620946, 235145234] | 234881024 | 337481728 | 224010240 / 224468992 | 1567027 / 2379665 |
| S21 | 556420928 → 321537838 | 234883090 [234620946, 235145234] | 234881024 | 337440768 | 224010240 / 224727040 | 1477289 / 2395682 |
| S22 | 495676684 → 449537274 | 46139410 [45877266, 46401554] | 46137344 | 478035968 | 23990272 / 23777280 | 1698810 / 2669725 |
| S23 | 495676684 → 449537274 | 46139410 [45877266, 46401554] | 46137344 | 477528064 | 24002560 / 23531520 | 1728809 / 2678802 |
| S24 | 495676684 → 449537274 | 46139410 [45877266, 46401554] | 46137344 | 478031872 | 24002560 / 24051712 | 2062759 / 2631312 |
| S25 | 818638616 → 449537798 | 369100818 [368838674, 369362962] | 369098752 | 463405056 | 313430016 / 313950208 | 432588 / 2651166 |
| S26 | 818638616 → 449537798 | 369100818 [368838674, 369362962] | 369098752 | 463147008 | 313430016 / 313430016 | 1274501 / 2588781 |
| S27 | 818638616 → 449537798 | 369100818 [368838674, 369362962] | 369098752 | 463044608 | 313430016 / 313602048 | 1506903 / 2660046 |
| S28 | 548966622 → 129355290 | 419611332 [419349188, 419873476] | 419495944 | 134856704 | 402796544 / 403345408 | 2112681 / 2656730 |
| S29 | 548966622 → 129420900 | 419545722 [419283578, 419807866] | 419495944 | 134979584 | 402796544 / 403599360 | censored / 2620930 |
| S30 | 548966622 → 129355290 | 419611332 [419349188, 419873476] | 419495944 | 134897664 | 402796544 / 403488768 | censored / 2729648 |
| S31 | 1372516616 → 449523092 | 922993524 [922731380, 923255668] | 922877960 | 463581184 | 819281920 / 819830784 | 1609840 / 2678866 |
| S32 | 1372516616 → 449523092 | 922993524 [922731380, 923255668] | 922877960 | 463581184 | 819277824 / 819798016 | censored / 2735363 |
| S33 | 1372516616 → 449523092 | 922993524 [922731380, 923255668] | 922877960 | 463355904 | 819281920 / 819576832 | 880621 / 2791996 |
| S34 | 146149048 → 129369846 | 16779202 [16517058, 17041346] | 16777216 | 157999104 | 0 / -262144 | 2045630 / 2716413 |
| S35 | 146149048 → 129369846 | 16779202 [16517058, 17041346] | 16777216 | 158060544 | 0 / -262144 | 1323872 / 2633476 |
| S36 | 146149048 → 129369846 | 16779202 [16517058, 17041346] | 16777216 | 157601792 | 0 / -729088 | censored / 2628248 |
| S37 | 162926264 → 129369846 | 33556418 [33294274, 33818562] | 33554432 | 134168576 | 40726528 / 40812544 | 10481 / 2641838 |
| S38 | 162926264 → 129369846 | 33556418 [33294274, 33818562] | 33554432 | 134098944 | 40726528 / 40816640 | 11074 / 2605803 |
| S39 | 162926264 → 129369846 | 33556418 [33294274, 33818562] | 33554432 | 134365184 | 40726528 / 41013248 | 2121211 / 2532029 |

### Input dropped

| ID | Allocator before → after | Net bytes returned [lower, upper] | Named component | memory.current after | Cgroup fall: immediate / window end | Settled after / observed window (µs) |
|---|---|---|---:|---:|---|---|
| S01 | 129369188 → 769440 | 128599748 [128337604, 128861892] | 128000000 | 157208576 | 0 / 176128 | censored / 2459318 |
| S02 | 129369188 → 769440 | 128599748 [128337604, 128861892] | 128000000 | 157298688 | 0 / -4096 | 264430 / 2393633 |
| S03 | 129369188 → 769440 | 128599748 [128337604, 128861892] | 128000000 | 157044736 | 262144 / 262144 | censored / 2425891 |
| S04 | 129369268 → 769520 | 128599748 [128337604, 128861892] | 128000000 | 157478912 | 0 / 0 | 1883558 / 2408650 |
| S05 | 129369268 → 769520 | 128599748 [128337604, 128861892] | 128000000 | 157483008 | 0 / 258048 | 718740 / 2476307 |
| S06 | 129369268 → 769520 | 128599748 [128337604, 128861892] | 128000000 | 157003776 | 0 / 0 | censored / 2384388 |
| S07 | 129369268 → 769520 | 128599748 [128337604, 128861892] | 128000000 | 141963264 | 0 / -4096 | censored / 2435899 |
| S08 | 129369268 → 769520 | 128599748 [128337604, 128861892] | 128000000 | 141758464 | 0 / -4096 | censored / 2369130 |
| S09 | 129369268 → 769520 | 128599748 [128337604, 128861892] | 128000000 | 141991936 | 0 / 262144 | censored / 2435233 |
| S10 | 129369256 → 769508 | 128599748 [128337604, 128861892] | 128000000 | 166981632 | 0 / -4096 | censored / 2411578 |
| S11 | 129369256 → 769508 | 128599748 [128337604, 128861892] | 128000000 | 166907904 | 0 / -86016 | 772667 / 2405431 |
| S12 | 129369256 → 769508 | 128599748 [128337604, 128861892] | 128000000 | 166965248 | 0 / -28672 | 772604 / 2397204 |
| S13 | 129369256 → 769508 | 128599748 [128337604, 128861892] | 128000000 | 134004736 | 0 / 4096 | 6310 / 2418342 |
| S14 | 129369256 → 769508 | 128599748 [128337604, 128861892] | 128000000 | 134025216 | 0 / -8192 | 1776011 / 2419700 |
| S15 | 129369256 → 769508 | 128599748 [128337604, 128861892] | 128000000 | 134017024 | 0 / 0 | censored / 2430935 |
| S16 | 321537230 → 769586 | 320767644 [320505500, 321029788] | 320007816 | 255094784 | 73801728 / 73953280 | 16704 / 2429531 |
| S17 | 321537230 → 769586 | 320767644 [320505500, 321029788] | 320007816 | 255176704 | 73539584 / 73773056 | censored / 2449109 |
| S18 | 321537230 → 769586 | 320767644 [320505500, 321029788] | 320007816 | 255176704 | 73543680 / 74043392 | censored / 2472945 |
| S19 | 321537230 → 769586 | 320767644 [320505500, 321029788] | 320007816 | 262975488 | 73801728 / 73953280 | 22181 / 2448250 |
| S20 | 321537230 → 769586 | 320767644 [320505500, 321029788] | 320007816 | 263331840 | 73691136 / 74211328 | 247457 / 2378547 |
| S21 | 321537230 → 769586 | 320767644 [320505500, 321029788] | 320007816 | 262918144 | 73805824 / 73908224 | 1140161 / 2391108 |
| S22 | 449536666 → 769598 | 448767068 [448504924, 449029212] | 448007240 | 86224896 | 392024064 / 392708096 | 1987739 / 2538611 |
| S23 | 449536666 → 769598 | 448767068 [448504924, 449029212] | 448007240 | 85553152 | 392445952 / 392728576 | censored / 2626681 |
| S24 | 449536666 → 769598 | 448767068 [448504924, 449029212] | 448007240 | 86073344 | 391909376 / 392708096 | 749051 / 2660053 |
| S25 | 449537190 → 769598 | 448767592 [448505448, 449029736] | 448007764 | 70426624 | 392458240 / 392740864 | 2080217 / 2618635 |
| S26 | 449537190 → 769598 | 448767592 [448505448, 449029736] | 448007764 | 70852608 | 392294400 / 392740864 | censored / 2584802 |
| S27 | 449537190 → 769598 | 448767592 [448505448, 449029736] | 448007764 | 70512640 | 392359936 / 392740864 | 1245194 / 2585134 |
| S28 | 129420860 → 820338 | 128600522 [128338378, 128862666] | 128000000 | 134307840 | 0 / 102400 | censored / 2651292 |
| S29 | 129420860 → 820338 | 128600522 [128338378, 128862666] | 128000000 | 134176768 | 0 / -32768 | 2063836 / 2651570 |
| S30 | 129420860 → 820338 | 128600522 [128338378, 128862666] | 128000000 | 134205440 | 0 / 4096 | 2539419 / 2741844 |
| S31 | 449588782 → 820416 | 448768366 [448506222, 449030510] | 448007764 | 71106560 | 391925760 / 392749056 | 1972386 / 2738893 |
| S32 | 449588782 → 820416 | 448768366 [448506222, 449030510] | 448007764 | 70578176 | 392482816 / 392744960 | 1573114 / 2705251 |
| S33 | 449588782 → 820416 | 448768366 [448506222, 449030510] | 448007764 | 71184384 | 391876608 / 392749056 | 2504850 / 2762363 |
| S34 | 129369238 → 769490 | 128599748 [128337604, 128861892] | 128000000 | 158261248 | 0 / -77824 | 1329778 / 2739864 |
| S35 | 129369238 → 769490 | 128599748 [128337604, 128861892] | 128000000 | 158322688 | 0 / 253952 | censored / 2621592 |
| S36 | 129369238 → 769490 | 128599748 [128337604, 128861892] | 128000000 | 158068736 | 262144 / 258048 | 1886669 / 2584542 |
| S37 | 129369238 → 769490 | 128599748 [128337604, 128861892] | 128000000 | 134082560 | 0 / 4096 | censored / 2569729 |
| S38 | 129369238 → 769490 | 128599748 [128337604, 128861892] | 128000000 | 134270976 | -262144 / -262144 | 1285910 / 2536279 |
| S39 | 129369238 → 769490 | 128599748 [128337604, 128861892] | 128000000 | 134078464 | 0 / 0 | 7023 / 2464824 |

### Workload scope ended

| ID | Allocator before → after | Net bytes returned [lower, upper] | Named component | memory.current after | Cgroup fall: immediate / window end | Settled after / observed window (µs) |
|---|---|---|---:|---:|---|---|
| S01 | 834970 → 764185 | 70785 [-191359, 332929] | not derived | 157032448 | 262144 / 4096 | 46826 / 2443730 |
| S02 | 834970 → 764185 | 70785 [-191359, 332929] | not derived | 157302784 | 0 / 4096 | 5710 / 2426721 |
| S03 | 834970 → 764185 | 70785 [-191359, 332929] | not derived | 157044736 | 0 / -262144 | censored / 2414649 |
| S04 | 835050 → 764265 | 70785 [-191359, 332929] | not derived | 157478912 | 0 / -4096 | 1459061 / 2409781 |
| S05 | 835050 → 764265 | 70785 [-191359, 332929] | not derived | 157224960 | 0 / -262144 | 72835 / 2375301 |
| S06 | 835050 → 764265 | 70785 [-191359, 332929] | not derived | 157265920 | 0 / 45056 | 1145293 / 2510658 |
| S07 | 835050 → 764265 | 70785 [-191359, 332929] | not derived | 141967360 | 262144 / 262144 | 1313268 / 2437033 |
| S08 | 835050 → 764265 | 70785 [-191359, 332929] | not derived | 141762560 | 0 / 0 | 595046 / 2425514 |
| S09 | 835050 → 764265 | 70785 [-191359, 332929] | not derived | 141729792 | 0 / 0 | 354853 / 2375578 |
| S10 | 835038 → 764253 | 70785 [-191359, 332929] | not derived | 167247872 | -262144 / -278528 | censored / 2405419 |
| S11 | 835038 → 764253 | 70785 [-191359, 332929] | not derived | 166993920 | 0 / -262144 | 75417 / 2456705 |
| S12 | 900648 → 829863 | 70785 [-191359, 332929] | not derived | 166993920 | 0 / -262144 | 1367235 / 2422015 |
| S13 | 835038 → 764253 | 70785 [-191359, 332929] | not derived | 134000640 | 0 / -126976 | 2032171 / 2438538 |
| S14 | 835038 → 764253 | 70785 [-191359, 332929] | not derived | 134033408 | 0 / -262144 | 848362 / 2444160 |
| S15 | 835038 → 764253 | 70785 [-191359, 332929] | not derived | 134017024 | 0 / -106496 | censored / 2427531 |
| S16 | 835116 → 764331 | 70785 [-191359, 332929] | not derived | 254943232 | 0 / -266240 | 2211252 / 2443660 |
| S17 | 835116 → 764331 | 70785 [-191359, 332929] | not derived | 254943232 | 0 / 262144 | censored / 2461222 |
| S18 | 835116 → 764331 | 70785 [-191359, 332929] | not derived | 254939136 | -262144 / -262144 | censored / 2436751 |
| S19 | 835116 → 764331 | 70785 [-191359, 332929] | not derived | 262823936 | 0 / -266240 | 1539274 / 2409662 |
| S20 | 835116 → 764331 | 70785 [-191359, 332929] | not derived | 262811648 | 0 / -4096 | censored / 2394915 |
| S21 | 835116 → 764331 | 70785 [-191359, 332929] | not derived | 262815744 | 0 / -266240 | 1675670 / 2418566 |
| S22 | 835065 → 764450 | 70615 [-191529, 332759] | not derived | 85540864 | 0 / 266240 | 2383919 / 2610331 |
| S23 | 835065 → 764450 | 70615 [-191529, 332759] | not derived | 85270528 | 0 / -4096 | censored / 2534922 |
| S24 | 835065 → 764450 | 70615 [-191529, 332759] | not derived | 85274624 | 0 / 0 | 1198979 / 2650978 |
| S25 | 835065 → 764450 | 70615 [-191529, 332759] | not derived | 70144000 | 0 / 0 | 1112004 / 2607668 |
| S26 | 835065 → 764450 | 70615 [-191529, 332759] | not derived | 70406144 | 0 / 0 | 2069282 / 2658188 |
| S27 | 835065 → 764450 | 70615 [-191529, 332759] | not derived | 70131712 | 0 / -4096 | censored / 2618238 |
| S28 | 820199 → 749414 | 70785 [-191359, 332929] | not derived | 134205440 | 0 / 0 | 2486468 / 2717261 |
| S29 | 820199 → 749414 | 70785 [-191359, 332929] | not derived | 134209536 | 0 / 4096 | 2404043 / 2776367 |
| S30 | 820199 → 749414 | 70785 [-191359, 332929] | not derived | 134201344 | 0 / 4096 | 1462185 / 2696697 |
| S31 | 820282 → 749667 | 70615 [-191529, 332759] | not derived | 70283264 | 0 / -262144 | 1746233 / 2731203 |
| S32 | 820282 → 749667 | 70615 [-191529, 332759] | not derived | 70316032 | 0 / 0 | 226058 / 2743217 |
| S33 | 820282 → 749667 | 70615 [-191529, 332759] | not derived | 70311936 | 0 / -266240 | 1218080 / 2706135 |
| S34 | 835020 → 764235 | 70785 [-191359, 332929] | not derived | 158339072 | 0 / -4096 | 1599606 / 2677027 |
| S35 | 835020 → 764235 | 70785 [-191359, 332929] | not derived | 158068736 | 0 / 4096 | 2344904 / 2556156 |
| S36 | 835020 → 764235 | 70785 [-191359, 332929] | not derived | 158072832 | 0 / 262144 | censored / 2596662 |
| S37 | 835020 → 764235 | 70785 [-191359, 332929] | not derived | 134078464 | 0 / -262144 | 1012683 / 2623315 |
| S38 | 835020 → 764235 | 70785 [-191359, 332929] | not derived | 134270976 | 0 / -4096 | 2293883 / 2580999 |
| S39 | 835020 → 764235 | 70785 [-191359, 332929] | not derived | 134078464 | 0 / 0 | 284895 / 2595910 |

“Workload scope ended” is after dropping context, runtime and schema.
Observer, pool and trace remain alive. It is not a reading after process death.
The 400-read windows slept 5 ms between readings; actual elapsed time is shown.
No late or eventual physical return is inferred from these short windows.

## One-extra-group capacity boundary

S34–S36: G=1048576, each result has 16777216 buffer bytes.
S37–S39: G=1048577, each has 33554432.
The second retains **exactly twice** the first, as predicted before execution.
The table capacity does not change at this boundary. Both output vectors
grow from 1048576 to 2097152 elements and full output keeps their allocations.
The logical result grows by 16 bytes. Neither all-process nor cgroup charge
is claimed to double. Source inventory and capacity rules are S4/S6 in the
[frozen derivation](teardown-derivation.md#capacity-boundary).

## What is still unknown

- Absolute post-drop whole-process counts cannot be derived from the named
  buffers alone. Runtime, observer, metadata and their concurrent changes remain.
- Source-derived payload destruction is not a contractual bound on physical
  cgroup charge. The amount and timing of page return remain unpredicted.
- The net result/cancelled-state drop lower bounds remain undecided under the
  recorded counter intervals. Direct Arrow capacity checks do not remove that
  uncertainty.
- No error/refusal cleanup experiment ran in this series. No behavior of an
  unobserved zero-byte free is inferred.
- Pool-effect readings expose registered-handle lifetime, not ownership of
  every surviving output buffer or the exact completion of destruction.
- These conditions do not cover spilling, other partitions, batches, types,
  aggregates, allocator policies, architectures or concurrent server work.
- No production admission design, adapter or existing Lean file changed.
  No OOM guarantee follows from this stage.

## Stage close

### Observed
All 39 scheduled attempts completed their intended paths. Controls passed.
Result capacities matched, including the exact 2× boundary. Release and
unregistration can precede destruction of large retained allocations.
Each attempted run and each drop is reported above.

### Proved or derived
Pinned source predicts named buffer sizes, control sequence and field-drop
order. This stage adds no Lean theorem. The parity check is a tested sequence,
not universal observational equivalence.

### Unknown
Whole-process residuals, eventual physical release and unmeasured paths remain
unknown. Counter-overlapping lower-bound predictions remain undecided.

### Blocked
None in Stage 1. The original observation-boundary block was explicitly
resolved by the user's acceptance of pool-effect coverage.

Predictions: controls, exact capacities and cancellation triggers supported;
named cancellation state consistent within H intervals; net result/cancellation
drop lower bounds undecided; input net lower bounds supported; none contradicted.
Absolute counters and cgroup settlement had no point prediction.

Procedure change: verify interface event visibility before freezing. Carry
its three limits into each datasheet. Separate source components, direct
capacity checks, net process changes and physical charge.

Next stage: Stage 2 is clear to start. No further Stage 1 measurements are scheduled.
