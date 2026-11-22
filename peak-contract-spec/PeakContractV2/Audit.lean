import Lean
import PeakContractV2.Counterexample

open Lean Elab Command

elab "#audit_peak_contract" : command => do
  let env ← getEnv
  for (name, _) in env.constants.toList do
    if (`PeakContractV2).isPrefixOf name then
      let dependencies ← liftCoreM <| collectAxioms name
      unless dependencies.isEmpty do
        throwError "{name} depends on axioms {dependencies}"

#audit_peak_contract
