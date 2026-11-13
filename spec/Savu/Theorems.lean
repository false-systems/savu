import Savu.Ledger
import Savu.Settle
import Savu.SettleFacts
import Savu.RunFacts

/-!
# What the ledger promises

Each theorem says what it guarantees and why that matters. The steps the
proofs rest on are in the `*Facts.lean` files beside this one.
-/

namespace Savu

open Ledger

/-! ## 1. Conservation -/

/-- After any sequence of operations, reservations plus the shared account plus
debt never exceed the capacity.

Why it matters: the ledger never promises memory it does not have. Debt that
cannot fit becomes overrun, which stays visible instead of breaking this bound. -/
theorem conservation (l : Ledger) (ops : List Op)
    (hwf : l.WellFormed) (hin : l.total ≤ l.capacity) :
    (run l ops).total ≤ (run l ops).capacity := by
  induction ops generalizing l with
  | nil => exact hin
  | cons op ops ih =>
    rw [run_cons]
    exact ih (step l op) (step_wellFormed l op hwf) (step_within l op hwf hin)

/-! ## 2. Protection -/

/-- Only a Protected consumer's own release lowers its reservation. Debt
growth, reclaim and other consumers' reserves never do.

Why it matters: a protected budget is a promise that holds under pressure. -/
theorem protection (l : Ledger) (ops : List Op) (c : ConsumerId)
    (hwf : l.WellFormed) (hp : l.kindOf c = some .Protected)
    (hno : ∀ n, Op.release c n ∉ ops) :
    l.reservationOf c ≤ (run l ops).reservationOf c := by
  induction ops generalizing l with
  | nil => exact Nat.le_refl _
  | cons op ops ih =>
    rw [run_cons]
    have hop : ∀ n, op ≠ .release c n := fun n e => hno n (by rw [← e]; exact List.mem_cons_self)
    have h1 := step_protected l op hp hop
    have h2 := ih (step l op) (step_wellFormed l op hwf) (by rw [step_kindOf]; exact hp)
      (fun n hn => hno n (List.mem_cons_of_mem _ hn))
    omega

/-! ## 3. Revocation order -/

/-- Reclaim never cuts a Protected consumer.

Why it matters: this is the half of the cut order that protection rests on. -/
theorem reclaim_spares_protected (l : Ledger) (x : Nat) (c : ConsumerId)
    (hp : l.kindOf c = some .Protected) :
    (l.reclaim x).reservationOf c = l.reservationOf c := by
  exact reclaim_protected l x c hp

/-- Reclaim never cuts a consumer while an Elastic consumer of lower priority
still holds memory.

Why it matters: who loses memory first is fixed in advance, not decided by
timing or by who asked last. -/
theorem reclaim_order (l : Ledger) (x : Nat) (c d : Consumer)
    (hwf : l.WellFormed) (hc : c ∈ l.consumers) (hd : d ∈ l.consumers)
    (hE : d.kind = .Elastic) (hlt : d.priority < c.priority)
    (hcut : (l.reclaim x).reservationOf c.id < c.reservation) :
    (l.reclaim x).reservationOf d.id = 0 := by
  have hn := hwf.1
  rw [reclaim_reservationOf_mem l x hn hc] at hcut
  rw [reclaim_reservationOf_mem l x hn hd]
  have hcpos : 0 < l.cut x c := by omega
  have hcE : c.kind = .Elastic := by
    by_cases h : c.kind = .Elastic
    · exact h
    · rw [cut_not_elastic l x c h] at hcpos; omega
  have hc_ahead : l.ahead c < x := by
    simp only [cut, hcE, ↓reduceIte] at hcpos
    omega
  have hdc : cutsBefore d c = true := by rw [cutsBefore_iff]; exact Or.inl hlt
  -- Everything ahead of d, and d itself, is ahead of c.
  have hle : l.ahead d + d.reservation ≤ l.ahead c := by
    let p : Consumer → Bool := fun v => v.kind == .Elastic && cutsBefore v d
    let q : Consumer → Bool := fun v => v.kind == .Elastic && cutsBefore v c
    have hsplit := sum_split (l.consumers.filter q) p (·.reservation)
    have h1 : ((l.consumers.filter p).map (·.reservation)).sum
        ≤ (((l.consumers.filter q).filter p).map (·.reservation)).sum := by
      rw [List.filter_filter]
      apply sum_filter_mono
      intro v _ hv
      simp only [p, Bool.and_eq_true, beq_iff_eq] at hv
      simp [p, q, hv.1, hv.2, cutsBefore_trans hv.2 hdc]
    have h2 : d.reservation
        ≤ (((l.consumers.filter q).filter fun v => !p v).map (·.reservation)).sum := by
      apply le_sum_of_mem
      simp [p, q, hd, hE, hdc, cutsBefore_irrefl]
    show ((l.consumers.filter p).map (·.reservation)).sum + d.reservation
      ≤ ((l.consumers.filter q).map (·.reservation)).sum
    omega
  -- So d is cut in full.
  simp only [cut, hE, ↓reduceIte]
  omega

