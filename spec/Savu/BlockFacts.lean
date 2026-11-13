import Savu.ReclaimFacts

/-!
# Facts about the building blocks

Every operation is made of a few blocks: change some reservations (one
consumer's, or reclaim's cuts), make room, and absorb overrun into debt. Each
block's effect on the accounts is stated here once.
-/

namespace Savu

open Ledger

/-! ## Changing reservations only -/

/-- Consumers with new reservations and nothing else changed. -/
def mapRes (cs : List Consumer) (g : Consumer → Nat) : List Consumer :=
  cs.map fun x => { x with reservation := g x }

theorem mapRes_ids (cs : List Consumer) (g : Consumer → Nat) :
    (mapRes cs g).map (·.id) = cs.map (·.id) := by
  simp [mapRes]

theorem mapRes_find (cs : List Consumer) (g : Consumer → Nat) (d : ConsumerId) :
    (mapRes cs g).find? (·.id == d) = (cs.find? (·.id == d)).map fun x => { x with reservation := g x } := by
  simp only [mapRes, List.find?_map]
  rfl

theorem setReservation_consumers (l : Ledger) (c : ConsumerId) (r : Nat) :
    (l.setReservation c r).consumers
      = mapRes l.consumers fun x => if x.id = c then r else x.reservation := by
  simp only [setReservation, mapRes]
  apply List.map_congr_left
  intro x _
  split <;> rfl

theorem reclaim_consumers (l : Ledger) (y : Nat) :
    (l.reclaim y).consumers = mapRes l.consumers fun x => x.reservation - l.cut y x := rfl

