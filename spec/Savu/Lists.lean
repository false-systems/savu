/-!
# Facts about lists of natural numbers

Small general facts the proofs need and core Lean does not provide.
-/

namespace Savu

theorem sum_set (l : List Nat) (i : Nat) (h : i < l.length) (v : Nat) :
    (l.set i v).sum + l[i] = l.sum + v := by
  induction l generalizing i with
  | nil => simp at h
  | cons a t ih =>
    cases i with
    | zero => simp; omega
    | succ i =>
      simp only [List.length_cons] at h
      have := ih i (by omega)
      simp [List.set_cons_succ]
      omega

theorem sum_replicate_zero (n : Nat) : (List.replicate n 0).sum = 0 := by
  induction n with
  | zero => rfl
  | succ n ih => simp [List.replicate_succ, ih]

theorem sum_le_mul (l : List Nat) (T : Nat) (h : ∀ x ∈ l, x ≤ T) :
    l.sum ≤ T * l.length := by
  induction l with
  | nil => simp
  | cons a t ih =>
    simp only [List.mem_cons] at h
    have ha := h a (Or.inl rfl)
    have ht := ih fun x hx => h x (Or.inr hx)
    simp [Nat.mul_succ]
    omega

/-- Summing a smaller function gives a smaller sum. -/
theorem sum_map_le {α : Type} (l : List α) (f g : α → Nat) (h : ∀ x ∈ l, f x ≤ g x) :
    (l.map f).sum ≤ (l.map g).sum := by
  induction l with
  | nil => simp
  | cons a t ih =>
    simp only [List.mem_cons] at h
    have ha := h a (Or.inl rfl)
    have ht := ih fun x hx => h x (Or.inr hx)
    simp
    omega

/-- Subtracting pointwise, when each term stays non-negative. -/
theorem sum_map_sub {α : Type} (l : List α) (f g : α → Nat) (h : ∀ x ∈ l, g x ≤ f x) :
    (l.map fun x => f x - g x).sum + (l.map g).sum = (l.map f).sum := by
  induction l with
  | nil => simp
  | cons a t ih =>
    simp only [List.mem_cons] at h
    have ha := h a (Or.inl rfl)
    have ht := ih fun x hx => h x (Or.inr hx)
    simp
    omega

/-- A filtered sum is the sum of the terms that pass, the others counted as 0. -/
theorem sum_filter_eq_sum_ite {α : Type} (l : List α) (p : α → Bool) (f : α → Nat) :
    ((l.filter p).map f).sum = (l.map fun x => if p x then f x else 0).sum := by
  induction l with
  | nil => simp
  | cons a t ih =>
    by_cases hp : p a <;> simp [hp, ih]

/-- A sum splits into the terms that pass a test and those that do not. -/
theorem sum_split {α : Type} (l : List α) (p : α → Bool) (f : α → Nat) :
    (l.map f).sum = ((l.filter p).map f).sum + ((l.filter fun x => !p x).map f).sum := by
  induction l with
  | nil => simp
  | cons a t ih =>
    by_cases hp : p a <;> simp [hp, ih] <;> omega

/-- A sum over a filter grows when the filter lets more through. -/
theorem sum_filter_mono {α : Type} (l : List α) (p q : α → Bool) (f : α → Nat)
    (h : ∀ x ∈ l, p x = true → q x = true) :
    ((l.filter p).map f).sum ≤ ((l.filter q).map f).sum := by
  rw [sum_filter_eq_sum_ite, sum_filter_eq_sum_ite]
  apply sum_map_le
  intro x hx
  by_cases hp : p x
  · simp [hp, h x hx hp]
  · simp [hp]

/-- One member contributes at least its own term to a sum. -/
theorem le_sum_of_mem {α : Type} (l : List α) (f : α → Nat) (a : α) (h : a ∈ l) :
    f a ≤ (l.map f).sum := by
  induction l with
  | nil => simp at h
  | cons b t ih =>
    simp only [List.mem_cons] at h
    rcases h with rfl | h
    · simp
    · have := ih h
      simp
      omega

end Savu
