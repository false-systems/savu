import ReCoverContract.Examples

namespace ReCoverContract

/-- Positive-request arithmetic of pressure.rs. Validity includes availability,
freshness, policy and lock checks. Kernel headroom is abstracted by L-O. -/
def guardAvailable (limit observed margin pending : Nat) : Nat :=
  limit - observed - margin - pending

def guardAllows (valid : Bool) (limit observed margin pending request : Nat) : Prop :=
  request = 0 ∨ (valid = true ∧ request ≤ guardAvailable limit observed margin pending)

instance (valid : Bool) (l o m p g : Nat) : Decidable (guardAllows valid l o m p g) :=
  inferInstanceAs (Decidable (g = 0 ∨ (valid = true ∧ g ≤ guardAvailable l o m p)))

theorem positiveGuardBudget {l o m q g : Nat} {valid : Bool}
    (positive : 0 < g) (accepted : guardAllows valid l o m q g) :
    o + m + q + g ≤ l := by
  unfold guardAllows guardAvailable at accepted
  omega

/-- Extra bridge needed for scaled-envelope safety. The raw guard does not
establish this relation between its promises and the proposed scaled charge. -/
theorem guardSafeWithCoverage {n} (p : Policy n) (after : State n)
    (o q g : Nat) (valid : Bool) (positive : 0 < g)
    (accepted : guardAllows valid p.limit o p.margin q g)
    (coverage : ledger p after ≤ o + q + g)
    (envelope : Envelope p after) : trueCharge after ≤ p.limit := by
  have budget := positiveGuardBudget positive accepted
  have charge := envelopeCharge envelope
  omega

def refusalPolicy : Policy 1 := ⟨3, 1, fun _ => unitTerms⟩
def busy : State 1 := ⟨fun _ => ⟨true, true, 1, 1⟩, 0⟩
def ledgerGrants := grant busy 0 1
def safeAfterGrant : State 1 := { ledgerGrants with
  accounts := fun _ => ⟨true, true, 2, 2⟩, background := 1 }

theorem guardRefusesSafeLedgerGrant :
    Envelope refusalPolicy busy ∧ Authorized refusalPolicy busy ∧
    ¬ guardAllows true 3 1 1 1 1 ∧
    Authorized refusalPolicy ledgerGrants ∧
    Envelope refusalPolicy safeAfterGrant ∧ trueCharge safeAfterGrant = 3 := by decide

def unsafePolicy : Policy 1 := ⟨2, 1, fun _ => doubleTerms⟩
def emptyLive : State 1 := ⟨fun _ => ⟨true, true, 0, 0⟩, 0⟩
def guardGrant := grant emptyLive 0 1
def allowedGrowth : State 1 := ⟨fun _ => ⟨true, true, 1, 2⟩, 1⟩

theorem guardCanGrantBeyondScaledEnvelopeBudget :
    Envelope unsafePolicy emptyLive ∧ Authorized unsafePolicy emptyLive ∧
    guardAllows true 2 0 1 0 1 ∧
    ¬ Authorized unsafePolicy guardGrant ∧
    Envelope unsafePolicy allowedGrowth ∧ trueCharge allowedGrowth = 3 := by decide

theorem zeroIsNotBudgetProof :
    guardAllows false 0 1 1 1 0 ∧
    ¬ (1 + 1 + 1 + 0 ≤ (0 : Nat)) := by decide

/-- Successful outer promise is kept only when the inner pool succeeds.
This is the sequential outcome; interleaving refinement is not asserted. -/
def falliblePending (valid innerSucceeds : Bool) (l o m q g : Nat) : Nat :=
  if guardAllows valid l o m q g ∧ innerSucceeds = true then q + g else q

def infalliblePending (q g : Nat) : Nat := q + g
def shrinkPending (q r : Nat) (_within : r ≤ q) : Nat := q - r

theorem innerRefusalRollsBack (valid : Bool) (l o m q g : Nat) :
    falliblePending valid false l o m q g = q := by
  simp [falliblePending]

theorem infallibleBypassesLimit :
    infalliblePending 1 1 = 2 ∧ ¬ infalliblePending 1 1 ≤ 1 := by decide

end ReCoverContract
