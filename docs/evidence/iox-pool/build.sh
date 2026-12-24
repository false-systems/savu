#!/bin/sh
set -eu
python3 -B generate.py "$1" "$2"
deps=$2/target/debug/deps
rustc +1.97.1 --edition 2024 -L dependency="$deps" --extern datafusion="$deps/libdatafusion-84fd9f6195f23dc2.rlib" --extern tokio="$deps/libtokio-78b7a052d887a21d.rlib" -Cstrip=symbols -o comparison comparison.rs
