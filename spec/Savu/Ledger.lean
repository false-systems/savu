/-!
# The ledger of memory promises

Everything is a natural number of bytes. A ledger has a capacity, a fixed set of
consumers, buffers held jointly by several consumers (the shared account), and
debt: bytes the kernel charges that no consumer claimed. Debt that does not fit
under the capacity is kept as overrun. Overrun is the alarm.

The Rust crate (`crates/savu/src/ledger.rs`) implements these same rules. Names
match, with Lean's camelCase written as snake_case in Rust. Operation names are
snake_case on both sides because the shared test vectors use them.
-/

namespace Savu

/-- How a consumer's reservation is treated when memory runs short. -/
inductive Class where
  /-- Holds up to its floor, and only its own release lowers what it holds. -/
  | Protected
  /-- May be cut by reclaim. -/
  | Elastic
  deriving DecidableEq, Repr

abbrev ConsumerId := Nat
abbrev BufferId := Nat

structure Consumer where
  id : ConsumerId
  /-- The consumer's class. Named `kind` because `class` is a Lean keyword. -/
  kind : Class
  reservation : Nat
  /-- Lower priority is cut first. -/
  priority : Nat
  /-- The budget promised to a Protected consumer. Its reservation never goes
  above it. Always 0 for an Elastic consumer. -/
  floor : Nat
  deriving DecidableEq, Repr

/-- A buffer held jointly by several consumers. Its size counts once. -/
structure Buffer where
  id : BufferId
  size : Nat
  holders : List ConsumerId
  deriving DecidableEq, Repr

structure Ledger where
  capacity : Nat
  /-- A fixed set: no operation adds or removes a consumer. -/
  consumers : List Consumer
  /-- The shared account. -/
  buffers : List Buffer
  /-- Bytes the kernel charges that no consumer claimed. -/
  debt : Nat
  /-- Debt that did not fit under the capacity. -/
  overrun : Nat
  deriving DecidableEq, Repr

namespace Ledger

def reserved (l : Ledger) : Nat := (l.consumers.map (·.reservation)).sum

def shared (l : Ledger) : Nat := (l.buffers.map (·.size)).sum

/-- What reclaim could still cut. -/
def elastic (l : Ledger) : Nat :=
  ((l.consumers.filter (·.kind == .Elastic)).map (·.reservation)).sum

def floors (l : Ledger) : Nat := (l.consumers.map (·.floor)).sum

def total (l : Ledger) : Nat := l.reserved + l.shared + l.debt

def room (l : Ledger) : Nat := l.capacity - l.total

def consumer? (l : Ledger) (c : ConsumerId) : Option Consumer :=
  l.consumers.find? (·.id == c)

def buffer? (l : Ledger) (b : BufferId) : Option Buffer :=
  l.buffers.find? (·.id == b)

/-- 0 for an unknown consumer. -/
def reservationOf (l : Ledger) (c : ConsumerId) : Nat :=
  ((l.consumer? c).map (·.reservation)).getD 0

def kindOf (l : Ledger) (c : ConsumerId) : Option Class :=
  (l.consumer? c).map (·.kind)

/-- Ids are unique, floors fit their class, and each buffer has at least one
holder, lists each holder once, and only names known consumers. -/
def WellFormed (l : Ledger) : Prop :=
  (l.consumers.map (·.id)).Nodup ∧
  (l.buffers.map (·.id)).Nodup ∧
  (∀ c ∈ l.consumers,
    (c.kind = .Elastic → c.floor = 0) ∧ (c.kind = .Protected → c.reservation ≤ c.floor)) ∧
  (∀ b ∈ l.buffers,
    b.holders ≠ [] ∧ b.holders.Nodup ∧ ∀ h ∈ b.holders, (l.consumer? h).isSome)

instance (l : Ledger) : Decidable l.WellFormed := by
  unfold WellFormed; infer_instance

/-- Every state an operation can reach from a valid start is valid. The theorem
`step_valid` says so. -/
def Valid (l : Ledger) : Prop :=
  l.WellFormed ∧ l.total ≤ l.capacity ∧ (0 < l.overrun → l.room = 0 ∧ l.elastic = 0)

instance (l : Ledger) : Decidable l.Valid := by
  unfold Valid; infer_instance

def setReservation (l : Ledger) (c : ConsumerId) (r : Nat) : Ledger :=
  { l with consumers := l.consumers.map fun x =>
      if x.id = c then { x with reservation := r } else x }

/-! ## Cut order

This is where the order of who gets cut first is decided. Change it here, and
the theorems in `Savu/Theorems.lean` say whether the promises still hold. -/

/-- `a` is cut before `b`: lower priority first, ties broken by lower id. -/
def cutsBefore (a b : Consumer) : Bool :=
  a.priority < b.priority || (a.priority == b.priority && a.id < b.id)

/-- Elastic bytes that reclaim takes before it reaches `c`. -/
def ahead (l : Ledger) (c : Consumer) : Nat :=
  ((l.consumers.filter fun v => v.kind == .Elastic && cutsBefore v c).map
    (·.reservation)).sum

