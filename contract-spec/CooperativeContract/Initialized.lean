import CooperativeContract.Model

namespace CooperativeContract

/-- Explicitly authorized initialization hypothesis, absent from the original claim. -/
def ValidInitialization (p : Policy) : Prop := p.B + p.M ≤ p.L

theorem total_succ {n : Nat} (f : Fin (n + 1) → Nat) :
    total f = f 0 + total (fun i => f i.succ) := by
  simp [total, List.ofFn_succ]

theorem total_zero (n : Nat) : total (fun _ : Fin n => 0) = 0 := by
  induction n with
  | zero => rfl
  | succ n ih => simpa [total, List.ofFn_succ] using ih

theorem total_mono {n : Nat} (f g : Fin n → Nat) (h : ∀ i, f i ≤ g i) :
    total f ≤ total g := by
  induction n with
  | zero => exact Nat.le_refl 0
  | succ n ih =>
    simp only [total, List.ofFn_succ, List.sum_cons]
    exact Nat.add_le_add (h 0) (ih _ _ (fun i => h i.succ))

theorem total_add {n : Nat} (f g : Fin n → Nat) :
    total (fun i => f i + g i) = total f + total g := by
  induction n with
  | zero => rfl
  | succ n ih =>
    rw [total_succ, total_succ f, total_succ g]
    rw [ih]
    omega

theorem total_replace_balance {n : Nat} (f : Fin n → Nat) (c : Fin n) (v : Nat) :
    total (replace f c v) + f c = total f + v := by
  induction n with
  | zero => exact Fin.elim0 c
  | succ n ih =>
    cases c using Fin.cases with
    | zero =>
      simp [total_succ, replace, Fin.succ_ne_zero, Nat.add_comm, Nat.add_left_comm]
    | succ c =>
      have tail := ih (fun i => f i.succ) c
      rw [total_succ, total_succ f]
      simp only [replace, Fin.succ_inj] at tail ⊢
      have nonzero : (0 : Fin (n + 1)) ≠ c.succ := Ne.symm (Fin.succ_ne_zero c)
      simp only [nonzero, ite_false]
      change (f 0 + total (CooperativeContract.replace (fun i : Fin n => f i.succ) c v)) +
        f c.succ = (f 0 + total (fun i : Fin n => f i.succ)) + v
      rw [Nat.add_assoc, tail, Nat.add_assoc]

theorem initialAuthorized {n : Nat} {p : Policy} (valid : ValidInitialization p) :
    Authorized p (initial n) := by
  simpa [Authorized, committedTotal, initial, total_zero] using
    (show p.B + p.M ≤ p.L from valid)

theorem transitionAuthorized {n : Nat} {p : Policy} {s t : State n}
    (action : Transition p s t) (before : Authorized p s) : Authorized p t := by
  cases action with
  | requestGranted c g live fits =>
    have balance := total_replace_balance s.committed c (s.committed c + g)
    simp only [Authorized, grantFits, committedTotal] at *
    omega
  | release c r live within =>
    have balance := total_replace_balance s.committed c (s.committed c - r)
    unfold Authorized committedTotal at *
    dsimp at *
    omega
  | _ => exact before

theorem traceAuthorized {n : Nat} {p : Policy} {history : List (State n)}
    (valid : ValidInitialization p) (trace : Trace p history) :
    ∀ s ∈ history, Authorized p s := by
  induction trace with
  | start =>
    intro s member
    simp only [List.mem_singleton] at member
    subst s
    exact initialAuthorized valid
  | @next past s t trace action ih =>
    have hs : Authorized p s := ih s (by simp)
    intro u member
    simp only [List.mem_append, List.mem_cons, List.not_mem_nil, or_false] at member
    rcases member with old | rfl | rfl
    · exact ih u (List.mem_append_left _ old)
    · exact hs
    · exact transitionAuthorized action hs

/-- Authorization with the explicitly added initialization hypothesis. -/
theorem authorization {n : Nat} {p : Policy} {s : State n}
    (valid : ValidInitialization p) (reachable : Reachable p s) : Authorized p s := by
  obtain ⟨past, trace⟩ := reachable
  exact traceAuthorized valid trace s (by simp)

/-- The envelope alone bounds real charge relative to same-state commitment. -/
theorem envelopeCharge {n : Nat} {p : Policy} {s : State n}
    (envelope : Envelope p s) : trueCharge s ≤ committedTotal s + p.B + p.M := by
  have pointwise : ∀ c, s.held c ≤ s.committed c +
      (if s.registered c then s.step c else 0) := by
    intro c
    cases live : s.registered c with
    | true => simpa [live] using envelope.perConsumer c live
    | false =>
      obtain ⟨hc, hh, _⟩ := envelope.registeredOnly c live
      simp [hc, hh]
  have summed := total_mono _ _ pointwise
  rw [total_add] at summed
  change total s.held ≤ committedTotal s + liveSteps s at summed
  have steps := envelope.stepsBounded
  have background := envelope.backgroundBounded
  unfold trueCharge
  omega

theorem safety {n : Nat} {p : Policy} {s : State n}
    (valid : ValidInitialization p) (reachable : Reachable p s)
    (envelope : Envelope p s) : trueCharge s ≤ p.L :=
  Nat.le_trans (envelopeCharge envelope) (authorization valid reachable)

/-- No initialization, reachability or observation freshness assumption is hidden here. -/
theorem detection {n : Nat} {p : Policy} {s : State n} {O : Nat}
    (envelope : Envelope p s) (reading : ReadAt s O) :
    O - committedTotal s ≤ p.B + p.M := by
  have bound := envelopeCharge envelope
  unfold ReadAt at reading
  omega

end CooperativeContract
