import Lean
import CooperativeContract.Refutation

open Lean Elab Command

elab "#assert_no_dependencies_on_axioms " ids:ident* : command => do
  for id in ids do
    let name ← liftCoreM <| realizeGlobalConstNoOverload id
    let dependencies ← liftCoreM <| collectAxioms name
    unless dependencies.isEmpty do
      throwErrorAt id "{name} depends on {dependencies}"

#assert_no_dependencies_on_axioms
  CooperativeContract.minimalTrace
  CooperativeContract.minimalReachable
  CooperativeContract.minimalEnvelope
  CooperativeContract.minimalNotAuthorized
  CooperativeContract.authorizationRefuted
