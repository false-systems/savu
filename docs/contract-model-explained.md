# The contract fails before the first request

Lean checked a new model in `contract-spec/`.
The model names no query engine or operating system.
Existing proofs and runtime code were not changed.

The first requested guarantee says:

> Granted bytes + allowance + margin must never exceed the limit.

The contract does not say which starting policies are allowed.
We chose an empty starting state.
We did not add a rule requiring allowance + margin to fit.

Lean found a counterexample with no consumers and no actions.
The limit is 0 bytes.
The allowance is 0 bytes.
The margin is 1 byte.
Granted bytes and actual charge are both zero.

Every envelope condition holds.
But the promised inequality says 1 ≤ 0.
That is false.

This does not show that an empty system uses too much memory.
It shows that the proposed authorization guarantee rejects a starting policy
that the contract currently permits.
A request check cannot fix a guarantee that was false before the first request.

The build passes because it proves the claim false.
It contains no unfinished proof or assumed theorem.
The proof audit found no axiom dependencies in the five evidence theorems.

## Choices that matter

Bytes are whole nonnegative numbers.
Zero is allowed for the limit, allowance and margin.
Each trace has finitely many possible consumer names.
Only registered names can request or hold consumer memory through transitions.
Step zero means cooperative; a positive step means bounded.
An unbounded consumer is not represented in the core model.

A grant checks the current commitment and records its increase in one action.
A release only reduces the commitment.
It does not secretly free memory.
An environment move can change holdings or background memory.
The envelope must be assumed where it is needed; the model does not force
every environment move to obey it.

A reading reports the true charge of a state already in the history.
It can be delayed.
A same-state reading is distinguished from a delayed comparison.

The [technical report](contract-model-report.md) lists all choices made before
the proof attempt, including release arithmetic and registration lifetime.

## Names in the model

| Lean definition | Contract term |
|---|---|
| `Policy.L` | Limit in bytes |
| `Policy.M` | Background margin in bytes |
| `Policy.B` | Allowance for live consumers' steps |
| `ConsumerId n` | One of finitely many possible consumer identifiers |
| `State` | Commitments, holdings, steps, registration and background |
| `State.registered` | Whether a consumer is live and registered |
| `State.committed` | Granted bytes not yet released |
| `State.held` | Bytes really held; not visible to the controller |
| `State.step` | Consumer's declared bound on undeclared holdings |
| `State.background` | Charged bytes owned by no consumer |
| `initial` | Empty, zero-charge starting state |
| `total` | Sum over the finite identifier set |
| `committedTotal` | C, total granted bytes not released |
| `trueCharge` | Total holdings plus background |
| `liveSteps` | Sum of steps of registered consumers |
| `class1` / `class2` | Zero step / positive step |
| `Envelope` | State conditions 1–4; atomicity is encoded by transitions |
| `Authorized` | C + B + M ≤ L |
| `grantFits` | The request check C + g + B + M ≤ L |
| `replace` | Update one consumer's field |
| `Transition` | One atomic controller or environment action |
| `Transition.register` / `retire` | Register a name / retire an empty consumer |
| `Transition.requestGranted` / `requestRefused` | Grant with its check / unchanged refusal |
| `Transition.release` | Reduce commitment without silently reducing holdings |
| `Transition.grow` / `shrink` | Change a consumer's actual holdings |
| `Transition.backgroundChange` | Change unowned charge |
| `Trace` | Finite history starting from the empty state |
| `Reachable` | Appears as the last state of such a history |
| `ReadAt` | Reading equals the charge of this same state |
| `Reading` | Reading refers to a state already in a history |
| `AuthorizationClaim` | Requested universal authorization guarantee; refuted |
| `SafetyClaim` | Requested charge guarantee; not attempted |
| `DetectionClaim` | Requested same-state reading bound; not attempted |
| `minimalPolicy` | Counterexample policy: limit 0, margin 1, allowance 0 |

All these names belong to namespace `CooperativeContract`.

## Why the work stopped

The instruction was to stop when a stated theorem could not hold.
Authorization failed first.
We did not add an initial-budget condition and continue with an easier claim.

Safety, detection and the five later counterexample traces were not attempted.
The measured candidate-step table was not calculated.
No new workload ran.
We cannot say from this stopped session whether the measured consumer would
fit a useful envelope.

The model is mathematically consistent.
The unconditional authorization guarantee is false under its allowed policies.
