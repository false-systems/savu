# Contract model v2: checked re-cover continuation

**Stage 3 is complete under the user's revised transfer semantics.**
The negative result for byte-preserving transfer is retained in the historical
appendix, with its original Lean files unchanged. No production code changed.
The model names no engine. Its source-level guard interpretation is documented
separately below. No query measurements ran in this continuation.

Choices were committed and pushed before proof in `d35cfe0`:
[rounding and re-cover choices](recover-model-choices.md).
The new package is [recover-contract-spec](../recover-contract-spec/).
Namespace: ReCoverContract. Lean 4.35.0, Std only, no external packages.

## Exact contract and rounding

Each finite consumer identity has fixed terms n/d and s, with n≥d>0.
Registration activates a fresh empty slot and checks its charge plus all other
live charges and margin against L. Terms never change. Retired slots retain
historical peaks but contribute zero live charge. Initial M≤L is mandatory.

For integer holdings h, the exact rational envelope is:

`h ≤ floor(n*P/d)+s`, equivalently `d*h ≤ n*P+d*s`.

The ledger charges `Q(P)=ceil(n*P/d)+s` per live consumer.
The invariant is `sum_live Q(P)+M≤L`.
It rounds the **charge**, not the factor. The arithmetic is natural-number
multiplication and division, not floating point. Lean proves
`a≤d*ceil(a/d)<a+d`. Therefore each rounded charge never undercharges the
rational charge and adds less than one byte. The total rounding excess is
less than one byte per live consumer. This does not bound the separate
source-to-process residual or physical-page retention.

The exact integer envelope is deliberately not weakened to the rounded charge.
For k=67/30 and P=1, capacity is two bytes and ledger charge is three.
Re-cover needs P=1 for h=2 but P=2 for h=3. The concrete rational example checks this.

## Retain and re-cover

Retain leaves ledger attribution with the giver. Its attributed holdings,
peak and charge stay unchanged. Passing an external reference does not,
by itself, move the model's accountable holdings.

Re-cover requires distinct live giver and receiver and x≤giver holdings.
It constructs one atomic candidate:
- Receiver holdings become h+x.
- Receiver peak becomes `max(P, ceil(d*(h+x-s)/n))`, with natural subtraction.
- Giver holdings decrease by x; its historical peak does not change.
- If giver holdings become zero, it retires and its entire charge disappears.
  Otherwise it stays live with its unchanged peak and charge.
- Test the ledger **after both changes**. Accept that whole candidate only
  if it fits. On refusal return the identical old state and retain attribution.

No giver commitment is added to the receiver. Lean proves the target is the
smallest peak at least its old P satisfying the receiver's own exact envelope.
It also proves conservation of total holdings during the candidate and that
no historical peak shrinks.

## Theorems and exact hypotheses

[Arithmetic](../recover-contract-spec/ReCoverContract/Arithmetic.lean),
[model](../recover-contract-spec/ReCoverContract/Model.lean),
[facts](../recover-contract-spec/ReCoverContract/Facts.lean),
[examples](../recover-contract-spec/ReCoverContract/Examples.lean).

| Theorem | Hypotheses | Conclusion |
|---|---|---|
| roundingNeverUndercharges / roundingExcessLessThanOne | d>0 | a≤d*ceilDiv(a,d)<a+d |
| exactEnvelope | n≥d>0, integer h,P,s | Floor formulation equals rational cross-multiplication |
| targetLeast / receiverMinimalRise | Fixed terms; proposed final peak q | Target≤q iff q≥old P and receiver's final holdings fit its own envelope |
| authorization | Reachable by the defined atomic transitions, with valid initialization | Rounded live ledger plus M≤L |
| candidateEnvelope / recoverEnvelope | Old envelope; distinct live identities; x≤giver holdings | Accepted candidate and accept/refuse operation preserve the envelope |
| retainEnvelope | Old envelope | Retain preserves it |
| registerEnvelope / grantEnvelope / retireEnvelope | Old envelope; grant live; retirement h=0 | Administrative updates preserve it; their legal transitions separately require authorization |
| conditionalSafety | Reachable state and envelope, including background≤M and zero holdings for inactive identities | True charge≤L |
| chargeDecomposition | Valid fixed terms | Ledger=live peak total+sum_live(Q-P) |
| sameStateDetection | Envelope; O equals true charge of that same state | O-live peak total≤sum_live(Q-P)+M, with natural subtraction |
| retirementReturnsExactly | Live identity and h=0 | Ledger_after+its entire old rounded charge=Ledger_before |
| candidateConservesHoldings | Distinct live identities; x≤giver holdings | True charge is unchanged by atomic re-cover |
| candidatePeaksDoNotShrink | Any candidate arguments | Every historical peak is at least its previous value |

