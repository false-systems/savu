# Abstract cooperative-memory contract

## Result and explicit amendment

The isolated Lean 4 package `contract-spec/`, namespace
`CooperativeContract`, proves authorization, conditional safety and same-state
detection. It also checks all five requested failure traces.

The continuation explicitly adds **valid initialization: B + M ≤ L** at the
empty start. The user authorized proceeding after the original counterexample
identified this omission. This is a new, named hypothesis, not a silent change
to the original theorem. Original Lean files, including the first model and
its refutation, remain unchanged. No admission logic or adapter changed.

The original unconditional `AuthorizationClaim` is still refuted:
L = 0, B = 0, M = 1, no consumers and no actions. All envelope conditions hold,
but C + B + M = 1 > L. The new theorem is named `authorization` and explicitly
requires `ValidInitialization`. The original `SafetyClaim` is not asserted
as a theorem either; the proved `safety` has that same explicit hypothesis.

## 1. Ambiguities and choices, recorded before the proofs

1. **Initialization.** Start with no registered consumers, zero commitments,
   zero holdings and zero background. The zero-action state is reachable.
   The authorized continuation restricts proofs to B + M ≤ L. All byte values
   remain natural numbers, including zero.
2. **Finite population.** A history has a finite universe `Fin n` of identifiers.
   Registration flags select its live consumers. Nothing assumes a constant
   number of live consumers.
3. **Existence and ownership.** Only registered consumers may own consumer
   memory. Inactive slots have zero commitment, holdings and step under the
   envelope. Unowned charge belongs to background.
4. **Classes.** Class 1 has step zero; class 2 has a positive natural step.
   Class 3 has no finite-step representation in the core model. Its example
   explicitly extends the state with a consumer having no step field.
5. **Step lifetime.** Registration selects a step, immutable while live.
   Retirement requires both holdings and commitment zero, then clears the step.
6. **Allowance.** B is an upper bound, not necessarily the exact live-step sum.
   Registration does not silently enforce the sum bound. An excessive sum
   violates an envelope hypothesis.
7. **Envelope lifetime.** State conditions are hypotheses where used, not
   postconditions secretly enforced on environment moves. Grow and background
   changes may leave the envelope.
8. **Atomicity.** A core transition contains its check and update together.
   There is no pending checked-but-unrecorded grant. Atomicity is structural.
   The non-atomic example uses an explicitly different relation.
9. **Request and refusal.** Requests require registration. Equality at the
   limit and zero requests are allowed. Requests satisfying the check are
   granted; failing checks leave the state unchanged.
10. **Release arithmetic.** Require r ≤ committed(c), so a valid release does
    not rely on natural subtraction silently truncating an over-release.
11. **Release timing.** Release reduces commitment only. It does not free
    holdings or require a safe post-state by definition. Its exact envelope
    preservation requirement is proved separately below.
12. **Environment.** Grow adds holdings to a live consumer. Shrink requires
    its amount no larger than holdings. Background can become any natural
    value. None changes commitment.
13. **Readings.** A returned reading equals true charge of a state already in
    the history, possibly the current state (zero delay). It is not noisy.
    `ReadAt` names the exact same-state relationship used in detection.
14. **Difference.** O - C is natural, saturating subtraction, not signed debt.
15. **Reading-triggered retirement.** The requested broken rule zeros a
    consumer's commitment because a reading rose, without changing its holdings.
    A subsequent grant spends that falsely freed budget. This is distinct
    from safely retiring an empty consumer.
16. **Empirical mapping.** Treat a whole measured process as one candidate
    consumer. Pool reserved bytes proxy C; allocator bytes proxy holdings.
    Candidate step is max(0, largest same-sample allocator-minus-pool gap).
    This is not the repository's separate kernel-debt metric.
17. **Empirical margin and coverage.** No M was specified. Keep it symbolic
    and report how much room remains for it. Do not substitute the old
    pressure-guard allowance for M. Missing runs stay unknown; refused runs
    only describe their observed prefix.

These choices preceded the continuation proofs. The abstract model itself
contains no query-engine, column-format or operating-system concepts.

## 2. Proved statements and exact hypotheses

Every statement below is universally quantified over a finite identifier
universe, natural-valued policy and appropriate states unless a concrete
example is named. `Envelope` includes conditions 1–4; core transitions supply
atomicity (condition 5).

| Theorem | Hypotheses | Conclusion |
|---|---|---|
| `initialAuthorized` | B + M ≤ L | C(initial) + B + M ≤ L |
| `transitionAuthorized` | Transition p s t; C(s) + B + M ≤ L | C(t) + B + M ≤ L |
| `traceAuthorized` | B + M ≤ L; Trace p history | Every state in history is authorized |
| `authorization` | B + M ≤ L; Reachable p s | C(s) + B + M ≤ L |
| `envelopeCharge` | Envelope p s | trueCharge(s) ≤ C(s) + B + M |
| `safety` | B + M ≤ L; Reachable p s; Envelope p s | trueCharge(s) ≤ L |
| `detection` | Envelope p s; O = trueCharge(s) | O - C(s) ≤ B + M |
| `releaseEnvelopeIff` | Envelope p s; consumer c registered | Envelope after commitment-only subtraction of r iff held(c) ≤ committed(c) - r + step(c) |