theorem wellFormed_congr {l l' : Ledger} (hc : l'.consumers = l.consumers)
    (hb : l'.buffers = l.buffers) : l'.WellFormed ↔ l.WellFormed := by
  unfold WellFormed consumer?
  rw [hc, hb]

/-- Changing only reservations keeps a ledger well formed, as long as no
Protected consumer goes above its floor. -/
theorem mapRes_wellFormed {l l' : Ledger} (g : Consumer → Nat) (hwf : l.WellFormed)
    (hc : l'.consumers = mapRes l.consumers g) (hb : l'.buffers = l.buffers)
    (hg : ∀ x ∈ l.consumers, x.kind = .Protected → g x ≤ x.floor) : l'.WellFormed := by
  obtain ⟨h1, h2, h3, h4⟩ := hwf
  refine ⟨?_, ?_, ?_, ?_⟩
  · rw [hc, mapRes_ids]; exact h1
  · rw [hb]; exact h2
  · intro y hy
    rw [hc] at hy
    simp only [mapRes, List.mem_map] at hy
    obtain ⟨x, hx, rfl⟩ := hy
    exact ⟨fun he => (h3 x hx).1 he, fun hp => hg x hx hp⟩
  · intro b hbm
    rw [hb] at hbm
    obtain ⟨k1, k2, k3⟩ := h4 b hbm
    refine ⟨k1, k2, fun h hh => ?_⟩
    simp only [consumer?, hc, mapRes_find, Option.isSome_map]
    exact k3 h hh

/-! ## Changing one reservation -/

theorem setReservation_find (l : Ledger) (c : ConsumerId) (r : Nat) (d : ConsumerId) :
    (l.setReservation c r).consumer? d
      = (l.consumer? d).map fun x => { x with reservation := if x.id = c then r else x.reservation } := by
  simp only [consumer?, setReservation_consumers, mapRes_find]

theorem setReservation_kindOf (l : Ledger) (c : ConsumerId) (r : Nat) (d : ConsumerId) :
    (l.setReservation c r).kindOf d = l.kindOf d := by
  simp only [kindOf, setReservation_find, Option.map_map]
  rfl

theorem setReservation_self (l : Ledger) (c : ConsumerId) (r : Nat) (h : (l.consumer? c).isSome) :
    (l.setReservation c r).reservationOf c = r := by
  unfold reservationOf
  rw [setReservation_find]
  cases hx : l.consumer? c with
  | none => simp [hx] at h
  | some x =>
    have : x.id = c := by
      have := List.find?_some hx
      simpa using this
    simp [this]

theorem setReservation_other (l : Ledger) (c : ConsumerId) (r : Nat) (d : ConsumerId)
    (hd : d ≠ c) : (l.setReservation c r).reservationOf d = l.reservationOf d := by
  unfold reservationOf
  rw [setReservation_find]
  cases hx : l.consumer? d with
  | none => simp
  | some x =>
    have : x.id = d := by
      have := List.find?_some hx
      simpa using this
    simp [this, hd]

theorem consumer?_mem {l : Ledger} {c : ConsumerId} {x : Consumer} (h : l.consumer? c = some x) :
    x ∈ l.consumers ∧ x.id = c := by
  refine ⟨List.mem_of_find?_eq_some h, ?_⟩
  have := List.find?_some h
  simpa using this

/-- With unique ids, giving consumer `x` the reservation `r` changes a sum by
exactly `x`'s own difference. -/
theorem setReservation_sum (l : Ledger) (hn : (l.consumers.map (·.id)).Nodup)
    {c : ConsumerId} {x : Consumer} (hx : l.consumer? c = some x) (r : Nat) (w : Consumer → Nat) :
    ((l.setReservation c r).consumers.map w).sum + w x
      = (l.consumers.map w).sum + w { x with reservation := r } := by
  obtain ⟨hm, rfl⟩ := consumer?_mem hx
  have := sum_update Consumer.id hn hm
    (fun y => if y.id = x.id then { y with reservation := r } else y)
    (fun y hy => by simp [hy]) w
  simpa [setReservation] using this

theorem elastic_eq_sum_ite (l : Ledger) :
    l.elastic = (l.consumers.map fun v => if v.kind == .Elastic then v.reservation else 0).sum :=
  sum_filter_eq_sum_ite _ _ _

theorem setReservation_reserved (l : Ledger) (hn : (l.consumers.map (·.id)).Nodup)
    {c : ConsumerId} {x : Consumer} (hx : l.consumer? c = some x) (r : Nat) :
    (l.setReservation c r).reserved + x.reservation = l.reserved + r := by
  have := setReservation_sum l hn hx r (·.reservation)
  simpa [reserved] using this

theorem setReservation_elastic (l : Ledger) (hn : (l.consumers.map (·.id)).Nodup)
    {c : ConsumerId} {x : Consumer} (hx : l.consumer? c = some x) (r : Nat) :
    (l.setReservation c r).elastic + (if x.kind == .Elastic then x.reservation else 0)
      = l.elastic + (if x.kind == .Elastic then r else 0) := by
  have := setReservation_sum l hn hx r fun v => if v.kind == .Elastic then v.reservation else 0
  rw [elastic_eq_sum_ite, elastic_eq_sum_ite]
  simpa using this

/-! ## Reclaim -/

theorem reclaim_fields (l : Ledger) (y : Nat) :
    (l.reclaim y).capacity = l.capacity ∧ (l.reclaim y).buffers = l.buffers ∧
      (l.reclaim y).shared = l.shared ∧ (l.reclaim y).debt = l.debt ∧
      (l.reclaim y).overrun = l.overrun :=
  ⟨rfl, rfl, rfl, rfl, rfl⟩

theorem reclaim_wellFormed (l : Ledger) (y : Nat) (hwf : l.WellFormed) :
    (l.reclaim y).WellFormed :=
  mapRes_wellFormed _ hwf (reclaim_consumers l y) rfl fun x hx hp =>
    Nat.le_trans (Nat.sub_le _ _) ((hwf.2.2.1 x hx).2 hp)

theorem reclaim_kindOf (l : Ledger) (y : Nat) (d : ConsumerId) :
    (l.reclaim y).kindOf d = l.kindOf d := by
  simp only [kindOf, reclaim_find, Option.map_map]
  rfl

theorem reclaim_room (l : Ledger) (y : Nat) (hn : (l.consumers.map (·.id)).Nodup)
    (hin : l.total ≤ l.capacity) :
    (l.reclaim y).room = l.room + min y l.elastic := by
  have h := reclaim_reserved l y hn
  have := reclaim_fields l y
  simp only [room, total] at *
  omega

/-! ## Making room -/

theorem makeRoom_cases (l : Ledger) (n : Nat) :
    (n ≤ l.room ∧ l.makeRoom n = l) ∨ (l.room < n ∧ l.makeRoom n = l.reclaim (n - l.room)) := by
  unfold makeRoom
  split
  · exact Or.inl ⟨by assumption, rfl⟩
  · exact Or.inr ⟨by omega, rfl⟩

theorem makeRoom_wellFormed (l : Ledger) (n : Nat) (hwf : l.WellFormed) :
    (l.makeRoom n).WellFormed := by
  rcases makeRoom_cases l n with ⟨_, h⟩ | ⟨_, h⟩ <;> rw [h]
  · exact hwf
  · exact reclaim_wellFormed l _ hwf

theorem makeRoom_fields (l : Ledger) (n : Nat) :
    (l.makeRoom n).capacity = l.capacity ∧ (l.makeRoom n).buffers = l.buffers ∧
      (l.makeRoom n).debt = l.debt ∧ (l.makeRoom n).overrun = l.overrun := by
  rcases makeRoom_cases l n with ⟨_, h⟩ | ⟨_, h⟩ <;> rw [h] <;> exact ⟨rfl, rfl, rfl, rfl⟩

theorem makeRoom_kindOf (l : Ledger) (n : Nat) (d : ConsumerId) :
    (l.makeRoom n).kindOf d = l.kindOf d := by
  rcases makeRoom_cases l n with ⟨_, h⟩ | ⟨_, h⟩ <;> rw [h]
  exact reclaim_kindOf l _ d

theorem makeRoom_total_le (l : Ledger) (n : Nat) (hn : (l.consumers.map (·.id)).Nodup) :
    (l.makeRoom n).total ≤ l.total := by
  rcases makeRoom_cases l n with ⟨_, h⟩ | ⟨_, h⟩ <;> rw [h]
  · exact Nat.le_refl _
  · have := reclaim_reserved l (n - l.room) hn
    have := reclaim_fields l (n - l.room)
    simp only [total] at *
    omega

theorem makeRoom_elastic_le (l : Ledger) (n : Nat) (hn : (l.consumers.map (·.id)).Nodup) :
    (l.makeRoom n).elastic ≤ l.elastic := by
  rcases makeRoom_cases l n with ⟨_, h⟩ | ⟨_, h⟩ <;> rw [h]
  · exact Nat.le_refl _
  · have := reclaim_elastic l (n - l.room) hn
    omega

/-- After making room for `n` bytes, either they fit, or every Elastic byte has
been cut and the room is everything the rest leaves free. -/
theorem makeRoom_room (l : Ledger) (n : Nat) (hn : (l.consumers.map (·.id)).Nodup)
    (hin : l.total ≤ l.capacity) :
    n ≤ (l.makeRoom n).room ∨
      ((l.makeRoom n).elastic = 0 ∧ (l.makeRoom n).room = l.room + l.elastic) := by
  rcases makeRoom_cases l n with ⟨hle, h⟩ | ⟨hlt, h⟩ <;> rw [h]
  · exact Or.inl hle
  · have hr := reclaim_room l (n - l.room) hn hin
    have he := reclaim_elastic l (n - l.room) hn
    by_cases hfit : n - l.room ≤ l.elastic
    · left; omega
    · right; omega

theorem makeRoom_protected (l : Ledger) (n : Nat) (c : ConsumerId)
    (hp : l.kindOf c = some .Protected) :
    (l.makeRoom n).reservationOf c = l.reservationOf c := by
  rcases makeRoom_cases l n with ⟨_, h⟩ | ⟨_, h⟩ <;> rw [h]
  unfold reservationOf
  rw [reclaim_find]
  unfold kindOf at hp
  cases hx : l.consumer? c with
  | none => simp [hx] at hp
  | some v =>
    simp only [hx, Option.map_some, Option.some.injEq] at hp
    simp [cut_not_elastic l _ v (by rw [hp]; decide)]

theorem makeRoom_find_isSome (l : Ledger) (n : Nat) (c : ConsumerId) :
    ((l.makeRoom n).consumer? c).isSome = (l.consumer? c).isSome := by
  rcases makeRoom_cases l n with ⟨_, h⟩ | ⟨_, h⟩ <;> rw [h]
  simp [reclaim_find]

/-! ## Absorbing overrun into debt -/

theorem absorb_fields (l : Ledger) :
    l.absorb.capacity = l.capacity ∧ l.absorb.consumers = l.consumers ∧
      l.absorb.buffers = l.buffers ∧
      l.absorb.debt = l.debt + min l.overrun l.room ∧
      l.absorb.overrun = l.overrun - min l.overrun l.room :=
  ⟨rfl, rfl, rfl, rfl, rfl⟩

theorem absorb_wellFormed (l : Ledger) (hwf : l.WellFormed) : l.absorb.WellFormed :=
  (wellFormed_congr rfl rfl).mpr hwf

theorem absorb_total (l : Ledger) : l.absorb.total = l.total + min l.overrun l.room := by
  simp only [total, absorb, reserved, shared]
  omega

theorem absorb_reservationOf (l : Ledger) (c : ConsumerId) :
    l.absorb.reservationOf c = l.reservationOf c := rfl

theorem absorb_kindOf (l : Ledger) (c : ConsumerId) : l.absorb.kindOf c = l.kindOf c := rfl

theorem absorb_shared (l : Ledger) : l.absorb.shared = l.shared := rfl

theorem absorb_elastic (l : Ledger) : l.absorb.elastic = l.elastic := rfl

end Savu