Environment moves can change holdings and background without changing the ledger.
They are not silently forced inside the envelope. Thus safety is conditional,
not a claim that a consumer obeys its datasheet or that physical charge is intercepted.
The proof treats natural numbers as unbounded; machine overflow handling is
an implementation obligation, not established by these theorems.

## Required concrete traces

The pre-transfer states are reachable via checked registration/grant actions.

| Case | Before | Re-cover candidate | Decision |
|---|---|---|---|
| Old forward example | L=1, M=s=0; A k=1,P=1,h=1; B k=2,P=0,h=0 | Move x=1; B needs P=1, charge 2; A empty and retired | Refused. State is identical to before; A retains coverage |
| Old reverse example | L=2, M=s=0; A k=2,P=1,h=2; B k=1,P=0,h=0 | Move x=2; B needs P=2, charge 2; A empty and retired | Granted. Receiver rise is exactly two; resulting envelope holds |

A separate bad-retirement trace deliberately omits the h=0 hypothesis.
L=1, M=s=0, k=1. A has P=1,h=1; B is registered empty.
An unregistration notification is incorrectly treated as retirement.
A becomes inactive while still holding one byte. Ledger charge becomes zero.
**The envelope/registered-ownership condition fails immediately.**
True charge is still one, so immediate safety has not yet failed.
The ledger then grants B one byte; B holds it. True charge becomes two
against L=1 while the ledger is still authorized. The envelope remains false.
This does not refute conditional safety: its hypothesis is absent.
The invalid notification transition is not admitted by the core model.

Stage 1's six cancellation runs observed substantial whole-process growth at
both shrink and unregister. Source field order leaves the aggregate state alive.
Therefore no pool notification supplies a proof of zero holdings.
The original byte-preserving negative traces are retained below, not overwritten.

## Present guard: source model and comparison

Source base: unchanged `crates/savu/src/pressure.rs` at `27d09b9`.
Model: [Guard.lean](../recover-contract-spec/ReCoverContract/Guard.lean).

| Source, function, line | Read from source | Model boundary |
|---|---|---|
| PressureGuard::new, 135–144 | Zero margin or age is invalid | Concrete guard examples use positive margin; validity is explicit |
| reserve_with, 177–195 | Under lock, read available; refuse g>available; otherwise add g to pending | Positive request arithmetic and final pending outcome |
| observe_status, 198–221 | Reject unavailable/future/stale samples; available=saturating(remaining-M-pending) | valid flag represents these checks; remaining=L-O for the selected limiting account |
| PressurePool::try_grow, 308–323 | Zero bypasses guard; positive obtains permit; inner failure rolls back it | Zero case and sequential rollback model |
| PressurePool::grow, 285–299 | Infallible growth bypasses refusal but adds pending | Explicit infallible counterexample |
| PressurePool::shrink, 300–306; GrowthPermit::drop, 75–89 | Shrink releases promises; underflow is an error, not saturation | shrinkPending requires r≤pending |

The guard tracks current outstanding promises Q, not the query's monotone P.
For positive g with a valid observation, it checks
`g≤(L-O)-M-Q`, all subtractions saturating.
Lean proves an accepted **positive** request implies `O+M+Q+g≤L`.
It does not infer that O is exact current holdings, or that g covers future
scaled growth. Zero and infallible paths do not establish that inequality.

**Extra sufficient condition:** if the post-decision scaled ledger is at most
O+Q+g, and the post-state envelope holds, guardSafeWithCoverage proves true
charge≤L. That coverage bridge is not established by the guard itself.
A physical interpretation also needs the observation/account and growth bounds
to refer to the same protected charge. This model is not Rust-binary equivalence
or a new interleaving refinement; prior pressure proofs remain separate.

Concrete comparisons, checked by Lean:
- **Safe refusal:** L=3,M=1,k=1,P=1,h=1,Q=1,O=1,g=1. Guard available is zero,
  so it refuses. Ledger admits P'=2 since 2+1≤3. Holdings two plus background
  one are safe. This illustrates overlapping observed usage and pending promises.
- **Uncovered grant:** L=2,M=1,k=2,P=0,h=0,Q=0,O=0,g=1. Guard grants.
  Scaled ledger refuses, since ceil(2*1)+1=3>2. The envelope permits later
  h=2 and background=1, exceeding L. The immediate grant allocates no memory;
  it is unsafe as a guarantee for all later envelope-permitted states, not
  necessarily an immediate over-limit allocation.
