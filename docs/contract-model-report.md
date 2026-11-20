# Abstract contract model: initialization refutation

This document records modelling choices before attempting a theorem.
The new package is `contract-spec/`, namespace `CooperativeContract`.
It imports no existing model. Existing Lean files and runtime code are unchanged.
There are no engine, column-format or operating-system concepts in the model.

## Ambiguities and choices

1. **Initial state is unspecified.** Start with no registered consumers, all
   commitments and holdings zero, and background zero. Reachability includes
   this state through a zero-transition trace. Arbitrary initial debt is not
   introduced.
2. **No relationship between L, B and M is stated.** They are unrestricted
   natural constants, including zero. Do **not** assume B + M ≤ L. Adding that
   assumption would change the authorization claim's domain.
3. **Finite consumers versus registration over time.** A trace has a finite
   universe `Fin n` of available identifiers. A registration flag selects live
   consumers. Registration can activate an unused identifier; retirement
   requires both commitment and holdings to be zero. No identifier outside
   this universe can own consumer memory.
4. **Meaning of “exists”.** A consumer is live exactly when registered.
   Inactive slots must have zero commitment, holdings and step under the
   envelope. Allocation by an unregistered identifier is not an allowed
   transition. Bytes not attributed to registered consumers belong to
   background, bounded separately.
5. **Class representation.** Every live consumer has a natural step. Step zero
   denotes class 1; a positive step denotes class 2. Class 3 has no
   representation in the core model; examples involving it would need an
   explicitly extended system, not a made-up finite step.
6. **Step lifetime.** Registration chooses a step; it is immutable while live.
   Retirement clears it. Re-registration can choose another step only after
   the old consumer has no holdings or commitment.
7. **B is an upper bound, not necessarily the exact sum.** The live-step sum
   must be ≤ B under the envelope. Registration does not silently add a new
   admission rule checking this sum: an over-subscribed registry violates the
   envelope hypothesis.
8. **Scope of envelope conditions.** They are conditions at a state, not
   automatic postconditions of all environment moves. Grow and background
   changes may leave the envelope. Safety must explicitly assume it.
9. **Atomic decisions.** Each transition constructor contains one current-state
   check and its state update. No checked-but-unrecorded grant exists in the
   core transition relation. Condition 5 is structural, not a Boolean state
   field that a caller can assert.
10. **Zero-sized requests and equality.** Zero requests are allowed. A request
    succeeds exactly when C + g + B + M ≤ L, including equality. Otherwise it
    leaves state unchanged. Requests require a registered consumer.
11. **Release arithmetic.** Require r ≤ committed(c); invalid releases have
    no transition. Natural subtraction is therefore exact on a valid release,
    rather than silently accepting over-release by truncation.
12. **Release timing.** The stated release only reduces commitment. It does
    not secretly shrink holdings or require the envelope afterward.
    Consequently premature release can invalidate condition 1; a later
    counterexample was requested to examine this.
13. **Environment moves.** Grow adds to one live consumer's holdings; shrink
    requires its amount ≤ those holdings. Background can change to any
    natural value. These operations do not change commitments.
14. **Read timing.** Capturing a reading is a non-mutating observation.
    A returned reading may refer to any state already in the finite trace,
    including its current last state (zero delay). A same-state reading is
    separately defined by O = true charge of that state. No approximation,
    noise or freshness bound is assumed.
15. **Subtraction in detection.** O - C means natural, saturating subtraction,
    as requested for bytes. It is not a signed measurement.
16. **Task 4's “debt” and margin.** A proposed empirical comparison would use
    the nonnegative part of the recorded allocator-minus-pool gap as a
    candidate, not the repository's different kernel-debt definition.
    This is not a proved per-consumer bound, and a missing run remains unknown.
    No hypothetical M was specified for an admission calculation; it must not
    silently become zero or be identified with a previous guard allowance.

## Claims to attempt, without extra initialization assumptions

- **Authorization:** for every natural n, policy p and state s,
  `Reachable p s → Authorized p s`, where
  `Authorized p s := committedTotal s + p.B + p.M ≤ p.L`.