For an actual release transition, r ≤ committed(c) is additionally required.
The last equivalence itself is also valid for saturating subtraction, so it
does not need that arithmetic guard to hold. To preserve condition 1, memory
must already have been reduced enough to satisfy the displayed postcondition.
It need not fall by exactly r if the consumer already had unused commitment
or step slack. A reading increase alone establishes none of this.

Authorization does not require the envelope: environment moves do not alter C.
Safety does require it. Detection requires neither valid initialization nor
reachability, but both sides of the comparison must refer to the same state.

Supporting finite-sum lemmas establish zero totals, splitting off one identifier,
monotonicity, addition, and the exact replacement balance
`total(replace f c v) + f(c) = total(f) + v`. They use only Lean's standard
library, not Mathlib.

### Non-vacuous bounded execution

`Examples.boundedWitness` checks a reachable class-2 execution:
L = 5, B = 1, M = 1; register with step 1, grant 3, grow holdings to 4,
then raise background to 1. The endpoint satisfies the envelope and has
true charge exactly 5. The initialized theorems are not vacuous.

## 3. Concrete failure traces

All five examples use valid initialization, with limit 1 byte and B = M = 0.
Tuples show (commitment, holdings).
The bounded witness above separately exercises positive B and M.

### Stale comparison

`staleTrace`, `staleEnvelope`, `staleComparison`:

Empty → register (0,0) → grant (1,0) → grow (1,1) → shrink (1,0)
→ release (0,0). The reading O = 1 comes from (1,1).
Compared with the final C = 0, O - C = 1 > B + M = 0.

Lean checks every state of this trace satisfies the envelope. No invalid
release or non-atomic action is needed. Same-state detection is not refuted.

### Non-atomic decisions

`nonAtomicTrace`:

Empty → register two consumers → both check a 1-byte grant against C = 0
→ record both grants. Each stale check passes 0 + 1 ≤ 1.
The resulting C = 2 violates authorization.

The registered prefix is a core trace and satisfies the envelope.
The final edge is explicitly `SplitDecision.twoGrants`, not a core transition.
The example does not falsely claim the atomic theorem admits this execution.

### Retiring commitment because a reading rose

`retireOnRiseTrace`:

Empty → register (0,0) → grant (1,0), old reading 0 → grow (1,1),
new reading 1 → incorrectly zero commitment (0,1) → grant again (1,1)
→ grow again (1,2). The final charge is 2 > L = 1, while C = 1
still fits authorization.

The reading-triggered edge is explicitly `RetireOnRise`.
It leaves memory alive and breaks condition 1 at (0,1).
The final state also violates condition 1. This demonstrates why the envelope
is essential; it is not a counterexample to the conditional safety theorem.
The earlier zero reading is from a state in the checked prefix.

### One class-3 consumer

`class3Trace`:

Start with an empty bounded system and an absent extra consumer → register
that extra consumer → grow its holdings from 0 to 2 without a grant.
Charge is 2 > L = 1; the bounded system's commitment remains zero.

`WithUnbounded` has a registration flag and holdings for this extra consumer,
but no step for it. `UnboundedMove` is an explicit extension, not a disguised
class-2 consumer. The core envelope cannot cover that consumer.

### Release before giving up memory

`earlyReleaseTrace`:

Empty → register (0,0) → grant (1,0) → grow (1,1) → release (0,1).
The release is a valid commitment-only core transition. Authorization still
holds, but condition 1 would require 1 ≤ 0 + 0, which is false.

The release does not itself raise true charge above L. Its immediate failure
is the envelope. Reusing the resulting apparent room can lead to excess
charge, as the preceding retirement example demonstrates.
`releaseEnvelopeIff` gives the exact requirement needed to prevent this
failure without silently changing the existing release relation.

## 4. Candidate envelope from committed group-count evidence

**Historical table:** this section records the data available at proof commit
`6f2cfb0`. A later, separately authorized [rerun](group-count-rerun.md) supplies
a third valid high-cardinality observation without recovering the damaged one.
Including that attempt leaves the candidate step unchanged at 70,207,750 bytes;
the candidate declared peak becomes 263,462,912 bytes and room for M becomes
203,200,250 bytes. All original caveats and the historical unknown remain.

**Every numeric entry in this table is part of a candidate calculation, not
a contractual bound or a newly measured result.** No new workload ran.

Source: [committed group-count summaries](evidence/group-count-runs.jsonl),
with settings and warnings from the [group-state report](group-state-report.md).
There are 11 valid metric summaries and one explicit parse-error record.
For each configuration take the largest valid sampled pool peak and the
nonnegative part of the largest valid same-sample gap. Do not subtract the
independent allocator and pool peaks.