/-- Reclaim frees exactly what was asked for, or all Elastic memory if that is
less.

Why it matters: reclaim never cuts more than it needs to. -/
theorem reclaim_exact (l : Ledger) (x : Nat) (hwf : l.WellFormed) :
    l.reserved - (l.reclaim x).reserved = min x l.elastic := by
  have := reclaim_reserved l x hwf.1
  omega

/-! ## 4. Floors -/

/-- If all floors plus the shared account plus debt fit under the capacity, a
Protected consumer that stays within its floor always gets what it asks for,
cutting Elastic memory if it has to.

Why it matters: a floor is a promise that can be kept, not a hope. -/
theorem floor_available (l : Ledger) (c : Consumer) (n : Nat)
    (hwf : l.WellFormed) (hin : l.total ≤ l.capacity)
    (hc : c ∈ l.consumers) (hp : c.kind = .Protected)
    (hn : c.reservation + n ≤ c.floor)
    (hfit : l.floors + l.shared + l.debt ≤ l.capacity) :
    (step l (.reserve c.id n)).reservationOf c.id = c.reservation + n := by
  have hnd := hwf.1
  have hx : l.consumer? c.id = some c := consumer?_of_mem hnd hc
  have hroom : n ≤ (l.makeRoom n).room := by
    rcases makeRoom_room l n hnd hin with h | ⟨-, h⟩
    · exact h
    · rw [h]
      have := floors_bound l hwf hc hp hn
      simp only [room, total] at *
      omega
  have hexec : exec l (.reserve c.id n)
      = .ok ((l.makeRoom n).setReservation c.id (c.reservation + n)) := by
    simp only [exec, hx, hp, show ¬c.floor < c.reservation + n by omega, hroom, ↓reduceIte]
  rw [step_of_ok hexec, absorb_reservationOf]
  apply setReservation_self
  rw [makeRoom_find_isSome, hx]
  rfl

/-! ## 5. Shared counted once -/

/-- A consumer joining a buffer leaves the shared account unchanged.

Why it matters: a buffer held by three consumers is one buffer, not three. -/
theorem share_join_keeps_shared (l : Ledger) (b : Buffer) (c : ConsumerId)
    (hwf : l.WellFormed) (hb : b ∈ l.buffers) (hc : (l.consumer? c).isSome)
    (hnew : c ∉ b.holders) :
    (step l (.share b.id c b.size)).shared = l.shared := by
  obtain ⟨x, hx⟩ := Option.isSome_iff_exists.mp hc
  have hbuf : l.buffer? b.id = some b := buffer?_of_mem hwf.2.1 hb
  have hexec : exec l (.share b.id c b.size) = .ok { l with buffers := l.buffers.map fun y =>
      if y.id = b.id then { y with holders := y.holders ++ [c] } else y } := by
    simp [exec, hx, hbuf, hnew]
  rw [step_of_ok hexec, absorb_shared]
  exact shared_map_holders l.buffers (fun y => y.holders ++ [c]) b.id

/-- A holder leaving while others remain leaves the shared account unchanged. -/
theorem unshare_keeps_shared (l : Ledger) (b : Buffer) (c : ConsumerId)
    (hwf : l.WellFormed) (hb : b ∈ l.buffers) (hc : c ∈ b.holders)
    (hmore : b.holders ≠ [c]) :
    (step l (.unshare b.id c)).shared = l.shared := by
  have hbuf : l.buffer? b.id = some b := buffer?_of_mem hwf.2.1 hb
  have hexec : exec l (.unshare b.id c) = .ok { l with buffers := l.buffers.map fun y =>
      if y.id = b.id then { y with holders := y.holders.erase c } else y } := by
    simp [exec, hbuf, hc, hmore]
  rw [step_of_ok hexec, absorb_shared]
  exact shared_map_holders l.buffers (fun y => y.holders.erase c) b.id