- Zero-byte acceptance with an invalid observation supplies no positive-budget
  theorem. Infallible growth can increase promises beyond the limit.
  A sequential inner-pool refusal returns the old pending value.

The recorded varying-Utf8 16M refusals requested 469762048 bytes, with available
468581628, 468253948 and 468049148 in the three attempts.
The [post-mortem](string-key-post-mortem.md) identifies the same outstanding-
promise deduction. The small trace illustrates the mechanism; it is not an
exact reconstruction of unrecorded O/Q at those historical calls.

## Validation and stage close

The package builds with no proof placeholders or new axioms.
Its namespace audit permits only the declared standard propext/Quot.sound
foundations. A division convenience and an automation-generated proof initially
introduced Classical.choice; constructive arithmetic replaced those dependencies.
The audit was not widened. The old negative-result package remains unchanged.

A deliberate mutation removed the candidate ledger check. The unchanged
authorization proof failed. Restoration was byte-identical and the build passed.
Logs are in [evidence/recover-model](evidence/recover-model/).
The required gate includes every source input in the new package.

### Observed
No new measurement. All earlier per-run evidence remains unchanged.

### Proved or derived
Re-cover authorization, conditional safety, envelope preservation, minimal
receiver peak, safe rounding, detection and exact retirement charge.
The requested forward refusal, reverse rise of two, invalid retirement trace
and both guard/ledger disagreement directions check.

### Unknown
Contractual engine residuals, physical observation error, overflow/refinement,
a production zero-holdings signal and exact historical per-call guard observations.

### Blocked
None in Stage 3. The earlier transfer decision resolved the historical block.

Predictions: no new measurements; the requested concrete model outcomes hold.
Procedure change: separate commitment, exact envelope and rounded charge;
re-cover at receiver terms and validate the complete atomic candidate.
Next: Stage 4 can start using committed evidence only, with replay coverage explicit.

## Historical negative result, preserved

The following is the prior stop report. Its statuses describe that earlier
attempt, not the resumed program. Its refuted rule is not the new re-cover rule.

### Peak-commitment contract v2: transfer counterexample and stop

**Stage 3 is stopped.** The literal byte-preserving transfer branch does not
preserve authorization or the envelope when registered factors differ.
Lean checks the concrete traces and the negations of those universal claims.
This is not a completed v2 safety proof or a refutation of every possible
transfer interpretation. A choice about transfer semantics is required.

The choices below were committed and pushed at `935b0e1` before proof.
Stages 1 and 2 are closed. No measurement ran in Stage 3.
New work lives in peak-contract-spec and namespace PeakContractV2.
Existing Lean files, admission logic and adapter stay unchanged.

### Ambiguities and choices, recorded before proof

1. **Consumer and identity.** Use a finite set of registered units of work.
   Each slot registers at most once. Its factor and slack stay fixed.
   Retired slots keep historical peak data but contribute zero live charge.
2. **Bytes and factors.** Bytes are natural numbers. First check the
   nonnegative integer-factor subdomain, with k at least one. This is enough
   to refute a universal scaling claim if it fails here. It is not a rounding
   scheme for the rational datasheet factors, nor a completed rational model.
3. **Allowance.** Registration adds s to live charge at P=0 and checks the
   full ledger plus margin against the limit. No uncharged registration slack
   is assumed. Start requires M≤L.
4. **Peak grant.** A grant increases P only after the full scaled-charge
   check. No ordinary release lowers P. Retirement requires zero holdings
   and removes the consumer's entire live kP+s charge. Historical P remains.
5. **Environment.** Growth, shrink and background are environment moves.
   The envelope is an explicit state hypothesis, not a silent restriction
   on the environment. Unregistered slots hold nothing; background≤M.
6. **Reading.** Exact true charge in the same state. No stale comparison,
   physical-counter error or conversion from allocated to charged bytes.
7. **Transfer.** The text says memory moves with its commitment atomically.
   Check its literal byte-preserving meaning first: move all sender holdings
   and its P bytes of commitment to an already registered receiver. The
   sender then retires empty in that atomic action; its historical P does
   not decrease. The receiver adds the transferred P to its peak. Both
   registered factors/slacks stay unchanged. There is no extra grant check
   stated for transfer. Do not silently add one.
