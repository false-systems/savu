#!/bin/sh
# Use a scratch package so the caller's Apache checkout stays unchanged.
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
source_tree=$(CDPATH= cd -- "${1:?supply a DataFusion checkout}" && pwd)
test -f "$source_tree/datafusion/core/Cargo.toml"
work=$(mktemp -d)
echo "Temporary project $work" >&2
mkdir "$work/fixture"
ln -s "$source_tree" "$work/upstream"
work="$work/fixture"
mkdir "$work/tests"
cp "$here/tests/reservations.rs" "$work/tests/"
cp "$source_tree/Cargo.lock" "$work/"
sed 's|version = "=55.2.0"|path = "../upstream/datafusion/core"|' "$here/Cargo.toml" > "$work/Cargo.toml"
grep -q 'path = "../upstream/datafusion/core"' "$work/Cargo.toml"
# Cargo replaces the workspace root with the small reproducer. Its path
# dependency inherits the upstream workspace's own versions and features.
cargo test --manifest-path "$work/Cargo.toml" --test reservations -- --nocapture
