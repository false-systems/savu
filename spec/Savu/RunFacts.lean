import Savu.AccountFacts

/-!
# Facts about steps and runs

A step is a successful operation followed by absorb, or no change at all. The
facts about single operations lift to steps here, and steps to runs.
-/

namespace Savu

open Ledger

theorem run_cons (l : Ledger) (op : Op) (ops : List Op) :
    run l (op :: ops) = run (step l op) ops := rfl

theorem step_of_ok {l l' : Ledger} {op : Op} (h : exec l op = .ok l') :
    step l op = l'.absorb := by
  simp [step, h]

/-- An operation either succeeds and is followed by absorb, or changes nothing. -/
theorem step_cases (l : Ledger) (op : Op) :
    step l op = l ∨ ∃ l', exec l op = .ok l' ∧ step l op = l'.absorb := by
  cases h : exec l op with
  | error e => exact Or.inl (by simp [step, h])
  | ok l' => exact Or.inr ⟨l', rfl, step_of_ok h⟩

theorem absorb_within {l : Ledger} (h : l.total ≤ l.capacity) :
    l.absorb.total ≤ l.absorb.capacity := by
  rw [absorb_total]
  show l.total + min l.overrun l.room ≤ l.capacity
  simp only [room]
  omega

theorem step_wellFormed (l : Ledger) (op : Op) (hwf : l.WellFormed) :
    (step l op).WellFormed := by
  rcases step_cases l op with h | ⟨l', he, h⟩ <;> rw [h]
  · exact hwf
  · exact absorb_wellFormed _ (exec_wellFormed hwf he)

theorem step_within (l : Ledger) (op : Op) (hwf : l.WellFormed)
    (hin : l.total ≤ l.capacity) : (step l op).total ≤ (step l op).capacity := by
  rcases step_cases l op with h | ⟨l', he, h⟩ <;> rw [h]
  · exact hin
  · exact absorb_within (exec_within hwf hin he)

theorem step_kindOf (l : Ledger) (op : Op) (d : ConsumerId) :
    (step l op).kindOf d = l.kindOf d := by
  rcases step_cases l op with h | ⟨l', he, h⟩ <;> rw [h]
  rw [absorb_kindOf]
  exact exec_kindOf he d

theorem step_protected (l : Ledger) (op : Op) {c : ConsumerId}
    (hp : l.kindOf c = some .Protected) (hop : ∀ n, op ≠ .release c n) :
    l.reservationOf c ≤ (step l op).reservationOf c := by
  rcases step_cases l op with h | ⟨l', he, h⟩ <;> rw [h]
  · exact Nat.le_refl _
  · rw [absorb_reservationOf]
    exact exec_protected he hp hop

theorem step_valid_of_valid (l : Ledger) (op : Op) (hv : l.Valid) : (step l op).Valid := by
  obtain ⟨hwf, hin, halarm⟩ := hv
  rcases step_cases l op with h | ⟨l', he, h⟩ <;> rw [h]
  · exact ⟨hwf, hin, halarm⟩
  · have hin' := exec_within hwf hin he
    refine ⟨absorb_wellFormed _ (exec_wellFormed hwf he), absorb_within hin', ?_⟩
    intro ho
    obtain ⟨hcap, -, -, -, hov⟩ := absorb_fields l'
    have ho' : 0 < l'.overrun := by omega
    refine ⟨?_, by rw [absorb_elastic]; exact exec_alarm ⟨hwf, hin, halarm⟩ he ho'⟩
    have ht := absorb_total l'
    simp only [room] at *
    omega

theorem sum_map_zero' {α : Type} (l : List α) (f : α → Nat) (h : ∀ x ∈ l, f x = 0) :
    (l.map f).sum = 0 := by
  rw [List.map_congr_left h]
  exact sum_map_zero l

theorem fresh_valid (capacity : Nat) (consumers : List Consumer)
    (hwf : (Ledger.fresh capacity consumers).WellFormed) :
    (Ledger.fresh capacity consumers).Valid := by
  refine ⟨hwf, ?_, fun h => by simp [Ledger.fresh] at h⟩
  have : (Ledger.fresh capacity consumers).reserved = 0 := by
    simp only [Ledger.fresh, reserved, List.map_map]
    exact sum_map_zero' _ _ fun _ _ => rfl
  simp only [total, this]
  simp [Ledger.fresh, shared]

theorem reachable_valid {l : Ledger} (h : Reachable l) : l.Valid := by
  induction h with
  | fresh capacity consumers hwf => exact fresh_valid capacity consumers hwf
  | after op _ ih => exact step_valid_of_valid _ op ih

/-! ## Floors -/

theorem sum_map_add {α : Type} (l : List α) (f g : α → Nat) :
    (l.map fun x => f x + g x).sum = (l.map f).sum + (l.map g).sum := by
  induction l with
  | nil => simp
  | cons a t ih => simp [ih]; omega

theorem sum_le_with_extra {α : Type} (l : List α) (f g : α → Nat) {a : α} (n : Nat)
    (ha : a ∈ l) (h : ∀ x ∈ l, f x ≤ g x) (hap : f a + n ≤ g a) :
    (l.map f).sum + n ≤ (l.map g).sum := by
  induction l with
  | nil => simp at ha
  | cons b t ih =>
    simp only [List.mem_cons] at ha h
    have hb := h b (Or.inl rfl)
    have ht : ∀ x ∈ t, f x ≤ g x := fun x hx => h x (Or.inr hx)
    rcases ha with rfl | ha
    · have := sum_map_le t f g ht
      simp
      omega
    · have := ih ha ht
      simp
      omega

/-- Protected reservations sit within their floors, so everything reserved is
at most the Elastic part plus all floors. A Protected consumer with `n` bytes
left under its floor makes that `n` bytes tighter. -/
theorem floors_bound (l : Ledger) (hwf : l.WellFormed) {c : Consumer} (hc : c ∈ l.consumers)
    (hp : c.kind = .Protected) {n : Nat} (hn : c.reservation + n ≤ c.floor) :
    l.reserved + n ≤ l.elastic + l.floors := by
  rw [elastic_eq_sum_ite]
  unfold reserved floors
  rw [← sum_map_add]
  apply sum_le_with_extra _ _ _ n hc
  · intro x hx
    cases hk : x.kind with
    | Elastic => simp
    | Protected =>
      have := (hwf.2.2.1 x hx).2 hk
      simp
      exact this
  · simp [hp]
    exact hn

end Savu