The candidate physical limit L is the recorded cgroup limit, 536,870,912 bytes
(512 MiB). The underlying pool setting was 469,762,048 bytes (448 MiB);
it is not silently substituted for L. All inputs were owned 8,192-row batches,
with 16 million total rows. The comparison uses one candidate consumer, hence
candidate B = candidate step. It does not establish a bound for concurrent
consumers.

| Candidate configuration: distinct groups | Valid summaries | Candidate L (bytes) | Candidate peak declared C (bytes) | Candidate step (bytes) | Candidate step / L | Candidate C + step (bytes) | Would the observed declared peak fit the invariant? |
|---:|---:|---:|---:|---:|---:|---:|---|
| 1,000 | 3/3 | 536,870,912 | 129,162,976 | 0* | 0.0000%* | 129,162,976 | Yes if candidate M ≤ 407,707,936 bytes |
| 100,000 | 3/3 | 536,870,912 | 133,446,272 | 2,148,659 | 0.4002% | 135,594,931 | Yes if candidate M ≤ 401,275,981 bytes |
| 1,000,000 | 3/3 | 536,870,912 | 179,251,456 | 35,080,422 | 6.5342% | 214,331,878 | Yes if candidate M ≤ 322,539,034 bytes |
| 16,000,000 | 2/3; partial | 536,870,912 | 263,430,144† | 70,207,750† | 13.0772%† | 333,637,894† | Valid observed prefixes fit if candidate M ≤ 203,233,018 bytes; third run and full completion unknown |

*The largest signed gap at 1,000 groups was -14,651 bytes. Zero is its
explicit nonnegative projection, not missing data converted to zero and not
evidence of a cooperative class-1 consumer. The sampler's counter uncertainty
at these maxima was 131,072 bytes. No uncertainty cushion has been silently
added to the requested observed candidate.

†The third 16-million-group summary is damaged. These are maxima over the two
valid summaries, not known maxima over all three runs. No record was repaired,
imputed, discarded without a warning, or replaced by a new run.

The table answers a conditional arithmetic question:
**candidate C_peak + candidate step + M ≤ candidate L**.
For a larger M, that observed peak would not fit. Since M is not established,
an unconditional “admitted” verdict is unknown for every configuration.
Sampled C peaks also do not reconstruct every request, including refused
requests. The table therefore does not prove that every request would have
been granted or that a refused query would finish.

The first three configurations completed successfully in their recorded runs.
The 16-million-group configurations were cooperatively refused; their later
memory demand is unknown. These candidate values suggest room rather than
an almost-empty envelope for the observed windows: even the largest valid
candidate leaves 203,233,018 bytes for a margin. They do not establish usable
contractual steps, a safe margin, or feasibility of the unobserved continuation.

## Validation and preserved boundaries

Build with `cd contract-spec && lake build`. Both the original target and
`ContractContinuation` build under Lean 4.35.0, with warnings treated as errors.
There are no external packages, proof gaps, newly declared axioms or native
decision shortcuts.

The original five-theorem audit still finds no axiom dependencies.
The continuation audits every declaration in namespace `CooperativeContract`
and permits only Lean's existing `propext` and `Quot.sound` foundations.
It rejects any new assumption, including unfinished-proof axioms.
This distinction is explicit: the new general proofs are not claimed to
have the original concrete refutation's empty axiom dependency set.

The repository's `contract-model` gate includes every new Lean input.
Existing `spec/`, runtime, adapter and prior contract Lean files are unchanged.
The original invalid-initialization refutation remains a checked negative case.
The five concrete traces check the consequences of stale comparisons and
violated assumptions; the positive bounded witness checks an occupied envelope.

A fault control copied only the model and initialized proofs into an isolated
scratch package, then removed g from the grant check. The altered model built,
but the unchanged `transitionAuthorized` proof failed in the grant branch.
The real model was never edited. Its build passed with all 11 jobs, including
the namespace-wide foundation audit. The repository's six-task gate passed;
unchanged tasks may reuse verified input-matched cached results.

## What the model does not cover

- Whether a measured consumer has any contractual finite step.
- Whether allocator bytes accurately represent held physical charge.
- Unsampled spikes, sequential-counter skew, or continuous maxima.
- A justified M, background accounting, or full high-cardinality completion.
- A complete metric summary for the damaged third high-cardinality run.
- A total allowance for other concurrent consumers.
- Implementing registration, release discipline or atomicity in real code.
- Machine-integer overflow, allocation failures or scheduler fairness.
- Distributed coordination or equivalence between the model and Rust binaries.
- Deployment, publication, merging, or a selected enforcement design.

The initialized abstract guarantees are proved. Their applicability to the
measured system remains conditional on hypotheses that measurements alone
have not established.
