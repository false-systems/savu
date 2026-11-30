import Savu.Pressure

namespace Savu.Pressure

theorem room_le_ancestor (ls : List Limit) (l : Limit) (h : l ∈ ls) :
    room ls ≤ l.maximum - l.current := by
  induction ls with
  | nil => simp at h
  | cons a rest ih =>
    simp only [List.mem_cons] at h
    simp only [room, List.foldr_cons]
    rcases h with rfl | h
    · exact Nat.min_le_left _ _
    · exact Nat.le_trans (Nat.min_le_right _ _) (ih h)

theorem room_bounded (ls : List Limit) : room ls ≤ maxU64 := by
  induction ls with
  | nil => exact Nat.le_refl _
  | cons a rest ih =>
    exact Nat.le_trans (Nat.min_le_right _ _) ih

theorem accepted_checks (p : Policy) (s : State) (o : Observation) (n : Nat)
    (h : decide p s o n = .ok) :
    p.allowance > 0 ∧ p.maxAge > 0 ∧ s.poisoned = false ∧
    o.complete = true ∧ o.limits ≠ [] ∧ o.future = false ∧
    o.age ≤ p.maxAge ∧ n ≤ room o.limits - p.allowance - s.pending := by
  unfold decide at h
  split at h <;> simp_all
  split at h <;> simp_all
  split at h <;> simp_all
  split at h <;> simp_all
  split at h <;> simp_all
  omega

/-- Positive acceptance fits every observed finite ancestor. Zero requests are
excluded: saturated subtraction admits zero even in an already-overfull state.
No theorem says the observations are an atomic snapshot or actual future usage. -/
theorem positive_grant_safe (p : Policy) (s : State) (o : Observation) (n : Nat)
    (h : decide p s o n = .ok) (hn : 0 < n)
    (l : Limit) (hl : l ∈ o.limits) :
    l.current + s.pending + n + p.allowance ≤ l.maximum := by
  have checks := accepted_checks p s o n h
  have bound := room_le_ancestor o.limits l hl
  omega

/-- Fallible positive growth cannot overflow even u64, hence cannot overflow the
u128 pending counter. Infallible growth has a separate representability premise. -/
theorem positive_grant_bounded (p : Policy) (s : State) (o : Observation) (n : Nat)
    (h : decide p s o n = .ok) (hn : 0 < n) : s.pending + n ≤ maxU64 := by
  have checks := accepted_checks p s o n h
  have bound := room_bounded o.limits
  omega

/-- Conditional physical-charge bound at a chosen later instant, for one observed
ancestor. The host must establish the growth envelope: pending promises still
cover all unmaterialized controlled growth, and later grants must be included or
excluded from this interval. Observation error, unmanaged growth and contraction
of the ancestor's limit share the explicit allowance. Nothing here proves those
environmental premises, discovers ancestors, or rules out host-wide OOM. -/
theorem physical_charge_bounded (p : Policy) (s : State) (o : Observation) (n : Nat)
    (h : decide p s o n = .ok) (hn : 0 < n)
    (l : Limit) (hl : l ∈ o.limits)
    (actualCharge actualLimit observationError unmanagedGrowth limitDrop : Nat)
    (hcharge : actualCharge ≤ l.current + s.pending + n +
      observationError + unmanagedGrowth)
    (hlimit : l.maximum ≤ actualLimit + limitDrop)
    (hbudget : observationError + unmanagedGrowth + limitDrop ≤ p.allowance) :
    actualCharge ≤ actualLimit := by
  have safe := positive_grant_safe p s o n h hn l hl
  omega

theorem step_accounting (p : Policy) (s : State) (op : Op) (hv : s.Valid) :
    (exec p s op).2.Valid := by
  cases op <;> simp only [exec]
  all_goals first | split <;> simp_all [State.Valid] <;> omega
                  | simp_all [State.Valid] <;> omega

theorem run_accounting (p : Policy) (s : State) (ops : List Op) (hv : s.Valid) :
    (run p s ops).Valid := by
  induction ops generalizing s with
  | nil => exact hv
  | cons op ops ih => exact ih _ (step_accounting p s op hv)

/-- A refusal leaves the counter and all other callers' accounts unchanged. -/
theorem refusal_unchanged (p : Policy) (s : State) (o : Observation) (n : Nat)
    (h : decide p s o n ≠ .ok) : (exec p s (.begin o n)).2 = s := by
  simp [exec, h]

/-- Rollback removes exactly its own provisional amount, even when other grants
have interleaved since begin. It does not restore an old global snapshot. -/
theorem rollback_exact (p : Policy) (s : State) (n : Nat)
    (hv : s.Valid) (hn : n ≤ s.flight) :
    (exec p s (.rollback n)).2.pending + n = s.pending ∧
    (exec p s (.rollback n)).2.owned = s.owned := by
  simp [exec, hn]
  unfold State.Valid at hv
  omega

theorem commit_preserves_pending (p : Policy) (s : State) (n : Nat) :
    (exec p s (.commit n)).2.pending = s.pending := by
  simp [exec]
  split <;> rfl

theorem release_exact (p : Policy) (s : State) (n : Nat)
    (hv : s.Valid) (hn : n ≤ s.owned) :
    (exec p s (.release n)).2.pending + n = s.pending ∧
    (exec p s (.release n)).2.flight = s.flight := by
  simp [exec, hn]
  unfold State.Valid at hv
  omega

/-- The bypass is accounted, not falsely proved safe. -/
theorem force_accounted (p : Policy) (s : State) (n : Nat) :
    (exec p s (.force n)).2.pending = s.pending + n := rfl

theorem force_representable (p : Policy) (s : State) (n : Nat)
    (h : s.pending + n ≤ maxU128) :
    (exec p s (.force n)).2.pending ≤ maxU128 := h

end Savu.Pressure