/-- Bytes that reclaim takes from `c` when asked to free `bytes`. -/
def cut (l : Ledger) (bytes : Nat) (c : Consumer) : Nat :=
  if c.kind = .Elastic then min c.reservation (bytes - l.ahead c) else 0

/-- Free `bytes` by cutting Elastic consumers in cut order. The last one cut may
lose only part of its reservation. Frees less when Elastic memory runs out. -/
def reclaim (l : Ledger) (bytes : Nat) : Ledger :=
  { l with consumers := l.consumers.map fun c =>
      { c with reservation := c.reservation - l.cut bytes c } }

/-- Reclaim what is needed so that `bytes` fit, if they do not already. -/
def makeRoom (l : Ledger) (bytes : Nat) : Ledger :=
  if bytes ≤ l.room then l else l.reclaim (bytes - l.room)

/-- Move as much overrun into debt as the free room allows. -/
def absorb (l : Ledger) : Ledger :=
  let moved := min l.overrun l.room
  { l with debt := l.debt + moved, overrun := l.overrun - moved }

/-- A ledger before any operation: nothing reserved, shared or owed. -/
def fresh (capacity : Nat) (consumers : List Consumer) : Ledger :=
  { capacity
    consumers := consumers.map ({ · with reservation := 0 })
    buffers := []
    debt := 0
    overrun := 0 }

end Ledger

inductive Op where
  | reserve (consumer : ConsumerId) (bytes : Nat)
  | release (consumer : ConsumerId) (bytes : Nat)
  | share (buffer : BufferId) (consumer : ConsumerId) (size : Nat)
  | unshare (buffer : BufferId) (consumer : ConsumerId)
  | grow_debt (bytes : Nat)
  | shrink_debt (bytes : Nat)
  | reclaim (bytes : Nat)
  deriving DecidableEq, Repr

inductive Refusal where
  | unknown_consumer
  | over_capacity
  | above_floor
  | release_exceeds_reservation
  | unknown_buffer
  | size_mismatch
  | already_holder
  | not_holder
  | shrink_exceeds_debt
  deriving DecidableEq, Repr

/-- One operation, or the reason it is refused. -/
def exec (l : Ledger) : Op → Except Refusal Ledger
  | .reserve c n =>
    match l.consumer? c with
    | none => .error .unknown_consumer
    | some x =>
      match x.kind with
      | .Elastic =>
        if n ≤ l.room then .ok (l.setReservation c (x.reservation + n))
        else .error .over_capacity
      | .Protected =>
        if x.floor < x.reservation + n then .error .above_floor
        else
          let l' := l.makeRoom n
          if n ≤ l'.room then .ok (l'.setReservation c (x.reservation + n))
          else .error .over_capacity
  | .release c n =>
    match l.consumer? c with
    | none => .error .unknown_consumer
    | some x =>
      if n ≤ x.reservation then .ok (l.setReservation c (x.reservation - n))
      else .error .release_exceeds_reservation
  | .share b c s =>
    match l.consumer? c with
    | none => .error .unknown_consumer
    | some _ =>
      match l.buffer? b with
      | some buf =>
        if buf.size ≠ s then .error .size_mismatch
        else if c ∈ buf.holders then .error .already_holder
        else .ok { l with buffers := l.buffers.map fun y =>
          if y.id = b then { y with holders := y.holders ++ [c] } else y }
      | none =>
        if s ≤ l.room then .ok { l with buffers := l.buffers ++ [⟨b, s, [c]⟩] }
        else .error .over_capacity
  | .unshare b c =>
    match l.buffer? b with
    | none => .error .unknown_buffer
    | some buf =>
      if c ∉ buf.holders then .error .not_holder
      else if buf.holders = [c] then .ok { l with buffers := l.buffers.filter (·.id != b) }
      else .ok { l with buffers := l.buffers.map fun y =>
        if y.id = b then { y with holders := y.holders.erase c } else y }
  | .grow_debt n =>
    let l' := l.makeRoom n
    let fits := min n l'.room
    .ok { l' with debt := l'.debt + fits, overrun := l'.overrun + (n - fits) }
  | .shrink_debt n =>
    if l.debt + l.overrun < n then .error .shrink_exceeds_debt
    else
      let fromOverrun := min n l.overrun
      .ok { l with overrun := l.overrun - fromOverrun, debt := l.debt - (n - fromOverrun) }
  | .reclaim x => .ok (l.reclaim x)

/-- Apply one operation. A refused operation changes nothing. -/
def step (l : Ledger) (op : Op) : Ledger :=
  match exec l op with
  | .ok l' => l'.absorb
  | .error _ => l

def run (l : Ledger) (ops : List Op) : Ledger := ops.foldl step l

/-- The states a ledger can reach: a fresh ledger, then any operations. -/
inductive Reachable : Ledger → Prop
  | fresh (capacity : Nat) (consumers : List Consumer) :
      (Ledger.fresh capacity consumers).WellFormed →
      Reachable (Ledger.fresh capacity consumers)
  | after {l : Ledger} (op : Op) : Reachable l → Reachable (step l op)

end Savu