8. **Transfer alternatives not selected.** Re-price at the receiver's factor,
   carry the sender's charge/factor as a separate ownership unit, or retain
   the sender's commitment until the memory disappears. The text permits
   the last approach, but also purports to permit atomic movement. Proving
   only the retain branch would not prove the whole stated rule.
9. **Retirement inside transfer.** Memory is moved first within the atomic
   action, so the sender is empty when retired. Ordinary retirement still
   requires empty holdings before it. This is not retirement while leaving
   memory unowned; all moved bytes belong to the receiver.
10. **Scope of the first check.** Test authorization and transfer-envelope
    preservation on that rule before completing a general scaling model.
    If either universal obligation is false, preserve the concrete trace
    and stop. Do not add a compatibility condition and call the original
    statement proved.

### Obligations as stated before proof

- Reachable states from M≤L satisfy sum of live (kP+s)+M≤L.
- Reachable states with the envelope have true charge≤L.
- Same-state detection relative to unscaled live P has debt bounded by
  sum of live ((k-1)P+s)+M.
- Empty retirement returns exactly the retired live kP+s charge.
- The stated transfer rule preserves the envelope.
- Only after these checks: model the present guard and compare it.

No empirical datasheet residual is assumed proved. Any eventual safety result
would be conditional on actual consumer and background bounds.

### Concrete trace: authorization fails with one byte

Limit L=1, margin M=0, both slacks s=0. There are two consumer slots.
Register A with k=1, then B with k=2. Both registrations check the allowance.
Both initial peaks are zero. The first grant of one byte to A fits exactly.
Each row is an atomic transition or the initial state.
Inactive historical peaks do not contribute live charge.

| State / Lean name | Action | A: live, P, held | B: live, P, held | Live ledger sum(kP+s) | True charge | Envelope |
|---|---|---|---|---:|---:|---|
| forward0 | Start | no, 0, 0 | no, 0, 0 | 0 | 0 | holds |
| forward1 | Register A, k=1 | yes, 0, 0 | no, 0, 0 | 0 | 0 | holds |
| forward2 | Register B, k=2 | yes, 0, 0 | yes, 0, 0 | 0 | 0 | holds |
| forward3 | Grant A one byte | yes, 1, 0 | yes, 0, 0 | 1 | 0 | holds |
| forward4 | A holds one byte | yes, 1, 1 | yes, 0, 0 | 1 | 1 | holds |
| forward5 | Move A's memory and one-byte commitment to B; retire empty A | no, 1, 0 | yes, 1, 1 | 2 | 1 | holds |
| forward6 | B grows within its envelope | no, 1, 0 | yes, 1, 2 | 2 | 2 | holds |

Authorization fails at forward5: 2≤1 is false. No memory is allocated by
the transfer itself. Its changed factor creates additional ledger charge.
At forward6 the receiver is still within held≤2P, yet true charge exceeds L.
Thus reachable-state conditional safety also fails in this transition system.
There is no stale reading, non-atomic grant, unregistered holder, shrinking
live peak, changing factor or excessive background in this trace.

This is minimal for positive unequal integer factors, zero slack, and a
nonzero transferred commitment: two consumers, one byte of commitment,
factors 1 and 2, limit one. A distinct receiver requires two consumers;
zero commitment cannot change charge through the factor; equal factors do
not exhibit this failure. No exhaustive minimality claim over other slack
conventions or rational coefficients is made.

### Reverse trace: transfer itself loses the envelope

Use L=2, M=0, s=0. Register A with k=2 and B with k=1.
Grant A one byte, then let A hold two bytes. Its envelope holds, and ledger
charge is two. Move both held bytes and the one-byte commitment to B,
retiring A empty in that action.

| Moment | A: live, P, held | B: live, P, held | Ledger | True charge | Envelope |
|---|---|---|---:|---:|---|
| Before, reverse4 | yes, 1, 2 | yes, 0, 0 | 2 | 2 | holds |
| After, reverse5 | no, 1, 0 | yes, 1, 2 | 1 | 2 | fails: 2≤1 is false |

The live ledger gets smaller, not safer. The receiver's factor is fixed at
registration, so transferring raw commitment bytes does not transfer the
sender's coverage. True charge remains two; this reverse trace refutes
envelope preservation, not immediate true-charge safety under L=2.

### Exact checked statements

Definitions and proofs:
[Model](../peak-contract-spec/PeakContractV2/Model.lean),
[Counterexample](../peak-contract-spec/PeakContractV2/Counterexample.lean),
[Audit](../peak-contract-spec/PeakContractV2/Audit.lean).

