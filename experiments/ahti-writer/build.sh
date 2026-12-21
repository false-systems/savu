#!/bin/sh
set -eu
d=experiments/ahti-writer
mkdir -p "$d/target"
cargo build --offline --locked --target-dir target -p savu --features linux
# Keep the queue helper's protocol and real PressureGuard, but pin the
# absolute ceiling to the margin study's calibration (961.25 MiB).
sed 's/let allowance = observation.remaining() - WINDOW;/let allowance = LIMIT - (961 * MIB + MIB \/ 4);/' \
  experiments/ahti-queue/guard.rs > "$d/target/guard.rs"
grep -q 'let allowance = LIMIT - ' "$d/target/guard.rs"
rustc --edition 2024 -D warnings "$d/target/guard.rs" --extern savu=target/debug/libsavu.rlib \
    -L dependency=target/debug/deps -o "$d/target/guard"
