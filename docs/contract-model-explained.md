# What the abstract contract proves

Lean now checks all three core guarantees.
There is one explicit starting requirement:

> Allowance + margin must fit inside the limit.

The earlier model did not require this.
Its counterexample remains in the build.
The follow-up work adds the requirement openly.
It does not erase the earlier result.

## The three guarantees

A **commitment** is memory permission granted and not yet released.
It is not a measurement of memory use.

A consumer's **step** is its allowed excess over that commitment.
A cooperative consumer has step zero.
A bounded consumer has a positive step.
The allowance covers the sum of all live consumers' steps.

The **margin** covers charged memory that no consumer owns.
Actual charge is consumer holdings plus this background memory.

**Authorization:** granted bytes plus allowance plus margin stay within the limit.
This holds for every reachable state after valid initialization.

**Safety:** actual charge stays within the limit if the envelope holds.
The **envelope** is the set of assumptions connecting memory use to commitments.
Each consumer must stay within its commitment plus step.
Live steps must fit the allowance.
Background must fit the margin.
Consumers must be registered.
Each grant check and its update must happen as one action.

**Detection:** actual charge minus commitment is at most allowance plus margin.
Both numbers must describe the same state.
A delayed reading compared with a newer commitment does not qualify.

The model is not empty.
A checked example has a limit of 5 bytes.
Allowance and margin are each 1 byte.
A consumer gets 3 bytes of commitment and holds 4.
Background uses 1.
The envelope holds exactly at the limit.

## What the failure examples show

**A stale reading can look like excess debt.**
A consumer holds 1 byte and has 1 byte committed.
The reading is 1.
The consumer frees the byte and releases its commitment.
Comparing the old reading with the new zero commitment gives a gap of 1.
No envelope condition was broken.

**Two old checks can grant the same room twice.**
With a 1-byte limit, two requests each see zero commitment.
Both check a 1-byte grant.
Recording both grants creates 2 bytes of commitment.
This example deliberately removes atomic decisions.
It is not an execution of the atomic model.

**A rising reading does not cancel a commitment.**
A consumer has permission for 1 byte and holds it.
The reading rises from zero to 1.
If the controller erases that commitment, the byte is still held.
Another grant can reuse the same room.
The consumer can then hold 2 bytes under a 1-byte limit.
The envelope was broken when commitment was erased.

**An unbounded consumer defeats a finite allowance.**
The separate example registers a consumer with no step bound.
It holds 2 bytes under a 1-byte limit without a grant.
The bounded model never claimed to cover it.

**Releasing permission is not freeing memory.**
A consumer holds 1 byte under a 1-byte commitment.
Recording a release leaves zero commitment and 1 byte held.
With step zero, the envelope is now false.
The actual charge has not increased yet.

Lean proves exactly what a release needs:
after release, holdings must fit the remaining commitment plus the step.
Memory must already have fallen enough for that to be true.
Existing unused permission can also provide the needed room.
An old reading cannot prove that current condition.

## What the recorded experiments suggest

This section describes the measurements available when the proofs were completed.
A later [separate rerun](group-count-rerun.md) adds a third valid high-cardinality
observation. It leaves the candidate step unchanged. The updated room for a
margin is 203,200,250 bytes. The original damaged record stays unknown.

No new workload ran.
The calculation uses the committed group-count measurements.
A **group** is one distinct key collected by the measured query.
The **pool** is the engine's counter of declared memory.
The **allocator** counts memory requested from the process's memory manager.

For this calculation only, the whole process is one candidate consumer.
Pool bytes stand in for commitment.
Allocator bytes stand in for holdings.
Their largest observed paired difference is a candidate step.
A negative difference becomes zero for this nonnegative candidate.
It does not prove that the consumer needs no allowance.

The candidate steps were:

- 1,000 groups: zero after that projection.
- 100,000 groups: 2,148,659 bytes, or 0.4002% of the limit.
- 1,000,000 groups: 35,080,422 bytes, or 6.5342%.
- 16,000,000 groups: 70,207,750 bytes, or 13.0772%, from two valid summaries.

