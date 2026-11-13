# Savu: notes for agents

- A rule of the ledger lives in three places: the Lean model and its proofs
  (`spec/`), the Rust copy (`crates/savu/src/ledger.rs`), and a scenario in
  `vectors/` that pins it. Change all three together.
- Lean names match Rust names, camelCase becoming snake_case. Operation and
  refusal names are snake_case on both sides because the vectors use them.
- Gate: `sykli run`. By hand: `cd spec && lake build && lake exe savu-vectors
  ../vectors`, then `cargo test --all-features`.
- No `sorry` and no `axiom`: `spec/Savu/Axioms.lean` fails the build.
- The `linux` feature's code compiles only on Linux. Build and test it in the
  `linux-dev` Lima VM: copy the tree to `/tmp`, then `cargo test --features
  linux`.
- A new file read by a test or listed in a vector must be added to the task
  inputs in `sykli.json`, then `sykli lock sykli.json`.
