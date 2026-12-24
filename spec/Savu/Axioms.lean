import Savu.Lending
import Lean
import Savu.Theorems
import Savu.PressureFacts

/-!
# No gaps in the proofs

Every theorem may rest only on Lean's three standard axioms. A `sorry` shows up
as the axiom `sorryAx`, and an added `axiom` shows up under its own name; either
one fails the build here.
-/

open Lean Elab Command

/-- Fail unless each named theorem depends only on `propext`, `Classical.choice`
and `Quot.sound`. -/
elab "#assert_standard_axioms " ids:ident* : command => do
  let allowed := [``propext, ``Classical.choice, ``Quot.sound]
  for id in ids do
    let name ← liftCoreM <| realizeGlobalConstNoOverload id
    let axioms ← liftCoreM <| collectAxioms name
    for ax in axioms do
      unless allowed.contains ax do
        throwErrorAt id "{name} depends on {ax}"

#assert_standard_axioms
  Savu.Lending.threshold
  Savu.Lending.guarantee
  Savu.Lending.no_recall
  Savu.Lending.residual
  Savu.Lending.intervening_growth
  Savu.Lending.example_128
  Savu.conservation
  Savu.protection
  Savu.reclaim_spares_protected
  Savu.reclaim_order
  Savu.reclaim_exact
  Savu.floor_available
  Savu.share_join_keeps_shared
  Savu.unshare_keeps_shared
  Savu.unshare_last_frees_once
  Savu.step_valid
  Savu.overrun_means_exhausted
  Savu.charge_kept
  Savu.grow_debt_charges_exactly
  Savu.settle_exact
  Savu.settle_bound
  Savu.Pressure.room_le_ancestor
  Savu.Pressure.room_bounded
  Savu.Pressure.accepted_checks
  Savu.Pressure.positive_grant_safe
  Savu.Pressure.positive_grant_bounded
  Savu.Pressure.physical_charge_bounded
  Savu.Pressure.step_accounting
  Savu.Pressure.run_accounting
  Savu.Pressure.refusal_unchanged
  Savu.Pressure.rollback_exact
  Savu.Pressure.commit_preserves_pending
  Savu.Pressure.release_exact
  Savu.Pressure.force_accounted
  Savu.Pressure.force_representable
