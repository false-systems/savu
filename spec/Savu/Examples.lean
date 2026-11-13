import Savu.Ledger
import Savu.Settle

/-!
# Small worked examples

Each `#guard` is checked when the project builds. They show that the
definitions do what the theorems talk about. The shared test vectors cover far
more cases.
-/

namespace Savu

private def p (id reservation floor : Nat) (priority : Nat := 0) : Consumer :=
  ⟨id, .Protected, reservation, priority, floor⟩

private def e (id reservation priority : Nat) : Consumer :=
  ⟨id, .Elastic, reservation, priority, 0⟩

/-- The reason an operation is refused, if it is. -/
private def refused : Except Refusal Ledger → Option Refusal
  | .error r => some r
  | .ok _ => none

private def ledger (capacity : Nat) (cs : List Consumer) : Ledger :=
  ⟨capacity, cs, [], 0, 0⟩

-- Debt larger than all Elastic memory: Protected keeps its 400, Elastic is cut
-- to 0, and what does not fit is overrun.
#guard step (ledger 1000 [p 1 400 400, e 2 500 5]) (.grow_debt 900)
  == ⟨1000, [p 1 400 400, e 2 0 5], [], 600, 300⟩

-- Reclaim cuts the lowest priority first, and the last one cut only partly.
#guard (ledger 1000 [e 1 100 7, e 2 100 3, e 3 100 5]).reclaim 150
  == ledger 1000 [e 1 100 7, e 2 0 3, e 3 50 5]

-- Equal priority: the lower id is cut first.
#guard (ledger 1000 [e 2 100 4, e 1 100 4]).reclaim 120
  == ledger 1000 [e 2 80 4, e 1 0 4]

-- A Protected reserve within its floor cuts Elastic memory to fit.
#guard step (ledger 100 [p 1 0 60, e 2 90 1]) (.reserve 1 60)
  == ledger 100 [p 1 60 60, e 2 40 1]

-- A Protected reserve above its floor is refused.
#guard refused (exec (ledger 1000 [p 1 50 50]) (.reserve 1 1)) == some .above_floor

-- An Elastic reserve never cuts anyone.
#guard refused (exec (ledger 100 [e 1 90 1, e 2 0 9]) (.reserve 2 20)) == some .over_capacity

-- A buffer held by three consumers counts its size once.
#guard (run (ledger 1000 [e 1 0 1, e 2 0 1, e 3 0 1])
  [.share 7 1 64, .share 7 2 64, .share 7 3 64]).shared == 64

-- Settlement: thread 0 flushes when it reaches the threshold; thread 1 holds.
#guard (Settle.init 10 2).run [.add 0 6, .add 1 3, .add 0 4]
  == ⟨10, 10, [0, 3]⟩

end Savu
