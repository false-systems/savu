import Savu.BlockFacts

/-!
# Facts about each operation

First, what a successful `exec` produced, one operation at a time. Then what
that means for well-formedness, the total, kinds, protected reservations, the
unclaimed charge and the alarm.
-/

namespace Savu

open Ledger

/-! ## What a successful operation produced -/

theorem exec_reserve_ok {l l' : Ledger} {c : ConsumerId} {n : Nat}
    (h : exec l (.reserve c n) = .ok l') :
    ∃ x, l.consumer? c = some x ∧
      ((x.kind = .Elastic ∧ n ≤ l.room ∧ l' = l.setReservation c (x.reservation + n)) ∨
       (x.kind = .Protected ∧ x.reservation + n ≤ x.floor ∧ n ≤ (l.makeRoom n).room ∧
         l' = (l.makeRoom n).setReservation c (x.reservation + n))) := by
  cases hx : l.consumer? c with
  | none => simp [exec, hx] at h
  | some x =>
    refine ⟨x, rfl, ?_⟩
    cases hk : x.kind with
    | Elastic =>
      simp only [exec, hx, hk] at h
      split at h
      · simp only [Except.ok.injEq] at h
        exact Or.inl ⟨rfl, by assumption, h.symm⟩
      · simp at h
    | Protected =>
      simp only [exec, hx, hk] at h
      split at h
      · simp at h
      · split at h
        · simp only [Except.ok.injEq] at h
          exact Or.inr ⟨rfl, by omega, by assumption, h.symm⟩
        · simp at h

theorem exec_release_ok {l l' : Ledger} {c : ConsumerId} {n : Nat}
    (h : exec l (.release c n) = .ok l') :
    ∃ x, l.consumer? c = some x ∧ n ≤ x.reservation ∧
      l' = l.setReservation c (x.reservation - n) := by
  cases hx : l.consumer? c with
  | none => simp [exec, hx] at h
  | some x =>
    simp only [exec, hx] at h
    split at h
    · simp only [Except.ok.injEq] at h
      exact ⟨x, rfl, by assumption, h.symm⟩
    · simp at h

theorem exec_share_ok {l l' : Ledger} {b : BufferId} {c : ConsumerId} {s : Nat}
    (h : exec l (.share b c s) = .ok l') :
    (l.consumer? c).isSome ∧
      ((∃ buf, l.buffer? b = some buf ∧ c ∉ buf.holders ∧
          l' = { l with buffers := l.buffers.map fun y =>
            if y.id = b then { y with holders := y.holders ++ [c] } else y }) ∨
       (l.buffer? b = none ∧ s ≤ l.room ∧
          l' = { l with buffers := l.buffers ++ [⟨b, s, [c]⟩] })) := by
  cases hx : l.consumer? c with
  | none => simp [exec, hx] at h
  | some x =>
    refine ⟨rfl, ?_⟩
    cases hb : l.buffer? b with
    | some buf =>
      simp only [exec, hx, hb] at h
      split at h
      · simp at h
      · split at h
        · simp at h
        · simp only [Except.ok.injEq] at h
          exact Or.inl ⟨buf, rfl, by assumption, h.symm⟩
    | none =>
      simp only [exec, hx, hb] at h
      split at h
      · simp only [Except.ok.injEq] at h
        exact Or.inr ⟨rfl, by assumption, h.symm⟩
      · simp at h

theorem exec_unshare_ok {l l' : Ledger} {b : BufferId} {c : ConsumerId}
    (h : exec l (.unshare b c) = .ok l') :
    ∃ buf, l.buffer? b = some buf ∧ c ∈ buf.holders ∧
      ((buf.holders = [c] ∧ l' = { l with buffers := l.buffers.filter (·.id != b) }) ∨
       (buf.holders ≠ [c] ∧ l' = { l with buffers := l.buffers.map fun y =>
          if y.id = b then { y with holders := y.holders.erase c } else y })) := by
  cases hb : l.buffer? b with
  | none => simp [exec, hb] at h
  | some buf =>
    simp only [exec, hb] at h
    split at h
    · simp at h
    · rename_i hmem
      refine ⟨buf, rfl, by simpa using hmem, ?_⟩
      split at h
      · simp only [Except.ok.injEq] at h
        exact Or.inl ⟨by assumption, h.symm⟩
      · simp only [Except.ok.injEq] at h
        exact Or.inr ⟨by assumption, h.symm⟩

/-- `grow_debt` is never refused. -/
theorem exec_grow_debt (l : Ledger) (n : Nat) :
    exec l (.grow_debt n) = .ok { l.makeRoom n with
      debt := (l.makeRoom n).debt + min n (l.makeRoom n).room
      overrun := (l.makeRoom n).overrun + (n - min n (l.makeRoom n).room) } := rfl

theorem exec_shrink_debt_ok {l l' : Ledger} {n : Nat}
    (h : exec l (.shrink_debt n) = .ok l') :
    n ≤ l.debt + l.overrun ∧
      l' = { l with overrun := l.overrun - min n l.overrun,
                    debt := l.debt - (n - min n l.overrun) } := by
  simp only [exec] at h
  split at h
  · simp at h
  · simp only [Except.ok.injEq] at h
    exact ⟨by omega, h.symm⟩

/-- `reclaim` is never refused. -/
theorem exec_reclaim (l : Ledger) (x : Nat) : exec l (.reclaim x) = .ok (l.reclaim x) := rfl

/-! ## Lookups with unique ids -/

theorem consumer?_of_mem {l : Ledger} (hn : (l.consumers.map (·.id)).Nodup) {c : Consumer}
    (hc : c ∈ l.consumers) : l.consumer? c.id = some c :=
  find_key_of_mem Consumer.id hn hc

theorem buffer?_of_mem {l : Ledger} (hn : (l.buffers.map (·.id)).Nodup) {b : Buffer}
    (hb : b ∈ l.buffers) : l.buffer? b.id = some b :=
  find_key_of_mem Buffer.id hn hb

theorem buffer?_mem {l : Ledger} {b : BufferId} {buf : Buffer} (h : l.buffer? b = some buf) :
    buf ∈ l.buffers ∧ buf.id = b := by
  refine ⟨List.mem_of_find?_eq_some h, ?_⟩
  have := List.find?_some h
  simpa using this

/-- Giving one consumer a new reservation keeps the ledger well formed, as long
as a Protected consumer stays within its floor. -/
theorem setReservation_wellFormed {l : Ledger} (hwf : l.WellFormed) {c : ConsumerId}
    {x : Consumer} (hx : l.consumer? c = some x) (r : Nat)
    (hr : x.kind = .Protected → r ≤ x.floor) : (l.setReservation c r).WellFormed := by
  apply mapRes_wellFormed _ hwf (setReservation_consumers l c r) rfl
  intro y hy hp
  obtain ⟨hxm, hxid⟩ := consumer?_mem hx
  split
  · rename_i hyc
    have := eq_of_key_eq Consumer.id hwf.1 hy hxm (by simp [hyc, hxid])
    subst this
    exact hr hp
  · exact (hwf.2.2.1 y hy).2 hp

/-! ## Buffers -/

theorem erase_ne_nil {hs : List ConsumerId} {c : ConsumerId} (hc : c ∈ hs) (hne : hs ≠ [c]) :
    hs.erase c ≠ [] := by
  match hs, hc with
  | a :: t, hc =>
    by_cases hac : a = c
    · subst hac
      rw [List.erase_cons_head]
      intro ht
      exact hne (by rw [ht])
    · rw [List.erase_cons_tail (by simpa using hac)]
      simp

theorem share_join_wellFormed {l : Ledger} (hwf : l.WellFormed) {b : BufferId} {c : ConsumerId}
    {buf : Buffer} (hc : (l.consumer? c).isSome) (hb : l.buffer? b = some buf)
    (hnew : c ∉ buf.holders) :
    ({ l with buffers := l.buffers.map fun y =>
        if y.id = b then { y with holders := y.holders ++ [c] } else y } : Ledger).WellFormed := by
  obtain ⟨h1, h2, h3, h4⟩ := hwf
  obtain ⟨hbm, hbid⟩ := buffer?_mem hb
  refine ⟨h1, ?_, h3, ?_⟩
  · have : ((l.buffers.map fun y =>
        if y.id = b then { y with holders := y.holders ++ [c] } else y).map (·.id))
        = l.buffers.map (·.id) := by
      simp only [List.map_map]
      apply List.map_congr_left
      intro y _
      simp only [Function.comp]
      split <;> rfl
    simp only [this]
    exact h2
  · intro y hy
    simp only [List.mem_map] at hy
    obtain ⟨z, hz, rfl⟩ := hy
    split
    · rename_i hzb
      have := eq_of_key_eq Buffer.id h2 hz hbm (by simp [hzb, hbid])
      subst this
      obtain ⟨_, k2, k3⟩ := h4 z hz
      refine ⟨by simp, ?_, ?_⟩
      · rw [List.nodup_append]
        refine ⟨k2, by simp, ?_⟩
        intro a ha d hd
        simp only [List.mem_singleton] at hd
        subst hd
        intro e; subst e; exact hnew ha
      · intro h hh
        simp only [List.mem_append, List.mem_singleton] at hh
        rcases hh with hh | rfl
        · exact k3 h hh
        · exact hc
    · exact h4 z hz

theorem share_new_wellFormed {l : Ledger} (hwf : l.WellFormed) {b : BufferId} {c : ConsumerId}
    {s : Nat} (hc : (l.consumer? c).isSome) (hb : l.buffer? b = none) :
    ({ l with buffers := l.buffers ++ [⟨b, s, [c]⟩] } : Ledger).WellFormed := by
  obtain ⟨h1, h2, h3, h4⟩ := hwf
  refine ⟨h1, ?_, h3, ?_⟩
  · simp only [List.map_append, List.map_cons, List.map_nil]
    rw [List.nodup_append]
    refine ⟨h2, by simp, ?_⟩
    intro a ha d hd
    simp only [List.mem_singleton] at hd
    subst hd
    simp only [List.mem_map] at ha
    obtain ⟨y, hy, rfl⟩ := ha
    have := (List.find?_eq_none.mp hb) y hy
    simpa using this
  · intro y hy
    simp only [List.mem_append, List.mem_singleton] at hy
    rcases hy with hy | rfl
    · exact h4 y hy
    · exact ⟨by simp, by simp, fun h hh => by
        simp only [List.mem_singleton] at hh
        subst hh
        exact hc⟩

theorem unshare_last_wellFormed {l : Ledger} (hwf : l.WellFormed) (b : BufferId) :
    ({ l with buffers := l.buffers.filter (·.id != b) } : Ledger).WellFormed := by
  obtain ⟨h1, h2, h3, h4⟩ := hwf
  exact ⟨h1, nodup_map_filter Buffer.id h2 _, h3,
    fun y hy => h4 y (List.mem_filter.mp hy).1⟩

theorem unshare_erase_wellFormed {l : Ledger} (hwf : l.WellFormed) {b : BufferId}
    {c : ConsumerId} {buf : Buffer} (hb : l.buffer? b = some buf) (hc : c ∈ buf.holders)
    (hne : buf.holders ≠ [c]) :
    ({ l with buffers := l.buffers.map fun y =>
        if y.id = b then { y with holders := y.holders.erase c } else y } : Ledger).WellFormed := by
  obtain ⟨h1, h2, h3, h4⟩ := hwf
  obtain ⟨hbm, hbid⟩ := buffer?_mem hb
  refine ⟨h1, ?_, h3, ?_⟩
  · have : ((l.buffers.map fun y =>
        if y.id = b then { y with holders := y.holders.erase c } else y).map (·.id))
        = l.buffers.map (·.id) := by
      simp only [List.map_map]
      apply List.map_congr_left
      intro y _
      simp only [Function.comp]
      split <;> rfl
    simp only [this]
    exact h2
  · intro y hy
    simp only [List.mem_map] at hy
    obtain ⟨z, hz, rfl⟩ := hy
    split
    · rename_i hzb
      have := eq_of_key_eq Buffer.id h2 hz hbm (by simp [hzb, hbid])
      subst this
      obtain ⟨_, k2, k3⟩ := h4 z hz
      exact ⟨erase_ne_nil hc hne, k2.erase c,
        fun h hh => k3 h (List.mem_of_mem_erase hh)⟩
    · exact h4 z hz

theorem shared_map_holders (bs : List Buffer) (f : Buffer → List ConsumerId) (b : BufferId) :
    ((bs.map fun y => if y.id = b then { y with holders := f y } else y).map (·.size)).sum
      = (bs.map (·.size)).sum := by
  simp only [List.map_map]
  congr 1
  apply List.map_congr_left
  intro y _
  simp only [Function.comp]
  split <;> rfl

/-! ## Each operation keeps the ledger well formed -/

theorem exec_wellFormed {l l' : Ledger} {op : Op} (hwf : l.WellFormed)
    (h : exec l op = .ok l') : l'.WellFormed := by
  cases op with
  | reserve c n =>
    obtain ⟨x, hx, ⟨hk, _, rfl⟩ | ⟨hk, hfl, _, rfl⟩⟩ := exec_reserve_ok h
    · exact setReservation_wellFormed hwf hx _ (by rw [hk]; simp)
    · have hwf1 := makeRoom_wellFormed l n hwf
      have hp : l.kindOf c = some .Protected := by simp [kindOf, hx, hk]
      have hres := makeRoom_protected l n c hp
      cases hx1 : (l.makeRoom n).consumer? c with
      | none =>
        have := makeRoom_find_isSome l n c
        simp [hx1, hx] at this
      | some x1 =>
        apply setReservation_wellFormed hwf1 hx1
        intro _
        -- The floor and kind survive making room.
        rcases makeRoom_cases l n with ⟨_, hm⟩ | ⟨_, hm⟩
        · rw [hm, hx] at hx1
          cases hx1
          exact hfl
        · rw [hm, reclaim_find, hx] at hx1
          simp only [Option.map_some, Option.some.injEq] at hx1
          subst hx1
          exact hfl
  | release c n =>
    obtain ⟨x, hx, hn, rfl⟩ := exec_release_ok h
    apply setReservation_wellFormed hwf hx
    intro hp
    obtain ⟨hxm, _⟩ := consumer?_mem hx
    exact Nat.le_trans (Nat.sub_le _ _) ((hwf.2.2.1 x hxm).2 hp)
  | share b c s =>
    obtain ⟨hc, ⟨buf, hb, hnew, rfl⟩ | ⟨hb, _, rfl⟩⟩ := exec_share_ok h
    · exact share_join_wellFormed hwf hc hb hnew
    · exact share_new_wellFormed hwf hc hb
  | unshare b c =>
    obtain ⟨buf, hb, hc, ⟨_, rfl⟩ | ⟨hne, rfl⟩⟩ := exec_unshare_ok h
    · exact unshare_last_wellFormed hwf b
    · exact unshare_erase_wellFormed hwf hb hc hne
  | grow_debt n =>
    rw [exec_grow_debt] at h
    cases h
    exact (wellFormed_congr rfl rfl).mpr (makeRoom_wellFormed l n hwf)
  | shrink_debt n =>
    obtain ⟨_, rfl⟩ := exec_shrink_debt_ok h
    exact (wellFormed_congr rfl rfl).mpr hwf
  | reclaim x =>
    rw [exec_reclaim] at h
    cases h
    exact reclaim_wellFormed l x hwf

end Savu
