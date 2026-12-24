#!/bin/sh
# Use only the temporary study pod from the documented manifest.
# Usage: CONTEXT=... NAMESPACE=... sh run-pod.sh POD UID PINNED UPSTREAM NEW_DIR
set -eu
pod=$1
uid=$2
out=$5
: "${CONTEXT:?choose the local context}" "${NAMESPACE:?choose the study namespace}"
kube() { kubectl --context "$CONTEXT" --namespace "$NAMESPACE" "$@"; }
verify_pod() {
    test "$(kube get pod "$pod" -o jsonpath='{.metadata.uid}')" = "$uid"
    test "$(kube get pod "$pod" -o jsonpath='{.metadata.labels.app\.kubernetes\.io/name}')" = savu-pair
}
verify_pod
mkdir "$out"
put() {
    file=$1
    name=$2
    hash=$(sha256sum "$file" | cut -d' ' -f1)
    gzip -1c "$file" | kube exec -i "$pod" -c study -- sh -ec '
        gzip -dc > "$1"
        printf "%s  %s\n" "$2" "$1" | sha256sum --check -
        chmod 500 "$1"
    ' upload "$name" "$hash"
}
put "$3" pinned
put "$4" upstream
run_round() {
    verify_pod
    name=$1
    binary=${name%-*}
    kube exec "$pod" -c study -- sha256sum "$binary" > "$out/$name.digest"
    cut -d' ' -f1 "$out/$name.digest" > "$out/$name.sha256"
    kube exec "$pod" -c study -- sh -ec '
        cg=/sys/fs/cgroup
        read -r quota period < "$cg/cpu.max"
        test "$quota" = "$period"
        test "$(cat "$cg/memory.max")" = 805306368
        test "$(cat "$cg/memory.swap.max")" = 0
        printf "cpu.max %s %s\nmemory.max 805306368\nmemory.swap.max 0\n" "$quota" "$period" >&2
        "./$1"
        printf "memory.peak %s\n" "$(cat "$cg/memory.peak")" >&2
        cat "$cg/memory.events" >&2
    ' trial "$binary" > "$out/$name.csv" 2> "$out/$name.cgroup"
    echo "$name complete"
}
for name in pinned-1 upstream-1 upstream-2 pinned-2 pinned-3 upstream-3; do
    run_round "$name"
done
