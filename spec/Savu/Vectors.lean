import Lean.Data.Json
import Savu.Ledger
import Savu.Settle

/-!
# Replaying the shared test vectors

The files in `vectors/` describe scenarios: a starting ledger, operations, and
the expected result of each operation and the expected end state. The Rust test
`crates/savu/tests/vectors.rs` replays the same files. Both must agree with
every expected value.
-/

namespace Savu.Vectors

open Lean (Json)

def field (j : Json) (k : String) : Except String Json :=
  match j.getObjVal? k with
  | .ok v => .ok v
  | .error _ => .error s!"missing field \"{k}\""

def nat (j : Json) (k : String) : Except String Nat := do
  match (← field j k).getNat? with
  | .ok n => return n
  | .error _ => throw s!"field \"{k}\" is not a natural number"

def str (j : Json) (k : String) : Except String String := do
  match (← field j k).getStr? with
  | .ok s => return s
  | .error _ => throw s!"field \"{k}\" is not a string"

def arr (j : Json) (k : String) : Except String (Array Json) := do
  match (← field j k).getArr? with
  | .ok a => return a
  | .error _ => throw s!"field \"{k}\" is not an array"

def decodeClass : String → Except String Class
  | "Protected" => .ok .Protected
  | "Elastic" => .ok .Elastic
  | s => .error s!"unknown kind \"{s}\""

def decodeConsumer (j : Json) : Except String Consumer := do
  return ⟨← nat j "id", ← decodeClass (← str j "kind"), ← nat j "reservation",
    ← nat j "priority", ← nat j "floor"⟩

def decodeBuffer (j : Json) : Except String Buffer := do
  let holders ← (← arr j "holders").toList.mapM fun h =>
    match h.getNat? with
    | .ok n => .ok n
    | .error _ => .error "a holder is not a natural number"
  return ⟨← nat j "id", ← nat j "size", holders⟩

def decodeLedger (j : Json) : Except String Ledger := do
  return ⟨← nat j "capacity", ← (← arr j "consumers").toList.mapM decodeConsumer,
    ← (← arr j "buffers").toList.mapM decodeBuffer, ← nat j "debt", ← nat j "overrun"⟩

def decodeOp (j : Json) : Except String Op := do
  match ← str j "op" with
  | "reserve" => return .reserve (← nat j "consumer") (← nat j "bytes")
  | "release" => return .release (← nat j "consumer") (← nat j "bytes")
  | "share" => return .share (← nat j "buffer") (← nat j "consumer") (← nat j "size")
  | "unshare" => return .unshare (← nat j "buffer") (← nat j "consumer")
  | "grow_debt" => return .grow_debt (← nat j "bytes")
  | "shrink_debt" => return .shrink_debt (← nat j "bytes")
  | "reclaim" => return .reclaim (← nat j "bytes")
  | s => throw s!"unknown op \"{s}\""

def decodeEvent (j : Json) : Except String Event := do
  match ← str j "event" with
  | "add" => return .add (← nat j "thread") (← nat j "bytes")
  | "exit" => return .exit (← nat j "thread")
  | s => throw s!"unknown event \"{s}\""

def Refusal.name : Refusal → String
  | .unknown_consumer => "unknown_consumer"
  | .over_capacity => "over_capacity"
  | .above_floor => "above_floor"
  | .release_exceeds_reservation => "release_exceeds_reservation"
  | .unknown_buffer => "unknown_buffer"
  | .size_mismatch => "size_mismatch"
  | .already_holder => "already_holder"
  | .not_holder => "not_holder"
  | .shrink_exceeds_debt => "shrink_exceeds_debt"

def outcome (l : Ledger) (op : Op) : String :=
  match exec l op with
  | .ok _ => "ok"
  | .error r => Refusal.name r

/-- Replay one ledger scenario. `none` means it matched. -/
def checkLedger (j : Json) : Except String (Option String) := do
  let start ← decodeLedger (← field j "start")
  if !decide start.Valid then
    return some "the start ledger is not valid"
  let ops ← (← arr j "ops").toList.mapM decodeOp
  let expect ← field j "expect"
  let results ← (← arr expect "results").toList.mapM fun r =>
    match r.getStr? with
    | .ok s => .ok s
    | .error _ => .error "a result is not a string"
  let finish ← decodeLedger (← field expect "end")
  let (got, l) := ops.foldl (fun (acc : List String × Ledger) op =>
    (acc.1 ++ [outcome acc.2 op], step acc.2 op)) ([], start)
  if got != results then
    return some s!"results {got} but expected {results}"
  if l != finish then
    return some s!"end state {repr l} but expected {repr finish}"
  return none

/-- Replay one settlement scenario. `none` means it matched. -/
def checkSettle (j : Json) : Except String (Option String) := do
  let events ← (← arr j "events").toList.mapM decodeEvent
  let s := (Settle.init (← nat j "threshold") (← nat j "threads")).run events
  let expect ← field j "expect"
  let global ← nat expect "global"
  let locals ← (← arr expect "locals").toList.mapM fun n =>
    match n.getNat? with
    | .ok v => .ok v
    | .error _ => .error "a local counter is not a natural number"
  if s.global != global || s.locals != locals then
    return some s!"global {s.global}, locals {s.locals}; expected {global}, {locals}"
  return none

def checkScenario (j : Json) : Except String (Option String) :=
  if (j.getObjVal? "events").isOk then checkSettle j else checkLedger j

end Savu.Vectors