- **Safety:** `Reachable p s → Envelope p s → trueCharge s ≤ p.L`.
- **Detection:** `Envelope p s → ReadAt s O →
  O - committedTotal s ≤ p.B + p.M`. The commitment and reading refer to s.

These are propositions to investigate, not declarations that they are proved.
The initial-state check will be attempted first. If it refutes authorization,
the session stops rather than adding B + M ≤ L and continuing under a different
claim.

## Proof result: stop at authorization

Lean proved **the negation of AuthorizationClaim**. It did not prove a weaker
replacement. The package builds with no proof gaps; an audit checks that all
five evidence theorems have **no axiom dependencies at all**.

The concrete trace is the singleton history `[initial 0]`: zero available
consumer identifiers, zero actions, zero commitment, zero holdings and zero
background. Its policy is **L = 0, B = 0, M = 1**.

- Condition 1 holds vacuously: there are no consumers.
- Condition 2 holds: the live-step sum is 0 ≤ B = 0.
- Condition 3 holds: background 0 ≤ M = 1.
- Condition 4 holds vacuously: no unregistered consumer exists or owns memory.
- Condition 5 holds structurally: this trace has no decisions to interleave.
- C = 0, but **C + B + M = 1 > L = 0**.

This is a reachable state before any request. It is a numerically minimal
counterexample: zero consumers and zero transitions cannot be reduced; all
byte quantities except one are zero. With every quantity zero the inequality
would hold. A positive limit would not by itself repair the problem: the
same arithmetic obstruction occurs whenever B + M > L.

The exact proved propositions are:

| Lean theorem | Exact proposition |
|---|---|
| `minimalTrace` | `Trace minimalPolicy [initial 0]` |
| `minimalReachable` | `Reachable minimalPolicy (initial 0)` |
| `minimalEnvelope` | `Envelope minimalPolicy (initial 0)` |
| `minimalNotAuthorized` | `¬ Authorized minimalPolicy (initial 0)` |
| `authorizationRefuted` | `¬ AuthorizationClaim` |

These theorems have no additional hypotheses. They use the explicit concrete
policy and initial-state definitions above. `SafetyClaim` and `DetectionClaim`
are definitions of the requested propositions, **not proved theorems**.

The missing initialization requirement is at least **B + M ≤ L** for the chosen
zero-commitment start. For a nonempty start, it would instead need to cover its
initial commitments too. This identifies the obstacle; it does not adopt that
extra requirement or claim a proof under it. A transition check alone cannot
make a false initial invariant true.

Per the stop rule, no remaining core theorem or later task was attempted
after this refutation. The mathematical result is not a tactic timeout or a
tooling limitation: the universal authorization statement is false.

Build independently with `cd contract-spec && lake build`. This uses the
already-installed Lean 4.35.0, its standard library, and no external packages.
The repository gate includes a separate `contract-model` task; existing Lean
files and their tasks remain unchanged.

As a negative control, a separate uncommitted check tried to prove the opposite
inequality for this same state. Lean rejected it with:

```text
Tactic `decide` proved that the proposition
  0 + 0 + 1 ≤ 0
is false
```

The rejected check is not a build target. The committed target proves the
counterexample and the universal claim's negation instead.

## Requested later counterexamples

Stale comparison, non-atomic grants, retiring commitments on a rise in readings,
class 3, and premature release were **not attempted**, because authorization
was refuted first. They are not reported as established counterexamples.
Release is modelled as written, without hiding a post-release holdings check;
its required prevention condition was not proved in this stopped session.

## Empirical comparison

Task 4 was **not reached under the ordered stop rule**. No empirical admission
table was calculated. The previous measurements do not supply a contractual
step or a margin M, and the damaged run remains unknown. No new workload ran.
This session therefore makes no conclusion about a usable or near-empty
empirical envelope.

## What the model does not cover

The model does not establish any real consumer's step, background bound,
registration discipline, or atomicity. It does not identify true holdings from
readings or allocator counters. It contains no engine-specific behavior,
allocation failure, integer overflow, distributed protocol or executable
refinement proof.

Authorization's missing initial-budget condition blocks the requested proof
sequence. Safety, detection, all five requested later traces, and the empirical
candidate-step table remain outside the completed scope. A clean build means
the definitions and refutation are checked; it does not mean the proposed
contract guarantees were proved.
