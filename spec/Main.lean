import Savu.Vectors

/-!
Replays every scenario in the vector files and exits 1 if any disagrees with
its expected result, or if no scenario was read at all.

Usage: `lake exe savu-vectors ../vectors`
-/

open Lean (Json)
open Savu.Vectors

def main (args : List String) : IO UInt32 := do
  let dir : System.FilePath := args.head?.getD "../vectors"
  let entries ← dir.readDir
  let files := (entries.filter (·.fileName.endsWith ".json")).map (·.path)
  let files := files.qsort (·.toString < ·.toString)
  let mut total := 0
  let mut failed := 0
  for file in files do
    let text ← IO.FS.readFile file
    let scenarios ← match Json.parse text >>= (arr · "scenarios") with
      | .ok s => pure s
      | .error e =>
        IO.eprintln s!"{file}: {e}"
        return 1
    for sc in scenarios do
      total := total + 1
      let name := (str sc "name").toOption.getD "(no name)"
      match checkScenario sc with
      | .ok none => pure ()
      | .ok (some why) =>
        failed := failed + 1
        IO.eprintln s!"{file.fileName.getD ""}: {name}: {why}"
      | .error e =>
        failed := failed + 1
        IO.eprintln s!"{file.fileName.getD ""}: {name}: cannot read: {e}"
  if total == 0 then
    IO.eprintln s!"no scenarios found in {dir}"
    return 1
  IO.println s!"{total} scenarios in {files.size} files, {failed} failed"
  return if failed == 0 then 0 else 1
