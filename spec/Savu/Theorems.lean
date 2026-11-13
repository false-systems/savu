import Savu.Ledger
import Savu.Settle
import Savu.SettleFacts

/-!
# What the ledger promises

Each theorem says what it guarantees and why that matters. Proofs come in a
later step; until then each one ends in `sorry`.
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
  sorry

/-! ## 2. Protection -/

/-- Only a Protected consumer's own release lowers its reservation. Debt
growth, reclaim and other consumers' reserves never do.

Why it matters: a protected budget is a promise that holds under pressure. -/
theorem protection (l : Ledger) (ops : List Op) (c : ConsumerId)
    (hwf : l.WellFormed) (hp : l.kindOf c = some .Protected)
    (hno : ∀ n, Op.release c n ∉ ops) :
    l.reservationOf c ≤ (run l ops).reservationOf c := by
  sorry

/-! ## 3. Revocation order -/

/-- Reclaim never cuts a Protected consumer.

Why it matters: this is the half of the cut order that protection rests on. -/
theorem reclaim_spares_protected (l : Ledger) (x : Nat) (c : ConsumerId)
    (hwf : l.WellFormed) (hp : l.kindOf c = some .Protected) :
    (l.reclaim x).reservationOf c = l.reservationOf c := by
  sorry

/-- Reclaim never cuts a consumer while an Elastic consumer of lower priority
still holds memory.

Why it matters: who loses memory first is fixed in advance, not decided by
timing or by who asked last. -/
theorem reclaim_order (l : Ledger) (x : Nat) (c d : Consumer)
    (hwf : l.WellFormed) (hc : c ∈ l.consumers) (hd : d ∈ l.consumers)
    (hE : d.kind = .Elastic) (hlt : d.priority < c.priority)
    (hcut : (l.reclaim x).reservationOf c.id < c.reservation) :
    (l.reclaim x).reservationOf d.id = 0 := by
  sorry

/-- Reclaim frees exactly what was asked for, or all Elastic memory if that is
less.

Why it matters: reclaim never cuts more than it needs to. -/
theorem reclaim_exact (l : Ledger) (x : Nat) (hwf : l.WellFormed) :
    l.reserved - (l.reclaim x).reserved = min x l.elastic := by
  sorry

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
  sorry

/-! ## 5. Shared counted once -/

/-- A consumer joining a buffer leaves the shared account unchanged.

Why it matters: a buffer held by three consumers is one buffer, not three. -/
theorem share_join_keeps_shared (l : Ledger) (b : Buffer) (c : ConsumerId)
    (hwf : l.WellFormed) (hb : b ∈ l.buffers) (hc : (l.consumer? c).isSome)
    (hnew : c ∉ b.holders) :
    (step l (.share b.id c b.size)).shared = l.shared := by
  sorry

/-- A holder leaving while others remain leaves the shared account unchanged. -/
theorem unshare_keeps_shared (l : Ledger) (b : Buffer) (c : ConsumerId)
    (hwf : l.WellFormed) (hb : b ∈ l.buffers) (hc : c ∈ b.holders)
    (hmore : b.holders ≠ [c]) :
    (step l (.unshare b.id c)).shared = l.shared := by
  sorry

/-- The last holder leaving frees the buffer's size, once. -/
theorem unshare_last_frees_once (l : Ledger) (b : Buffer) (c : ConsumerId)
    (hwf : l.WellFormed) (hb : b ∈ l.buffers) (hlast : b.holders = [c]) :
    (step l (.unshare b.id c)).shared + b.size = l.shared := by
  sorry

/-! ## 6. The alarm -/

/-- Every operation keeps a valid ledger valid.

Why it matters: the shared test vectors start from any valid ledger, not only a
fresh one, and this covers them. -/
theorem step_valid (l : Ledger) (op : Op) (hv : l.Valid) : (step l op).Valid := by
  sorry

/-- Overrun only appears when nothing is left to cut: no free room and no
Elastic memory.

Why it matters: overrun is the alarm, and it rings only when the ledger has
already done all it can. Everything still held then belongs to Protected
consumers, shared buffers or debt. The next thing that can happen is the
kernel's out-of-memory kill. -/
theorem overrun_means_exhausted (l : Ledger) (hr : Reachable l) (ho : 0 < l.overrun) :
    l.room = 0 ∧ l.elastic = 0 := by
  sorry

/-- Debt plus overrun, the kernel's unclaimed charge, changes only through
`grow_debt` and `shrink_debt`.

Why it matters: a charge the ledger cannot place is kept, never dropped. -/
theorem charge_kept (l : Ledger) (op : Op)
    (hop : ∀ n, op ≠ .grow_debt n ∧ op ≠ .shrink_debt n) :
    (step l op).debt + (step l op).overrun = l.debt + l.overrun := by
  sorry

/-- `grow_debt n` adds exactly `n` to the unclaimed charge, whether it fits or
not. -/
theorem grow_debt_charges_exactly (l : Ledger) (n : Nat) :
    (step l (.grow_debt n)).debt + (step l (.grow_debt n)).overrun
      = l.debt + l.overrun + n := by
  sorry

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
