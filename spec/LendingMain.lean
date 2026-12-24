import Savu.Lending
import Savu.Vectors

open Lean (Json)
open Savu.Vectors (nat str arr field)
open Savu.Lending

def checkRecall (j : Json) : Except String Unit := do
  let c ← nat j "capacity"
  let o ← nat j "other"
  let f ← nat j "floor"
  let b ← nat j "borrowed"
  let g ← nat j "guaranteed"
  let r ← nat j "returned"
  let d ← nat j "extra"
  if o + f > c || g > b || r > b then throw "invalid starting point"
  if required c o f b != (← nat j "need") ||
      decide (required c o f b ≤ g) != (← (← field j "lend").getBool?) ||
      decide (o + d + f + (b - r) ≤ c) != (← (← field j "grant").getBool?) then
    throw "recall decision mismatch"

def main (args : List String) : IO UInt32 := do
  let file := args.head?.getD "../vectors/lending/recall.json"
  let text ← IO.FS.readFile file
  let rows ← match Json.parse text >>= (arr · "scenarios") with
    | .ok rows => pure rows
    | .error e => IO.eprintln e; return 1
  if rows.isEmpty then return 1
  for row in rows do
    if let .error e := checkRecall row then
      IO.eprintln s!"{(str row "name").toOption.getD "unnamed"}: {e}"
      return 1
  IO.println s!"{rows.size} lending scenarios, 0 failed"
  return 0
