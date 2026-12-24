/-!
Two consumers at a recall deadline. The protected consumer is entitled
to its full floor. Other charges include all capacity outside the pair.
Only net returns acknowledged by the deadline count. These statements
concern a fixed logical budget, without any scheduler or allocator axiom.
-/
namespace Savu.Lending

/-- Minimum return required for the floor in this snapshot. -/
def required (capacity other floor borrowed : Nat) : Nat :=
  other + floor + borrowed - capacity

def fits (capacity other floor borrowed returned : Nat) : Prop :=
  other + floor + (borrowed - returned) ≤ capacity

/-- With room for the floor in isolation, the threshold is exact. -/
theorem threshold (c o f b r : Nat) (base : o + f ≤ c) :
    fits c o f b r ↔ required c o f b ≤ r := by
  unfold fits required
  omega

/-- If every possible net return is at least g, the floor is safe
exactly when that lower bound suffices. Include the worst case r = g. -/
theorem guarantee (c o f b g : Nat) (base : o + f ≤ c) (possible : g ≤ b) :
    (∀ r, g ≤ r → r ≤ b → fits c o f b r) ↔ required c o f b ≤ g := by
  constructor
  · intro h
    exact (threshold c o f b g base).mp (h g (Nat.le_refl _) possible)
  · intro h r lower _
    exact (threshold c o f b r base).mpr (Nat.le_trans h lower)

/-- A borrower allowed to return nothing cannot safely use the unused floor. -/
theorem no_recall (c o f b : Nat) (base : o + f ≤ c) :
    (∀ r, r ≤ b → fits c o f b r) ↔ o + f + b ≤ c := by
  have h := guarantee c o f b 0 base (Nat.zero_le b)
  simp [required, Nat.sub_eq_zero_iff_le] at h
  exact h

/-- A cut cannot be credited twice. After a partial return the shortfall
falls by exactly the amount returned, truncated at zero. -/
theorem residual (c o f b r : Nat) (base : o + f ≤ c) :
    required c o f (b - r) = required c o f b - r := by
  unfold required
  omega

/-- Return estimates become insufficient if other growth consumes the margin. -/
theorem intervening_growth (c o f b r delta : Nat) (base : o + f ≤ c)
    (full : c ≤ o + f + b) (extra : 0 < delta) (paid : r = required c o f b) :
    ¬ fits c (o + delta) f b r := by
  unfold fits
  unfold required at paid
  omega

/-- A 4 MiB initial holding fits, but the promised 32 MiB requires
14 MiB back from the borrower. Amounts here are in MiB. -/
theorem example_128 :
    fits 128 0 4 110 0 ∧ ¬ fits 128 0 32 110 13 ∧ fits 128 0 32 110 14 := by
  unfold fits
  decide

end Savu.Lending
