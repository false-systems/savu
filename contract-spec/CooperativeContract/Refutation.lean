import CooperativeContract.Model

namespace CooperativeContract

/-- No positivity or initial-budget hypothesis was given for these constants. -/
def minimalPolicy : Policy := ⟨0, 1, 0⟩

/-- Zero consumers, zero actions, zero holdings and zero background. -/
theorem minimalTrace : Trace minimalPolicy [initial 0] := Trace.start

theorem minimalReachable : Reachable minimalPolicy (initial 0) :=
  ⟨[], minimalTrace⟩

theorem minimalEnvelope : Envelope minimalPolicy (initial 0) := by
  constructor
  · intro c
    exact Fin.elim0 c
  · decide
  · decide
  · intro c
    exact Fin.elim0 c

theorem minimalNotAuthorized : ¬ Authorized minimalPolicy (initial 0) := by
  change ¬ ((0 : Nat) + 0 + 1 ≤ 0)
  decide

/-- The requested unconditional authorization claim is false, even when
the envelope holds and no action has occurred. -/
theorem authorizationRefuted : ¬ AuthorizationClaim := by
  intro claim
  exact minimalNotAuthorized (claim minimalPolicy (initial 0) minimalReachable)

end CooperativeContract
