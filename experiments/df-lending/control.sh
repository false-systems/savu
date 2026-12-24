#!/bin/sh
# Assemble the stricter control in an empty directory outside the checkout.
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
dst=${1:?supply a fresh output directory}
mkdir "$dst"
dst=$(cd "$dst" && pwd)
d=experiments/df-lending
mkdir -p "$dst/$d/src" "$dst/docs"
ln -s "$root/crates" "$dst/crates"
ln -s "$root/vectors" "$dst/vectors"
ln -s "$root/docs/evidence" "$dst/docs/evidence"
ln -s "$root/experiments/df-admission" "$dst/experiments/df-admission"
cp "$root/rust-toolchain.toml" "$dst/"
for file in Cargo.toml Cargo.lock build.rs src/adapter.rs src/recall.rs; do
    cp "$root/$d/$file" "$dst/$d/$file"
done
patch --batch --fuzz=0 -s -o "$dst/$d/src/main.rs" "$root/$d/src/main.rs" < "$root/$d/checked.patch"
