/-!
# Settling per-thread counters

The counting allocator keeps a small counter per thread and adds it to one
global counter once it reaches a threshold. That keeps allocation cheap. The
price: the global counter lags behind the truth. This model says by how much.

The Rust crate (`crates/savu/src/settle.rs`) implements the same step, and the
allocator calls it.
-/

namespace Savu

/-- One thread's counter after it records `bytes`: the amount it still holds,
and the amount it flushes to the global counter. -/
def addLocal (threshold held bytes : Nat) : Nat × Nat :=
  if threshold ≤ held + bytes then (0, held + bytes) else (held + bytes, 0)

structure Settle where
  threshold : Nat
  global : Nat
  /-- One counter per thread. -/
  locals : List Nat
  deriving DecidableEq, Repr

inductive Event where
  /-- A thread records `bytes`. -/
  | add (thread : Nat) (bytes : Nat)
  /-- A thread ends and flushes what it holds. -/
  | exit (thread : Nat)
  deriving DecidableEq, Repr

def Event.thread : Event → Nat
  | .add t _ => t
  | .exit t => t

namespace Settle

def init (threshold threads : Nat) : Settle :=
  ⟨threshold, 0, List.replicate threads 0⟩

/-- An event for a thread outside the counters changes nothing. -/
def apply (s : Settle) : Event → Settle
  | .add t n =>
    if h : t < s.locals.length then
      let r := addLocal s.threshold s.locals[t] n
      { s with locals := s.locals.set t r.1, global := s.global + r.2 }
    else s
  | .exit t =>
    if h : t < s.locals.length then
      { s with locals := s.locals.set t 0, global := s.global + s.locals[t] }
    else s

def run (s : Settle) (evs : List Event) : Settle := evs.foldl apply s

end Settle

/-- The true total: every byte any thread recorded. -/
def added : List Event → Nat
  | [] => 0
  | .add _ n :: evs => n + added evs
  | .exit _ :: evs => added evs

end Savu
