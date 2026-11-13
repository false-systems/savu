import Savu.Ledger
import Savu.Keyed

/-!
# Facts about the cut order and reclaim

The central fact is `sum_cut`: the cuts that reclaim makes add up to exactly
what was asked for, or to all Elastic memory if that is less. It holds because
the cut order is a strict total order on consumers with distinct ids, so the
consumers line up one after another and each one's cut picks up where the one
before it stopped.
-/

namespace Savu

open Ledger

/-! ## The cut order is a strict total order -/

theorem cutsBefore_iff (a b : Consumer) :
    cutsBefore a b = true ↔ a.priority < b.priority ∨ (a.priority = b.priority ∧ a.id < b.id) := by
  simp [cutsBefore]

theorem cutsBefore_irrefl (a : Consumer) : cutsBefore a a = false := by
  simp [cutsBefore]

theorem cutsBefore_asymm {a b : Consumer} (h : cutsBefore a b = true) :
    cutsBefore b a = false := by
  rw [cutsBefore_iff] at h
  rw [← Bool.not_eq_true, cutsBefore_iff]
  dsimp only [ConsumerId] at h ⊢
  omega

theorem cutsBefore_trans {a b c : Consumer} (h1 : cutsBefore a b = true)
    (h2 : cutsBefore b c = true) : cutsBefore a c = true := by
  rw [cutsBefore_iff] at *
  dsimp only [ConsumerId] at *
  omega

theorem cutsBefore_total {a b : Consumer} (h : a.id ≠ b.id) :
    cutsBefore a b = true ∨ cutsBefore b a = true := by
  rw [cutsBefore_iff, cutsBefore_iff]
  dsimp only [ConsumerId] at *
  omega

/-- A non-empty list of consumers with distinct ids has one that every other
member is cut before: the one reclaim reaches last. -/
theorem exists_last (E : List Consumer) (hn : (E.map (·.id)).Nodup) (hne : E ≠ []) :
    ∃ m ∈ E, ∀ c ∈ E, c.id ≠ m.id → cutsBefore c m = true := by
  induction E with
  | nil => exact absurd rfl hne
  | cons a t ih =>
    by_cases ht : t = []
    · subst ht
      refine ⟨a, by simp, ?_⟩
      intro c hc hne'
      simp at hc
      exact absurd (congrArg Consumer.id hc) hne'
    · obtain ⟨m, hm, hmax⟩ := ih (nodup_tail Consumer.id hn) ht
      have ham : a.id ≠ m.id := fun e => key_not_mem_of_nodup Consumer.id hn hm e.symm
      by_cases hma : cutsBefore m a = true
      · refine ⟨a, by simp, ?_⟩
        intro c hc hca
        simp only [List.mem_cons] at hc
        rcases hc with rfl | hc
        · exact absurd rfl hca
        · by_cases hcm : c.id = m.id
          · have := eq_of_key_eq Consumer.id (nodup_tail Consumer.id hn) hc hm hcm
            subst this
            exact hma
          · exact cutsBefore_trans (hmax c hc hcm) hma
      · refine ⟨m, by simp [hm], ?_⟩
        intro c hc hcm
        simp only [List.mem_cons] at hc
        rcases hc with rfl | hc
        · rcases cutsBefore_total ham with h | h
          · exact h
          · exact absurd h hma
        · exact hmax c hc hcm

/-! ## Cuts add up -/

/-- Reservations of the consumers in `E` that are cut before `c`. -/
def aheadIn (E : List Consumer) (c : Consumer) : Nat :=
  ((E.filter (cutsBefore · c)).map (·.reservation)).sum

theorem sum_cut_pure (n : Nat) :
    ∀ (E : List Consumer), E.length = n → (E.map (·.id)).Nodup → ∀ x,
      (E.map fun c => min c.reservation (x - aheadIn E c)).sum
        = min x (E.map (·.reservation)).sum := by
  induction n with
  | zero =>
    intro E hlen _ x
    have : E = [] := List.eq_nil_of_length_eq_zero hlen
    subst this
    simp
  | succ n ih =>
    intro E hlen hn x
    have hne : E ≠ [] := by
      intro h; subst h; simp at hlen
    obtain ⟨m, hm, hmax⟩ := exists_last E hn hne
    have hperm : E.Perm (m :: E.erase m) := List.perm_cons_erase hm
    have hn2 : ((m :: E.erase m).map (·.id)).Nodup := ((hperm.map _).nodup_iff).mp hn
    have hn' : ((E.erase m).map (·.id)).Nodup := nodup_tail Consumer.id hn2
    have hlen' : (E.erase m).length = n := by
      rw [List.length_erase_of_mem hm]; omega
    have hid : ∀ c ∈ E.erase m, c.id ≠ m.id := fun c hc =>
      key_not_mem_of_nodup Consumer.id hn2 hc
    -- Every other consumer sees the same amount ahead of it without `m`.
    have hahead : ∀ c ∈ E.erase m, aheadIn E c = aheadIn (E.erase m) c := by
      intro c hc
      have hcm : cutsBefore m c = false :=
        cutsBefore_asymm (hmax c (List.mem_of_mem_erase hc) (hid c hc))
      unfold aheadIn
      apply List.Perm.sum_nat
      apply List.Perm.map
      have := hperm.filter (cutsBefore · c)
      simpa [List.filter_cons, hcm] using this
    -- Everything else is ahead of `m`.
    have hlast : aheadIn E m = ((E.erase m).map (·.reservation)).sum := by
      unfold aheadIn
      apply List.Perm.sum_nat
      apply List.Perm.map
      have hp := hperm.filter (cutsBefore · m)
      have hall : (E.erase m).filter (cutsBefore · m) = E.erase m := by
        rw [List.filter_eq_self]
        intro c hc
        exact hmax c (List.mem_of_mem_erase hc) (hid c hc)
      simpa [List.filter_cons, cutsBefore_irrefl, hall] using hp
    have hsum : (E.map fun c => min c.reservation (x - aheadIn E c)).sum
        = min m.reservation (x - aheadIn E m)
          + ((E.erase m).map fun c => min c.reservation (x - aheadIn (E.erase m) c)).sum := by
      rw [(hperm.map _).sum_nat]
      simp only [List.map_cons, List.sum_cons]
      congr 2
      apply List.map_congr_left
      intro c hc
      rw [hahead c hc]
    have hres : (E.map (·.reservation)).sum
        = m.reservation + ((E.erase m).map (·.reservation)).sum := by
      rw [(hperm.map _).sum_nat]
      simp
    rw [hsum, ih (E.erase m) hlen' hn' x, hlast, hres]
    omega

