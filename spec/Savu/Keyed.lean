import Savu.Lists

/-!
# Lists whose members have unique keys

Consumers and buffers are lists with unique ids. These facts say what that
uniqueness buys: a lookup finds the one member with that id, and changing that
member changes a sum by exactly its own difference.
-/

namespace Savu

variable {α : Type} (key : α → Nat)

theorem key_not_mem_of_nodup {h : α} {t : List α} (hn : ((h :: t).map key).Nodup)
    {y : α} (hy : y ∈ t) : key y ≠ key h := by
  simp only [List.map_cons, List.nodup_cons, List.mem_map] at hn
  intro he
  exact hn.1 ⟨y, hy, he⟩

theorem nodup_tail {h : α} {t : List α} (hn : ((h :: t).map key).Nodup) :
    (t.map key).Nodup := by
  simp only [List.map_cons, List.nodup_cons] at hn
  exact hn.2

theorem eq_of_key_eq {l : List α} (hn : (l.map key).Nodup) {a b : α}
    (ha : a ∈ l) (hb : b ∈ l) (he : key a = key b) : a = b := by
  induction l with
  | nil => simp at ha
  | cons h t ih =>
    simp only [List.mem_cons] at ha hb
    rcases ha with rfl | ha <;> rcases hb with rfl | hb
    · rfl
    · exact absurd he.symm (key_not_mem_of_nodup key hn hb)
    · exact absurd he (key_not_mem_of_nodup key hn ha)
    · exact ih (nodup_tail key hn) ha hb

theorem find_key_of_mem {l : List α} (hn : (l.map key).Nodup) {a : α} (ha : a ∈ l) :
    l.find? (fun y => key y == key a) = some a := by
  induction l with
  | nil => simp at ha
  | cons h t ih =>
    simp only [List.mem_cons] at ha
    rcases ha with rfl | ha
    · simp
    · have hne := key_not_mem_of_nodup key hn ha
      simp only [List.find?_cons]
      have : (key h == key a) = false := by
        simp only [beq_eq_false_iff_ne]; exact fun e => hne e.symm
      rw [this]
      exact ih (nodup_tail key hn) ha

/-- Changing only the member with `a`'s key changes a sum by exactly that
member's own difference. -/
theorem sum_update {l : List α} (hn : (l.map key).Nodup) {a : α} (ha : a ∈ l)
    (u : α → α) (hu : ∀ y, key y ≠ key a → u y = y) (w : α → Nat) :
    ((l.map u).map w).sum + w a = (l.map w).sum + w (u a) := by
  induction l with
  | nil => simp at ha
  | cons h t ih =>
    simp only [List.mem_cons] at ha
    rcases ha with rfl | ha
    · have hrest : (t.map u).map w = t.map w := by
        rw [List.map_map]
        apply List.map_congr_left
        intro y hy
        simp [hu y (key_not_mem_of_nodup key hn hy)]
      simp [hrest]
      omega
    · have hne := key_not_mem_of_nodup key hn ha
      have hh : u h = h := hu h (fun e => hne e.symm)
      have := ih (nodup_tail key hn) ha
      simp only [List.map_cons, List.sum_cons, hh]
      omega

/-- Dropping the one member with `a`'s key lowers a sum by exactly its term. -/
theorem sum_filter_key {l : List α} (hn : (l.map key).Nodup) {a : α} (ha : a ∈ l)
    (w : α → Nat) :
    ((l.filter fun y => key y != key a).map w).sum + w a = (l.map w).sum := by
  induction l with
  | nil => simp at ha
  | cons h t ih =>
    simp only [List.mem_cons] at ha
    rcases ha with rfl | ha
    · have hrest : t.filter (fun y => key y != key a) = t := by
        rw [List.filter_eq_self]
        intro y hy
        simpa using key_not_mem_of_nodup key hn hy
      simp only [List.filter_cons, bne_self_eq_false, Bool.false_eq_true, ite_false, hrest,
        List.map_cons, List.sum_cons]
      omega
    · have hne := key_not_mem_of_nodup key hn ha
      have := ih (nodup_tail key hn) ha
      have hk : (key h != key a) = true := by simp; exact fun e => hne e.symm
      simp only [List.filter_cons, hk, ite_true, List.map_cons, List.sum_cons]
      omega

theorem nodup_map_filter {l : List α} (hn : (l.map key).Nodup) (p : α → Bool) :
    ((l.filter p).map key).Nodup :=
  List.Nodup.sublist ((List.filter_sublist).map key) hn

end Savu
