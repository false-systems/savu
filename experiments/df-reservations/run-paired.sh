#!/bin/sh
# Usage: sh run-paired.sh RELEASE_BINARY UPSTREAM_BINARY NEW_OUTPUT_DIRECTORY
set -eu
release=$(realpath "$1")
upstream=$(realpath "$2")
out=$3
test -x "$release" && test -x "$upstream"
mkdir "$out"
run_pair() {
    label=$1
    binary=$2
    sha256sum "$binary" | cut -d' ' -f1 > "$out/$label.sha256"
    systemd-run --user --wait --collect --pipe --quiet \
        -p CPUQuota=100% -p MemoryMax=768M -p MemorySwapMax=0 \
        -p RuntimeMaxSec=360 -p TasksMax=64 \
        /bin/sh -eu -c '
        cg=/sys/fs/cgroup$(cut -d: -f3 /proc/self/cgroup)
        read -r quota period < "$cg/cpu.max"
        test "$quota" = "$period"
        test "$(cat "$cg/memory.max")" = 805306368
        test "$(cat "$cg/memory.swap.max")" = 0
        printf "cpu.max %s %s\nmemory.max 805306368\nmemory.swap.max 0\n" "$quota" "$period" >&2
        "$1"
        printf "memory.peak %s\n" "$(cat "$cg/memory.peak")" >&2
        cat "$cg/memory.events" >&2
        ' paired "$binary" >"$out/$label.csv" 2>"$out/$label.cgroup"
    echo "$label complete"
}
run_pair pinned-1 "$release"
run_pair upstream-1 "$upstream"
run_pair upstream-2 "$upstream"
run_pair pinned-2 "$release"
run_pair pinned-3 "$release"
run_pair upstream-3 "$upstream"
