import Savu.StepFacts

/-!
# What each operation does to the accounts

Capacity, the total, kinds, Protected reservations, the unclaimed charge and the
alarm, one successful operation at a time.
-/

namespace Savu

open Ledger

theorem total_with_buffers (l : Ledger) (bs : List Buffer) :
    ({ l with buffers := bs } : Ledger).total = l.reserved + (bs.map (·.size)).sum + l.debt := rfl

theorem total_with_debt (l : Ledger) (d o : Nat) :
    ({ l with debt := d, overrun := o } : Ledger).total = l.reserved + l.shared + d := rfl

theorem reclaim_protected (l : Ledger) (x : Nat) (c : ConsumerId)
    (hp : l.kindOf c = some .Protected) :
    (l.reclaim x).reservationOf c = l.reservationOf c := by
  unfold reservationOf
  rw [reclaim_find]
  unfold kindOf at hp
  cases h : l.consumer? c with
  | none => simp [h] at hp
  | some v =>
    simp only [h, Option.map_some, Option.some.injEq] at hp
    simp [cut_not_elastic l x v (by rw [hp]; decide)]

/-- After making room, the consumer `x` is still there with the same class,
floor and, if Protected, the same reservation. -/
theorem makeRoom_find_protected (l : Ledger) (n : Nat) {c : ConsumerId} {x : Consumer}
    (hx : l.consumer? c = some x) (hk : x.kind = .Protected) :
    ∃ x1, (l.makeRoom n).consumer? c = some x1 ∧ x1.kind = .Protected ∧
      x1.reservation = x.reservation := by
  rcases makeRoom_cases l n with ⟨_, hm⟩ | ⟨_, hm⟩ <;> rw [hm]
  · exact ⟨x, hx, hk, rfl⟩
  · refine ⟨{ x with reservation := x.reservation - l.cut (n - l.room) x },
      by rw [reclaim_find, hx]; rfl, hk, ?_⟩
    simp [cut_not_elastic l _ x (by rw [hk]; decide)]

theorem exec_capacity {l l' : Ledger} {op : Op} (h : exec l op = .ok l') :
    l'.capacity = l.capacity := by
  cases op with
  | reserve c n =>
    obtain ⟨x, _, ⟨_, _, rfl⟩ | ⟨_, _, _, rfl⟩⟩ := exec_reserve_ok h
    · rfl
    · exact (makeRoom_fields l n).1
  | release c n => obtain ⟨x, _, _, rfl⟩ := exec_release_ok h; rfl
  | share b c s => obtain ⟨_, ⟨_, _, _, rfl⟩ | ⟨_, _, rfl⟩⟩ := exec_share_ok h <;> rfl
  | unshare b c => obtain ⟨_, _, _, ⟨_, rfl⟩ | ⟨_, rfl⟩⟩ := exec_unshare_ok h <;> rfl
  | grow_debt n => rw [exec_grow_debt] at h; cases h; exact (makeRoom_fields l n).1
  | shrink_debt n => obtain ⟨_, rfl⟩ := exec_shrink_debt_ok h; rfl
  | reclaim x => rw [exec_reclaim] at h; cases h; rfl