Every number above is a candidate, not a contractual bound.
The recorded limit was 536,870,912 bytes.
The [technical report](contract-model-report.md#4-candidate-envelope-from-committed-group-count-evidence)
contains the full candidate table and exact conditions on the margin.

Even the largest valid candidate leaves 203,233,018 bytes after adding
the observed declared peak.
That suggests the sampled envelope is not close to empty.
But we have not established how much background margin is required.

One high-cardinality summary is damaged.
Its measurements remain unknown.
The high-cardinality runs refused before completing.
We do not know how much later memory they would need.
The sampler can miss short spikes.
Its readings are sequential, not simultaneous.
Allocator bytes are not the same thing as physical charge.
These limits prevent a real-world safety claim or an unconditional admission verdict.

## Names in Lean

The core namespace is `CooperativeContract`.
Concrete examples live in its `Examples` namespace.
The original definitions are unchanged.
New theorems refer to them.

| Lean definition | Contract term |
|---|---|
| `Policy`; `Policy.L`, `Policy.M`, `Policy.B` | Constants: limit, background margin and live-step allowance |
| `ConsumerId n` | One of finitely many possible consumer identifiers |
| `State` | Commitments, holdings, steps, registration and background |
| `State.registered` | Whether a consumer is live and registered |
| `State.committed` | Granted bytes not yet released |
| `State.held` | Bytes actually held, unseen by the controller |
| `State.step` | Bound on holdings beyond commitment |
| `State.background` | Charge not owned by a consumer |
| `initial` | Empty starting state |
| `total` | Sum over all available identifiers |
| `committedTotal` | C, total outstanding commitment |
| `trueCharge` | Total holdings plus background |
| `liveSteps` | Sum of registered consumers' steps |
| `class1` / `class2` | Zero step / positive step |
| `Envelope` | Conditions connecting actual use to accounting |
| `Authorized` | C + B + M ≤ L |
| `grantFits` | Request check: C + g + B + M ≤ L |
| `replace` | Update one consumer's field |
| `Transition` | One atomic controller or environment action |
| `Transition.register` / `retire` | Register a consumer / remove an empty consumer |
| `Transition.requestGranted` / `requestRefused` | Checked grant / unchanged refusal |
| `Transition.release` | Reduce commitment only |
| `Transition.grow` / `shrink` | Increase / decrease actual holdings |
| `Transition.backgroundChange` | Change unowned charge |
| `Trace` | Finite history from the empty state |
| `Reachable` | State at the end of a permitted history |
| `ReadAt` | Reading from this exact state |
| `Reading` | Reading from a state already in the history |
| `AuthorizationClaim` / `SafetyClaim` | Original claims without an initialization hypothesis; not the new proved statements |
| `DetectionClaim` | The original same-state detection proposition |
| `minimalPolicy` | Original counterexample: limit 0, margin 1, allowance 0 |
| `ValidInitialization` | Explicit starting condition B + M ≤ L |
| `Examples.unitPolicy` | Counterexample limit 1, allowance and margin zero |
| `Examples.one` | One registered, zero-step consumer with specified commitment and holdings |
| `Examples.occupiedHistory` | Register, grant 1, then hold 1 |
| `Examples.staleHistory` | Occupied history followed by freeing and releasing |
| `Examples.SplitDecision` | Deliberately broken rule: two grants use one old state |
| `Examples.firstRegistered`, `twoEmpty`, `twoGranted` | Concrete states before and after the double grant |
| `Examples.RetireOnRise` | Deliberately erase commitment when a reading rises |
| `Examples.WithUnbounded` | Extended state with one extra consumer having no step field |
| `Examples.extendedCharge` | Charge including that unbounded consumer |
| `Examples.UnboundedMove` | Register or grow the unbounded consumer |
| `Examples.earlyReleaseHistory` | Record release while the byte remains held |
| `Examples.boundedPolicy` / `bounded` | Positive-step, positive-margin example and its states |

The main proved theorems are `authorization`, `safety` and `detection`.
The release requirement is `releaseEnvelopeIff`.
The technical report gives their exact hypotheses and the trace theorem names.

## What this does not establish

The model names no engine or operating system.
It does not prove that the Rust implementation follows every transition.
It does not establish a real consumer's step or background margin.
It does not turn sampled evidence into a continuous bound.
It does not select an enforcement design.

The amended abstract contract is consistent and its three guarantees are proved.
Applying it to the measured system still requires evidence for its assumptions.