theorem sum_map_zero {α : Type} (l : List α) : (l.map fun _ => (0 : Nat)).sum = 0 := by
  induction l <;> simp_all

theorem cut_le (l : Ledger) (x : Nat) (c : Consumer) : l.cut x c ≤ c.reservation := by
  unfold cut
  split <;> omega

theorem cut_not_elastic (l : Ledger) (x : Nat) (c : Consumer) (h : c.kind ≠ .Elastic) :
    l.cut x c = 0 := by
  simp [cut, h]

/-- Only Elastic consumers are cut. -/
theorem sum_cut_eq_elastic (l : Ledger) (x : Nat) :
    (l.consumers.map (l.cut x)).sum
      = ((l.consumers.filter (·.kind == .Elastic)).map (l.cut x)).sum := by
  rw [sum_split l.consumers (·.kind == .Elastic) (l.cut x)]
  have : ((l.consumers.filter fun c => !(c.kind == .Elastic)).map (l.cut x))
      = (l.consumers.filter fun c => !(c.kind == .Elastic)).map fun _ => 0 := by
    apply List.map_congr_left
    intro c hc
    simp only [List.mem_filter] at hc
    exact cut_not_elastic l x c (by simpa using hc.2)
  rw [this, sum_map_zero]
  rfl

/-- The cuts add up to what was asked for, or to all Elastic memory if that is
less. -/
theorem sum_cut (l : Ledger) (x : Nat) (hn : (l.consumers.map (·.id)).Nodup) :
    (l.consumers.map (l.cut x)).sum = min x l.elastic := by
  rw [sum_cut_eq_elastic]
  let E := l.consumers.filter (·.kind == .Elastic)
  have hnE : (E.map (·.id)).Nodup := nodup_map_filter Consumer.id hn _
  have hcut : ∀ c ∈ E, l.cut x c = min c.reservation (x - aheadIn E c) := by
    intro c hc
    simp only [E, List.mem_filter, beq_iff_eq] at hc
    simp only [cut, hc.2, ite_true]
    congr 2
    unfold ahead aheadIn
    rw [List.filter_filter]
    congr 2
    apply List.filter_congr
    intro v _
    exact Bool.and_comm ..
  rw [List.map_congr_left hcut]
  exact sum_cut_pure E.length E rfl hnE x

/-! ## What reclaim does to a ledger -/

theorem reclaim_find (l : Ledger) (x : Nat) (c : ConsumerId) :
    (l.reclaim x).consumer? c
      = (l.consumer? c).map fun v => { v with reservation := v.reservation - l.cut x v } := by
  simp only [consumer?, reclaim, List.find?_map]
  rfl

theorem reclaim_reservationOf_mem (l : Ledger) (x : Nat) (hn : (l.consumers.map (·.id)).Nodup)
    {c : Consumer} (hc : c ∈ l.consumers) :
    (l.reclaim x).reservationOf c.id = c.reservation - l.cut x c := by
  rw [reservationOf, reclaim_find]
  simp only [consumer?, find_key_of_mem Consumer.id hn hc]
  rfl

theorem reclaim_reserved (l : Ledger) (x : Nat) (hn : (l.consumers.map (·.id)).Nodup) :
    (l.reclaim x).reserved + min x l.elastic = l.reserved := by
  rw [← sum_cut l x hn]
  unfold reserved reclaim
  simp only [List.map_map]
  exact sum_map_sub l.consumers (·.reservation) (l.cut x) fun c _ => cut_le l x c

theorem reclaim_elastic (l : Ledger) (x : Nat) (hn : (l.consumers.map (·.id)).Nodup) :
    (l.reclaim x).elastic + min x l.elastic = l.elastic := by
  rw [← sum_cut l x hn, sum_cut_eq_elastic]
  unfold elastic reclaim
  simp only [List.filter_map, List.map_map, Function.comp_def]
  exact sum_map_sub _ (·.reservation) (l.cut x) fun c _ => cut_le l x c

end Savu
