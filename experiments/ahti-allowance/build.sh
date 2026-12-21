#!/bin/sh
set -eu
d=experiments/ahti-allowance
mkdir -p "$d/target"
cargo build --offline --locked --target-dir target -p savu --features linux
rustc --edition 2024 -D warnings "$d/guard.rs" --extern savu=target/debug/libsavu.rlib \
    -L dependency=target/debug/deps -o "$d/target/guard"
