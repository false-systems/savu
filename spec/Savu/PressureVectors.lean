import Savu.Pressure
import Savu.Vectors

namespace Savu.PressureVectors

open Lean (Json)
open Savu.Vectors (field nat str arr)
open Savu.Pressure

def policy : Policy := ⟨10, 1000⟩

def decodeObservation (j : Json) : Except String Observation := do
  let limits ← (← arr j "limits").toList.mapM fun pair => do
    let values ← pair.getArr?
    if values.size != 2 then throw "limit must contain current and maximum"
    return Limit.mk (← values[0]!.getNat?) (← values[1]!.getNat?)
  return ⟨limits, ← (← field j "complete").getBool?,
    ← (← field j "future").getBool?, ← nat j "age"⟩

def decimal (j : Json) (key : String) : Except String Nat := do
  match (← str j key).toNat? with
  | some n => return n
  | none => throw s!"{key} must be a decimal string"

def resultName : Result → String
  | .ok => "ok"
  | .invalidPolicy => "invalidPolicy"
  | .poisoned => "poisoned"
  | .unavailable => "unavailable"
  | .future => "future"
  | .stale => "stale"
  | .pressure => "pressure"
  | .invalidRelease => "invalidRelease"

abbrev Owners := List (String × Nat)

def getOwner (owners : Owners) (id : String) : Except String Nat :=
  match owners.lookup id with
  | some n => .ok n
  | none => .error s!"missing owner {id}"

def putOwner (owners : Owners) (id : String) (n : Nat) : Owners :=
  (id, n) :: owners.filter (fun entry => entry.1 != id)

structure Replay where
  state : State := {}
  logical : Nat := 0
  apps : Owners := []
  queries : Owners := []
  observation : Observation
  budget : Nat

def transition (r : Replay) (op : Pressure.Op) : Result × Replay :=
  let (result, state) := Pressure.exec policy r.state op
  (result, { r with state })

def app (r : Replay) (id : String) (n : Nat) : Except String (String × Replay) := do
  if (r.apps.lookup id).isSome then throw s!"duplicate owner {id}"
  let (result, next) := transition r (.begin r.observation n)
  if result != .ok then return (resultName result, next)
  let (_, next) := transition next (.commit n)
  return ("ok", { next with apps := putOwner next.apps id n })

def checkHook (r : Replay) (hook : Json) : Except String Replay := do
  if r.state.pending != (← decimal hook "before") then throw "wrong provisional promise"
  let (result, r) ← app r (← str hook "id") (← nat hook "bytes")
  if result != (← str hook "result") then throw "wrong interleaved admission result"
  if r.state.pending != (← decimal hook "after") then throw "wrong interleaved promise total"
  return r

def query (r : Replay) (j : Json) (force : Bool) : Except String (String × Replay) := do
  let id ← str j "id"
  let n ← nat j "bytes"
  let previous := (r.queries.lookup id).getD 0
  let r := { r with queries := putOwner r.queries id previous }
  -- Zero pool growth bypasses observation; force is a distinct accounted bypass.
  let (result, r) := if force then transition r (.force n)
    else if n = 0 then (Result.ok, r) else transition r (.begin r.observation n)
  if result != .ok then
    if (j.getObjVal? "hook").isOk then throw "expected parent call was not reached"
    return (resultName result, r)
  let r ← match j.getObjVal? "hook" with
    | .ok hook => if force then throw "force does not run fallible hook" else checkHook r hook
    | .error _ => pure r
  if !force && r.budget < r.logical + n then
    let (_, r) := transition r (.rollback n)
    return ("logical", r)
  let (_, r) := transition r (.commit n)
  return ("ok", { r with logical := r.logical + n, queries := putOwner r.queries id (previous + n) })

def step (r : Replay) (j : Json) : Except String (String × Replay) := do
  match ← str j "op" with
  | "app" => app r (← str j "id") (← nat j "bytes")
  | "query" => query r j false
  | "force" => query r j true
  | "observe" => return ("ok", { r with observation := ← decodeObservation (← field j "observation") })
  | "poison" => return ("ok", (transition r .poison).2)
  | "drop_app" =>
    let id ← str j "id"
    let n ← getOwner r.apps id
    let (_, r) := transition r (.release n)
    return ("ok", { r with apps := r.apps.filter (fun entry => entry.1 != id) })
  | "drop_query" =>
    let id ← str j "id"
    let n ← getOwner r.queries id
    let (_, r) := transition r (.release n)
    return ("ok", { r with logical := r.logical - n, queries := r.queries.filter (fun entry => entry.1 != id) })
  | "shrink" =>
    let id ← str j "id"
    let n ← nat j "bytes"
    let previous ← getOwner r.queries id
    if previous < n then throw "shrink exceeds owner"
    let (_, r) := transition r (.release n)
    return ("ok", { r with logical := r.logical - n, queries := putOwner r.queries id (previous - n) })
  | "split" =>
    let id ← str j "id"
    let other ← str j "other"
    let n ← nat j "bytes"
    let previous ← getOwner r.queries id
    if previous < n || (r.queries.lookup other).isSome then throw "invalid split"
    return ("ok", { r with queries := putOwner (putOwner r.queries id (previous - n)) other n })
  | op => throw s!"unknown pressure operation {op}"

def check (j : Json) : Except String Unit := do
  let mut r : Replay := { observation := ← decodeObservation (← field j "observation"), budget := ← nat j "budget" }
  for instruction in ← arr j "steps" do
    let (result, next) ← step r instruction
    r := next
    if result != (← str instruction "result") ||
        r.state.pending != (← decimal instruction "pending") ||
        r.logical != (← nat instruction "logical") then
      throw s!"{← str instruction "op"}: result={result}, pending={r.state.pending}, logical={r.logical}"
    if r.state.pending != r.state.owned + r.state.flight || r.state.flight != 0 then
      throw "accounting invariant failed"
    let owners := (r.apps.map Prod.snd).sum + (r.queries.map Prod.snd).sum
    if owners != r.state.owned then throw "owner accounting failed"
  if !r.apps.isEmpty || !r.queries.isEmpty || r.state.pending != 0 then
    throw "scenario must exercise final release"

end Savu.PressureVectors