/-- Each operation keeps the total within capacity. -/
theorem exec_within {l l' : Ledger} {op : Op} (hwf : l.WellFormed)
    (hin : l.total ≤ l.capacity) (h : exec l op = .ok l') : l'.total ≤ l'.capacity := by
  rw [exec_capacity h]
  cases op with
  | reserve c n =>
    obtain ⟨x, hx, ⟨hk, hn, rfl⟩ | ⟨hk, _, hn, rfl⟩⟩ := exec_reserve_ok h
    · have := setReservation_reserved l hwf.1 hx (x.reservation + n)
      simp only [total, room] at *
      exact Nat.le_trans (by simp only [setReservation, shared] at *; omega) (Nat.le_refl _)
    · have hwf1 := makeRoom_wellFormed l n hwf
      have hle := makeRoom_total_le l n hwf.1
      obtain ⟨hcap, -, -, -⟩ := makeRoom_fields l n
      obtain ⟨x1, hx1, -, hr⟩ := makeRoom_find_protected l n hx hk
      have := setReservation_reserved (l.makeRoom n) hwf1.1 hx1 (x.reservation + n)
      have hs : ((l.makeRoom n).setReservation c (x.reservation + n)).shared
          = (l.makeRoom n).shared := rfl
      have hd : ((l.makeRoom n).setReservation c (x.reservation + n)).debt
          = (l.makeRoom n).debt := rfl
      simp only [total, room] at *
      omega
  | release c n =>
    obtain ⟨x, hx, hn, rfl⟩ := exec_release_ok h
    have := setReservation_reserved l hwf.1 hx (x.reservation - n)
    have hs : (l.setReservation c (x.reservation - n)).shared = l.shared := rfl
    have hd : (l.setReservation c (x.reservation - n)).debt = l.debt := rfl
    simp only [total] at *
    omega
  | share b c s =>
    obtain ⟨_, ⟨buf, hb, _, rfl⟩ | ⟨hb, hs, rfl⟩⟩ := exec_share_ok h
    · rw [total_with_buffers, shared_map_holders]
      exact hin
    · rw [total_with_buffers]
      simp only [total, room, shared] at *
      simp only [List.map_append, List.sum_append, List.map_cons, List.map_nil,
        List.sum_cons, List.sum_nil]
      omega
  | unshare b c =>
    obtain ⟨buf, hb, _, ⟨_, rfl⟩ | ⟨_, rfl⟩⟩ := exec_unshare_ok h
    · rw [total_with_buffers]
      obtain ⟨hbm, rfl⟩ := buffer?_mem hb
      have := sum_filter_key Buffer.id hwf.2.1 hbm (·.size)
      simp only [total, shared] at *
      omega
    · rw [total_with_buffers, shared_map_holders]
      exact hin
  | grow_debt n =>
    rw [exec_grow_debt] at h
    cases h
    have hle := makeRoom_total_le l n hwf.1
    obtain ⟨hcap, -, -, -⟩ := makeRoom_fields l n
    rw [total_with_debt]
    simp only [total, room] at *
    omega
  | shrink_debt n =>
    obtain ⟨_, rfl⟩ := exec_shrink_debt_ok h
    rw [total_with_debt]
    simp only [total] at *
    omega
  | reclaim x =>
    rw [exec_reclaim] at h
    cases h
    have := reclaim_reserved l x hwf.1
    obtain ⟨-, -, hs, hd, -⟩ := reclaim_fields l x
    simp only [total] at *
    omega

theorem exec_kindOf {l l' : Ledger} {op : Op} (h : exec l op = .ok l') (d : ConsumerId) :
    l'.kindOf d = l.kindOf d := by
  cases op with
  | reserve c n =>
    obtain ⟨x, _, ⟨_, _, rfl⟩ | ⟨_, _, _, rfl⟩⟩ := exec_reserve_ok h
    · exact setReservation_kindOf l c _ d
    · rw [setReservation_kindOf, makeRoom_kindOf]
  | release c n =>
    obtain ⟨x, _, _, rfl⟩ := exec_release_ok h
    exact setReservation_kindOf l c _ d
  | share b c s => obtain ⟨_, ⟨_, _, _, rfl⟩ | ⟨_, _, rfl⟩⟩ := exec_share_ok h <;> rfl
  | unshare b c => obtain ⟨_, _, _, ⟨_, rfl⟩ | ⟨_, rfl⟩⟩ := exec_unshare_ok h <;> rfl
  | grow_debt n =>
    rw [exec_grow_debt] at h
    cases h
    exact makeRoom_kindOf l n d
  | shrink_debt n => obtain ⟨_, rfl⟩ := exec_shrink_debt_ok h; rfl
  | reclaim x =>
    rw [exec_reclaim] at h
    cases h
    exact reclaim_kindOf l x d

/-- No operation but the consumer's own release lowers a Protected reservation. -/
theorem exec_protected {l l' : Ledger} {op : Op} (h : exec l op = .ok l') {c : ConsumerId}
    (hp : l.kindOf c = some .Protected) (hop : ∀ n, op ≠ .release c n) :
    l.reservationOf c ≤ l'.reservationOf c := by
  cases op with
  | reserve c' n =>
    obtain ⟨x, hx, ⟨hk, _, rfl⟩ | ⟨hk, _, _, rfl⟩⟩ := exec_reserve_ok h
    · have hne : c ≠ c' := by
        rintro rfl
        simp [kindOf, hx, hk] at hp
      rw [setReservation_other l c' _ c hne]
      exact Nat.le_refl _
    · rw [← makeRoom_protected l n c hp]
      by_cases hcc : c = c'
      · subst hcc
        have hsome : ((l.makeRoom n).consumer? c).isSome := by
          rw [makeRoom_find_isSome, hx]; rfl
        rw [setReservation_self _ c _ hsome, makeRoom_protected l n c hp]
        simp [reservationOf, hx]
      · rw [setReservation_other _ c' _ c hcc]
        exact Nat.le_refl _
  | release c' n =>
    obtain ⟨x, hx, _, rfl⟩ := exec_release_ok h
    have hne : c ≠ c' := by
      rintro rfl
      exact hop n rfl
    rw [setReservation_other l c' _ c hne]
    exact Nat.le_refl _
  | share b c' s =>
    obtain ⟨_, ⟨_, _, _, rfl⟩ | ⟨_, _, rfl⟩⟩ := exec_share_ok h <;> exact Nat.le_refl _
  | unshare b c' =>
    obtain ⟨_, _, _, ⟨_, rfl⟩ | ⟨_, rfl⟩⟩ := exec_unshare_ok h <;> exact Nat.le_refl _
  | grow_debt n =>
    rw [exec_grow_debt] at h
    cases h
    show l.reservationOf c ≤ (l.makeRoom n).reservationOf c
    rw [makeRoom_protected l n c hp]
    exact Nat.le_refl _
  | shrink_debt n =>
    obtain ⟨_, rfl⟩ := exec_shrink_debt_ok h
    exact Nat.le_refl _
  | reclaim x =>
    rw [exec_reclaim] at h
    cases h
    rw [reclaim_protected l x c hp]
    exact Nat.le_refl _

/-- Only `grow_debt` and `shrink_debt` touch debt and overrun directly. -/
theorem exec_charge {l l' : Ledger} {op : Op} (h : exec l op = .ok l')
    (hop : ∀ n, op ≠ .grow_debt n ∧ op ≠ .shrink_debt n) :
    l'.debt = l.debt ∧ l'.overrun = l.overrun := by
  cases op with
  | reserve c n =>
    obtain ⟨x, _, ⟨_, _, rfl⟩ | ⟨_, _, _, rfl⟩⟩ := exec_reserve_ok h
    · exact ⟨rfl, rfl⟩
    · exact ⟨(makeRoom_fields l n).2.2.1, (makeRoom_fields l n).2.2.2⟩
  | release c n => obtain ⟨x, _, _, rfl⟩ := exec_release_ok h; exact ⟨rfl, rfl⟩
  | share b c s =>
    obtain ⟨_, ⟨_, _, _, rfl⟩ | ⟨_, _, rfl⟩⟩ := exec_share_ok h <;> exact ⟨rfl, rfl⟩
  | unshare b c =>
    obtain ⟨_, _, _, ⟨_, rfl⟩ | ⟨_, rfl⟩⟩ := exec_unshare_ok h <;> exact ⟨rfl, rfl⟩
  | grow_debt n => exact absurd rfl (hop n).1
  | shrink_debt n => exact absurd rfl (hop n).2
  | reclaim x => rw [exec_reclaim] at h; cases h; exact ⟨rfl, rfl⟩

/-- After any operation on a valid ledger, overrun means no Elastic memory is
left. Absorbing then makes the room 0 as well. -/
theorem exec_alarm {l l' : Ledger} {op : Op} (hv : l.Valid) (h : exec l op = .ok l')
    (ho : 0 < l'.overrun) : l'.elastic = 0 := by
  obtain ⟨hwf, hin, halarm⟩ := hv
  cases op with
  | reserve c n =>
    obtain ⟨x, hx, ⟨hk, hn, rfl⟩ | ⟨hk, _, _, rfl⟩⟩ := exec_reserve_ok h
    · have ⟨hr, he⟩ := halarm ho
      have := setReservation_elastic l hwf.1 hx (x.reservation + n)
      simp only [hk] at this
      simp at this
      omega
    · have hwf1 := makeRoom_wellFormed l n hwf
      obtain ⟨-, -, -, hov⟩ := makeRoom_fields l n
      have ho' : 0 < l.overrun := by
        have : ((l.makeRoom n).setReservation c (x.reservation + n)).overrun
            = (l.makeRoom n).overrun := rfl
        omega
      have he := (halarm ho').2
      have hle := makeRoom_elastic_le l n hwf.1
      obtain ⟨x1, hx1, hk1, -⟩ := makeRoom_find_protected l n hx hk
      have := setReservation_elastic (l.makeRoom n) hwf1.1 hx1 (x.reservation + n)
      simp [hk1] at this
      omega
  | release c n =>
    obtain ⟨x, hx, hn, rfl⟩ := exec_release_ok h
    have he := (halarm ho).2
    have := setReservation_elastic l hwf.1 hx (x.reservation - n)
    split at this <;> omega
  | share b c s =>
    obtain ⟨_, ⟨_, _, _, rfl⟩ | ⟨_, _, rfl⟩⟩ := exec_share_ok h <;> exact (halarm ho).2
  | unshare b c =>
    obtain ⟨_, _, _, ⟨_, rfl⟩ | ⟨_, rfl⟩⟩ := exec_unshare_ok h <;> exact (halarm ho).2
  | grow_debt n =>
    rw [exec_grow_debt] at h
    cases h
    show (l.makeRoom n).elastic = 0
    obtain ⟨-, -, -, hov⟩ := makeRoom_fields l n
    have hle := makeRoom_elastic_le l n hwf.1
    by_cases hl : 0 < l.overrun
    · have := (halarm hl).2
      omega
    · have hgrow : (l.makeRoom n).room < n := by
        simp only at ho
        omega
      rcases makeRoom_room l n hwf.1 hin with hfit | ⟨he, -⟩
      · omega
      · exact he
  | shrink_debt n =>
    obtain ⟨_, rfl⟩ := exec_shrink_debt_ok h
    have : 0 < l.overrun := by simp only at ho; omega
    exact (halarm this).2
  | reclaim x =>
    rw [exec_reclaim] at h
    cases h
    have := reclaim_elastic l x hwf.1
    have : 0 < l.overrun := ho
    have := (halarm this).2
    omega

end Savu
