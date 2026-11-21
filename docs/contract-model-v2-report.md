# Peak-commitment contract v2: transfer counterexample and stop

**Stage 3 is stopped.** The literal byte-preserving transfer branch does not
preserve authorization or the envelope when registered factors differ.
Lean checks the concrete traces and the negations of those universal claims.
This is not a completed v2 safety proof or a refutation of every possible
transfer interpretation. A choice about transfer semantics is required.

The choices below were committed and pushed at `935b0e1` before proof.
Stages 1 and 2 are closed. No measurement ran in Stage 3.
New work lives in peak-contract-spec and namespace PeakContractV2.
Existing Lean files, admission logic and adapter stay unchanged.

## Ambiguities and choices, recorded before proof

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

## Obligations as stated before proof

- Reachable states from M≤L satisfy sum of live (kP+s)+M≤L.
- Reachable states with the envelope have true charge≤L.
- Same-state detection relative to unscaled live P has debt bounded by
  sum of live ((k-1)P+s)+M.
- Empty retirement returns exactly the retired live kP+s charge.
- The stated transfer rule preserves the envelope.
- Only after these checks: model the present guard and compare it.

No empirical datasheet residual is assumed proved. Any eventual safety result
would be conditional on actual consumer and background bounds.

## Concrete trace: authorization fails with one byte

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

## Reverse trace: transfer itself loses the envelope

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

## Exact checked statements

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

## Validation and preserved boundaries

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

## What is still unknown

- Whether a clarified transfer rule, with the necessary compatibility or
  accounting conditions, satisfies the requested general contract.
- The full rational-factor model, same-state detection, exact retirement
  theorem and comparison with the present guard. They were not completed
  after the false obligation triggered the stop rule.
- Whether measured datasheet residuals can be bounded contractually.
  The counterexample does not solve that independent empirical gap.
- Replay and the admission design note. Stage 4 has not started.

## Stage close / blocked report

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