/-- The last holder leaving frees the buffer's size, once. -/
theorem unshare_last_frees_once (l : Ledger) (b : Buffer) (c : ConsumerId)
    (hwf : l.WellFormed) (hb : b ∈ l.buffers) (hlast : b.holders = [c]) :
    (step l (.unshare b.id c)).shared + b.size = l.shared := by
  have hbuf : l.buffer? b.id = some b := buffer?_of_mem hwf.2.1 hb
  have hexec : exec l (.unshare b.id c)
      = .ok { l with buffers := l.buffers.filter (·.id != b.id) } := by
    simp [exec, hbuf, hlast]
  rw [step_of_ok hexec, absorb_shared]
  exact sum_filter_key Buffer.id hwf.2.1 hb (·.size)

/-! ## 6. The alarm -/

/-- Every operation keeps a valid ledger valid.

Why it matters: the shared test vectors start from any valid ledger, not only a
fresh one, and this covers them. -/
theorem step_valid (l : Ledger) (op : Op) (hv : l.Valid) : (step l op).Valid := by
  exact step_valid_of_valid l op hv

/-- Overrun only appears when nothing is left to cut: no free room and no
Elastic memory.

Why it matters: overrun is the alarm, and it rings only when the ledger has
already done all it can. Everything still held then belongs to Protected
consumers, shared buffers or debt. The next thing that can happen is the
kernel's out-of-memory kill. -/
theorem overrun_means_exhausted (l : Ledger) (hr : Reachable l) (ho : 0 < l.overrun) :
    l.room = 0 ∧ l.elastic = 0 := by
  exact (reachable_valid hr).2.2 ho

/-- Debt plus overrun, the kernel's unclaimed charge, changes only through
`grow_debt` and `shrink_debt`.

Why it matters: a charge the ledger cannot place is kept, never dropped. -/
theorem charge_kept (l : Ledger) (op : Op)
    (hop : ∀ n, op ≠ .grow_debt n ∧ op ≠ .shrink_debt n) :
    (step l op).debt + (step l op).overrun = l.debt + l.overrun := by
  rcases step_cases l op with h | ⟨l', he, h⟩
  · rw [h]
  · rw [h]
    obtain ⟨hd, ho⟩ := exec_charge he hop
    obtain ⟨-, -, -, hd', ho'⟩ := absorb_fields l'
    rw [hd', ho']
    omega

/-- `grow_debt n` adds exactly `n` to the unclaimed charge, whether it fits or
not. -/
theorem grow_debt_charges_exactly (l : Ledger) (n : Nat) :
    (step l (.grow_debt n)).debt + (step l (.grow_debt n)).overrun
      = l.debt + l.overrun + n := by
  rw [step_of_ok (exec_grow_debt l n)]
  obtain ⟨-, -, hd, ho⟩ := makeRoom_fields l n
  simp only [absorb]
  omega

/-! ## 7. Settlement -/

/-- The global counter plus every thread's own counter equals the true total.

Why it matters: no byte is lost or counted twice on its way to the global
counter. -/
theorem settle_exact (T n : Nat) (evs : List Event) (h : ∀ e ∈ evs, e.thread < n) :
    ((Settle.init T n).run evs).global + ((Settle.init T n).run evs).locals.sum
      = added evs := by
  have h0 := Settle.run_exact (Settle.init T n) evs (by simpa [Settle.init] using h)
  simpa [Settle.init, sum_replicate_zero] using h0

/-- The part not yet flushed is at most the threshold times the number of
threads.

Why it matters: a snapshot reads only the global counter, and this bounds how
far behind the truth it can be. -/
theorem settle_bound (T n : Nat) (evs : List Event) :
    ((Settle.init T n).run evs).locals.sum ≤ T * n := by
  obtain ⟨hb, hl, ht⟩ := Settle.run_bounded (Settle.init T n) evs (by
    intro x hx
    simp [Settle.init, List.mem_replicate] at hx
    omega)
  have h0 := sum_le_mul _ _ hb
  rw [hl, ht] at h0
  simpa [Settle.init] using h0

end Savu
