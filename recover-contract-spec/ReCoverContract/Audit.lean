import Lean
import ReCoverContract.Guard

open Lean Elab Command

elab "#audit_recover_contract" : command => do
  let env ← getEnv
  let foundations := [``propext, ``Quot.sound]
  for (name, _) in env.constants.toList do
    if (`ReCoverContract).isPrefixOf name then
      let dependencies ← liftCoreM <| collectAxioms name
      for dependency in dependencies do
        unless foundations.contains dependency do
          throwError "{name} depends on forbidden axiom {dependency}"

#audit_recover_contract
