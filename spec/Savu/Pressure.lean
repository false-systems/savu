/-!
# Cooperative physical-growth admission

This model describes observations and promise accounting, not actual resident
memory. `owned` and `flight` are ghost totals of valid live owners and provisional
grants. Parent pool calls occur between begin and commit/rollback, and may
interleave with other callers. A parent shrink may similarly precede release.
Individual Rust ownership, the OS reader, mutex linearization and parent pool
behavior are not proved here. Natural-number arithmetic is related to bounded
Rust arithmetic only by the explicitly stated representability results.
-/
namespace Savu.Pressure

def maxU64 : Nat := 18446744073709551615
def maxU128 : Nat := 340282366920938463463374607431768211455

structure Limit where
  current : Nat
  maximum : Nat
  deriving Repr, BEq

structure Observation where
  limits : List Limit
  complete : Bool := true
  future : Bool := false
  age : Nat := 0
  deriving Repr, BEq

structure Policy where
  allowance : Nat
  maxAge : Nat
  deriving Repr, BEq

def room (limits : List Limit) : Nat :=
  limits.foldr (fun l rest => min (l.maximum - l.current) rest) maxU64

structure State where
  pending : Nat := 0
  owned : Nat := 0
  flight : Nat := 0
  poisoned : Bool := false
  deriving Repr, BEq

def State.Valid (s : State) : Prop := s.pending = s.owned + s.flight

inductive Result where
  | ok | invalidPolicy | poisoned | unavailable | future | stale | pressure | invalidRelease
  deriving Repr, BEq, DecidableEq

def decide (p : Policy) (s : State) (o : Observation) (n : Nat) : Result :=
  if p.allowance = 0 ∨ p.maxAge = 0 then .invalidPolicy
  else if s.poisoned then .poisoned
  else if !o.complete ∨ o.limits = [] then .unavailable
  else if o.future then .future
  else if p.maxAge < o.age then .stale
  else if n ≤ room o.limits - p.allowance - s.pending then .ok
  else .pressure

inductive Op where
  | begin (observation : Observation) (bytes : Nat)
  | force (bytes : Nat)
  | commit (bytes : Nat)
  | rollback (bytes : Nat)
  | release (bytes : Nat)
  | poison
  deriving Repr

/-- Successful begin owns a provisional grant even while a parent call blocks.
`force` models the infallible bypass, not a safety-checked admission. Release
preconditions describe valid caller ownership; Rust does not expose these model
errors as a checked ownership API. -/
def exec (p : Policy) (s : State) : Op → Result × State
  | .begin o n =>
    let result := decide p s o n
    if result = .ok then
      (.ok, { s with pending := s.pending + n, flight := s.flight + n })
    else (result, s)
  | .force n => (.ok, { s with pending := s.pending + n, flight := s.flight + n })
  | .commit n =>
    if n ≤ s.flight then (.ok, { s with owned := s.owned + n, flight := s.flight - n })
    else (.invalidRelease, s)
  | .rollback n =>
    if n ≤ s.flight then (.ok, { s with pending := s.pending - n, flight := s.flight - n })
    else (.invalidRelease, s)
  | .release n =>
    if n ≤ s.owned then (.ok, { s with pending := s.pending - n, owned := s.owned - n })
    else (.invalidRelease, s)
  | .poison => (.ok, { s with poisoned := true })

def run (p : Policy) (s : State) (ops : List Op) : State :=
  ops.foldl (fun state op => (exec p state op).2) s

end Savu.Pressure
