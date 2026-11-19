import Savu.PressureVectors

open Lean (Json)
open Savu.Vectors (arr str)

def main (args : List String) : IO UInt32 := do
  let file := args.head?.getD "../vectors/pressure/admission.json"
  let text ← IO.FS.readFile file
  let scenarios ← match Json.parse text >>= (arr · "scenarios") with
    | .ok scenarios => pure scenarios
    | .error e => IO.eprintln e; return 1
  if scenarios.isEmpty then
    IO.eprintln "no pressure scenarios"
    return 1
  for scenario in scenarios do
    match Savu.PressureVectors.check scenario with
    | .ok () => pure ()
    | .error e =>
      IO.eprintln s!"{(str scenario "name").toOption.getD "unnamed"}: {e}"
      return 1
  IO.println s!"{scenarios.size} pressure scenarios, 0 failed"
  return 0
