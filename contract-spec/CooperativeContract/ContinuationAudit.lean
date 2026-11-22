import Lean
import CooperativeContract.Audit
import CooperativeContract.Counterexamples

open Lean Elab Command

/-- Inspect every declaration in the model namespace, not just a hand-picked
list of results. Only Lean's standard logical foundations are permitted. -/
elab "#audit_contract_foundations" : command => do
  let env ← getEnv
  let permitted := [``propext, ``Quot.sound]
  for (name, _) in env.constants.toList do
    if (`CooperativeContract).isPrefixOf name then
      let dependencies ← liftCoreM <| collectAxioms name
      for dependency in dependencies do
        unless permitted.contains dependency do
          throwError "{name} depends on forbidden axiom {dependency}"

#audit_contract_foundations
