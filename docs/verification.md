# What is proved, and what is only tested

[Savu](../README.md) · [Architecture](architecture.md) · [Running the checks](reproduction.md)

The Lean 4 model fixes the meaning of each transition. A proof applies
to states and inputs satisfying its hypotheses. The Rust implementation,
DataFusion, the allocator and the kernel are separate systems.

## Ledger and counters

The [ledger definitions](../spec/Savu/Ledger.lean) and
[theorem statements](../spec/Savu/Theorems.lean) specify the starting
conditions for each property.

| Lean names | Consequence in the model |
| --- | --- |
| `conservation`, `step_valid` | From a valid start, transitions preserve validity. Reservations, shared bytes and admitted debt fit the capacity. |
| `protection`, `reclaim_spares_protected` | Only a protected owner's own release can lower its reservation. |
| `reclaim_order`, `reclaim_exact` | Reclaim follows elastic priority and recovers the requested amount up to the elastic total. |
| `floor_available` | A request within a protected floor succeeds when floors, shared bytes and debt fit. |
| `share_join_keeps_shared`, `unshare_keeps_shared`, `unshare_last_frees_once` | Additional owners do not duplicate a shared charge. The final departure removes it once. |
| `overrun_means_exhausted`, `charge_kept`, `grow_debt_charges_exactly` | Excess charge remains visible. Overrun implies no room and no elastic bytes left in reachable states. |
| `settle_exact`, `settle_bound` | Local and global counts conserve the total. The unsettled amount is bounded by the threshold times the thread count. |

The [axiom audit](../spec/Savu/Axioms.lean) rejects undeclared dependencies
in the checked theorems, including `sorryAx`. Its allowlist is
`propext`, `Classical.choice` and `Quot.sound`.

## Pressure admission

The [pressure model](../spec/Savu/Pressure.lean) distinguishes committed
promises from provisional growth awaiting a pool decision. Its
[proofs](../spec/Savu/PressureFacts.lean) cover positive grants against the
observations supplied, accounting across transitions, unchanged state on
refusal and rollback of the exact provisional amount. The ghost accounts
track aggregates. Rust ownership determines who may release a particular
permit.

**Conditional physical bound.** For each observed finite ancestor, the
later charge must be covered by the observed charge, outstanding promises,
new grant, observation error and unmanaged growth. A reduction in the limit
must also be bounded. If error, unmanaged growth and limit reduction
together fit the allowance, the model proves the later charge does not
exceed the later limit. Include any later grants in the growth bound or
end the interval before them. See the [full hypotheses](pressure-verification.md#conditional-physical-charge-bound).

An age check alone gives no error bound in bytes. No theorem establishes
that a particular server meets these premises, or that a successful grant
ensures progress. Wakeups, callbacks, timing and cancellation are outside
the pressure proofs.

## Lending and recall

The [lending model](../spec/Savu/Lending.lean) treats the net bytes
acknowledged by a deadline as an input. Given a fixed budget and room
for the protected floor in isolation, `threshold` characterizes the
minimum return. `guarantee` quantifies over all returns from a stated
lower bound through the full loan. `no_recall` covers a zero lower
bound. `residual` accounts for a partial return. `intervening_growth`
shows why any positive competing growth defeats an exact repayment
when the initial demand including the floor already meets or exceeds
the budget.

The [Lean runner](../spec/LendingMain.lean) and [Rust experiment](../experiments/df-lending/src/recall.rs)
check [eight common scenarios](../vectors/lending/recall.json).
The [K3s observations](df-lending-result.md) test a host protocol.
Neither the proof nor the vectors establish that a borrower releases
memory, the host observes it in time, or Linux returns physical pages.
The experiment leaves the library's ledger transitions unchanged.

## Agreement checks

- The [shared vectors](../vectors/) contain 43 ledger and settlement
  scenarios and [nine pressure scenarios](../vectors/pressure/admission.json).
  The Lean executables and Rust tests compare results with the same
  expected transitions. The [Rust pressure replay](../crates/savu/src/pressure_vectors.rs)
  exercises the actual adapter, guard and cgroup reader against fixtures.
- The [ledger tests](../crates/savu/tests/promises.rs) and [random sequences](../crates/savu/tests/random_ops.rs)
  check invariants and refusals. Rust uses bounded integers. For example,
  overrun growth can return `Refusal::Overflow` where Lean uses natural numbers.
- [Allocator tests](../crates/savu/tests/allocator.rs) cover Rust counter
  behaviour. [Jemalloc tests](../crates/savu/tests/jemalloc.rs) exercise
  real statistics. Neither proves resident bytes equal the kernel charge.
- [Execution tests](../crates/savu/tests/execution_contract.rs) check
  ownership across SQL, result delivery and cancellation. The
  [retry tests](../crates/savu/src/pressure/recheck.rs) include two
  different-sized waiters awakened by a single return.

These are checks of agreement on specific inputs. They leave formal
equivalence, general physical safety and untested interleavings open.
The [pressure verification record](pressure-verification.md) gives
the correspondence in detail. [Failed acceptance cases](reproduction.md#known-failures)
remain outside the ordinary passing tests.