| Lean statement | What was checked |
|---|---|
| forwardInitial and six forward Step proofs | The displayed actions are legal in the recorded byte-preserving interpretation |
| beforeTransferReachable, afterTransferReachable, afterGrowthReachable | The counterexample states are reachable from valid initialization |
| forwardEnvelopes | Every state in the seven-state forward trace satisfies the envelope |
| forwardChargeChanges | Ledger goes 1→2 while true charge stays 1 during transfer |
| authorizationRefuted | Negation of: every reachable state is authorized |
| safetyRefuted | Negation of: every reachable state satisfying the envelope has true charge≤L |
| reverseBeforeReachable, reverseBeforeEnvelope, reverseTransfer | The reverse example is reachable, starts within its envelope and takes the literal transfer branch |
| reverseNumbers, reverseBreaksEnvelope | Ledger goes 2→1 while true charge stays 2; the resulting envelope is false |
| transferEnvelopeRefuted | Negation of: CanTransfer and pre-envelope imply post-envelope |

All are kernel-checked proofs, not a bounded search treated as a theorem.
The model is an integer-factor fragment sufficient to refute a more general
claim that includes these factors. It does not replace rational factors with
rounded integers and then claim to prove the requested general design.

The implementation of ordinary retirement requires held=0. In the atomic
whole-transfer operation, the sender is made empty and retired in the same
transition; its historical P is kept. Memory is never left ownerless.
This interpretation was declared before proof. If “with its commitment”
instead means carrying the factor/charge as part of an immutable ownership
unit, this model is not that different rule. The prompt does not settle that
meaning. It must be decided explicitly before continuing.

### Validation and preserved boundaries

Lean 4.35.0 and Std only; no package dependencies, no Mathlib.
`cd peak-contract-spec && lake build` passes. A namespace-wide dependency
audit requires an empty axiom dependency list for every declaration.
No new axiom, placeholder proof or admission is present.

The first strict audit also examined optional compiler-generated injectivity
helpers and numeral/simplifier conveniences that depended on built-in propext.
Unused helper generation was disabled; explicit Fin constructors and structural
list cases replaced those conveniences. The audit was not given an exemption.
The model definitions and claimed propositions were not weakened.

A deliberate wrong expected ledger value, three instead of two, made Lean
reject forwardChargeChanges. The exact source was restored and the build passed.
[Fault output](evidence/program-stage3/deliberate-wrong-charge.txt) and
[restored output](evidence/program-stage3/restored-build.txt) preserve the check.
The new isolated build is a required repository gate task with all inputs listed.
Existing Lean files, admission logic, adapter and frozen Stage 1 inputs remain
unchanged. No engine was patched and no additional query was run.

At counterexample commit `c4d28c6`, all eleven repository gate tasks passed.
The new Lean task ran; unchanged tasks used matching cached passes.
Exact-commit verification checked 195 declared inputs in a clean checkout.
[Receipt](evidence/program-stage3/gate-c4d28c6.json) and
[verification](evidence/program-stage3/gate-c4d28c6-verification.txt) record it.

### What is still unknown

- Whether a clarified transfer rule, with the necessary compatibility or
  accounting conditions, satisfies the requested general contract.
- The full rational-factor model, same-state detection, exact retirement
  theorem and comparison with the present guard. They were not completed
  after the false obligation triggered the stop rule.
- Whether measured datasheet residuals can be bounded contractually.
  The counterexample does not solve that independent empirical gap.
- Replay and the admission design note. Stage 4 has not started.

### Stage close / blocked report

### Observed
No new measurement. Stages 1 and 2 remain closed.

### Proved or derived
The concrete forward and reverse traces refute the literal byte-preserving
transfer branch's authorization and envelope-preservation claims.
The forward trace also refutes reachable-state conditional safety.

### Unknown
The semantics and proof of a corrected transfer rule are unresolved.
No conclusion about every possible kept-peak design is claimed.

### Blocked
A stated proof obligation is false under the explicitly recorded interpretation.
The program stops here, before the present-guard comparison and Stage 4.
It has not reached the Stage 4 human gate. No weakened theorem was substituted.

Predictions: none newly measured; prior measurement verdicts unchanged.
Proof obligations: authorization, safety and transfer-envelope preservation
refuted for this branch; other v2 obligations not attempted.

Procedure change: distinguish transferred commitment bytes from transferred
coverage when registered factors differ. Record the choice before proving it.

Next stage clear: no. A human decision must define what transfers when
consumer factors differ, including its authorization and coverage conditions.
