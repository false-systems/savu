import Std

namespace ReCoverContract

def ceilDiv (a d : Nat) : Nat := (a + d - 1) / d

theorem ceilDiv_le {a d p : Nat} (hd : 0 < d) :
    ceilDiv a d ≤ p ↔ a ≤ d * p := by
  constructor
  · intro h
    have lt : (a + d - 1) / d < p + 1 := Nat.lt_succ_of_le h
    have bound := (Nat.div_lt_iff_lt_mul hd).mp lt
    rw [Nat.add_mul, Nat.one_mul, Nat.mul_comm p d] at bound
    omega
  · intro h
    have bound : a + d - 1 < (p + 1) * d := by
      rw [Nat.add_mul, Nat.one_mul, Nat.mul_comm p d]
      omega
    exact Nat.le_of_lt_succ ((Nat.div_lt_iff_lt_mul hd).mpr bound)

theorem roundingNeverUndercharges (a d : Nat) (hd : 0 < d) :
    a ≤ d * ceilDiv a d :=
  (ceilDiv_le hd).mp (Nat.le_refl _)

theorem roundingExcessLessThanOne (a d : Nat) (hd : 0 < d) :
    d * ceilDiv a d < a + d := by
  have h := Nat.mul_div_le (a + d - 1) d
  unfold ceilDiv
  omega

theorem floor_le_ceil (a d : Nat) (hd : 0 < d) :
    a / d ≤ ceilDiv a d := by
  apply Nat.div_le_div_right
  omega

structure Terms where
  num : Nat
  den : Nat
  slack : Nat
  denPositive : 0 < den
  factorAtLeastOne : den ≤ num

def capacity (t : Terms) (p : Nat) : Nat := t.num * p / t.den + t.slack
def rounded (t : Terms) (p : Nat) : Nat := ceilDiv (t.num * p) t.den + t.slack
def needed (t : Terms) (h : Nat) : Nat := ceilDiv (t.den * (h - t.slack)) t.num

theorem exactEnvelope (t : Terms) (p h : Nat) :
    h ≤ capacity t p ↔ t.den * h ≤ t.num * p + t.den * t.slack := by
  have d := t.denPositive
  rw [capacity, ← Nat.sub_le_iff_le_add, Nat.le_div_iff_mul_le d]
  rw [Nat.mul_comm (h - t.slack), Nat.mul_sub_left_distrib]
  exact Nat.sub_le_iff_le_add

theorem needed_iff (t : Terms) (h p : Nat) :
    needed t h ≤ p ↔ h ≤ capacity t p := by
  have hn : 0 < t.num := Nat.lt_of_lt_of_le t.denPositive t.factorAtLeastOne
  rw [needed, ceilDiv_le hn, capacity, ← Nat.sub_le_iff_le_add,
    Nat.le_div_iff_mul_le t.denPositive, Nat.mul_comm (h - t.slack)]

theorem capacity_mono (t : Terms) {p q : Nat} (h : p ≤ q) :
    capacity t p ≤ capacity t q := by
  exact Nat.add_le_add_right (Nat.div_le_div_right (Nat.mul_le_mul_left _ h)) _

theorem capacity_le_rounded (t : Terms) (p : Nat) : capacity t p ≤ rounded t p :=
  Nat.add_le_add_right (floor_le_ceil _ _ t.denPositive) _

theorem peak_le_capacity (t : Terms) (p : Nat) : p ≤ capacity t p := by
  have h : p ≤ t.num * p / t.den :=
    (Nat.le_div_iff_mul_le t.denPositive).mpr (by
      simpa [Nat.mul_comm] using Nat.mul_le_mul_right p t.factorAtLeastOne)
  exact Nat.le_trans h (Nat.le_add_right _ _)

theorem targetLeast (t : Terms) (p h q : Nat) :
    max p (needed t h) ≤ q ↔ p ≤ q ∧ h ≤ capacity t q := by
  rw [Nat.max_le, needed_iff]

theorem targetCovers (t : Terms) (p h : Nat) :
    h ≤ capacity t (max p (needed t h)) :=
  (needed_iff t h _).mp (Nat.le_max_right _ _)

def total {n : Nat} (f : Fin n → Nat) : Nat := (List.ofFn f).sum
def replace {n : Nat} {α : Type} (f : Fin n → α) (i : Fin n) (a : α) :=
  fun j => if j = i then a else f j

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
    simp only [total, List.ofFn_succ, List.sum_cons] at *
    rw [ih]
    omega

theorem total_replace {n : Nat} (f : Fin n → Nat) (i : Fin n) (v : Nat) :
    total (replace f i v) + f i = total f + v := by
  induction n with
  | zero => exact Fin.elim0 i
  | succ n ih =>
    cases i using Fin.cases with
    | zero =>
      simp [total, List.ofFn_succ, replace, Fin.succ_ne_zero,
        Nat.add_comm, Nat.add_left_comm]
    | succ i =>
      have h := ih (fun j => f j.succ) i
      simp only [total, List.ofFn_succ, List.sum_cons]
      have nz : (0 : Fin (n + 1)) ≠ i.succ := Ne.symm (Fin.succ_ne_zero i)
      simp only [replace, nz, ite_false, Fin.succ_inj] at h ⊢
      unfold total replace at h
      rw [Nat.add_assoc, h, Nat.add_assoc]

end ReCoverContract
