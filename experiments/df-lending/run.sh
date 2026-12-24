#!/bin/sh
# Usage: CONTEXT=... NAMESPACE=... NODE=... sh run.sh STRIPPED_BINARY NEW_DIR
set -eu
: "${CONTEXT:?choose a local cluster}" "${NAMESPACE:?choose a lab namespace}" "${NODE:?choose a node}"
binary=$1
out=$2
hash=$(sha256sum "$binary" | cut -d' ' -f1)
mkdir "$out"
kube() { kubectl --context "$CONTEXT" --namespace "$NAMESPACE" "$@"; }
template=$(dirname "$0")/../df-reservations/paired-pod.yaml
host=$(kube get node "$NODE" -o json | jq -er '
  select(.status.nodeInfo.architecture=="amd64" and
    any(.status.conditions[]; .type=="Ready" and .status=="True")) |
  .metadata.labels["kubernetes.io/hostname"]')
identity(){
    test -n "$uid" && test "$(kube get pod "$pod" -o jsonpath='{.metadata.uid}')" = "$uid"
}
cleanup(){
    if test -n "${pod:-}" && identity; then
        kube delete pod "$pod" --wait=true --timeout=90s
        pod=
    fi
}
trap cleanup EXIT
trap 'exit 1' INT TERM
for cycle in 1 2 3; do
    cpu=$((1 << (cycle-1)))
    record=$(kube create --dry-run=client -f "$template" -o json |
      jq --arg host "$host" --arg cpu "$cpu" '
        .metadata.generateName="savu-lending-" |
        .metadata.labels["app.kubernetes.io/name"]="savu-lending" |
        .spec.nodeSelector["kubernetes.io/hostname"]=$host |
        .spec.containers[0].resources.limits.cpu=$cpu' |
      kube create -f - -o jsonpath='{.metadata.name}{" "}{.metadata.uid}')
    pod=${record% *}
    uid=${record#* }
    echo "Cycle $cycle with quota $cpu on $pod"
    identity
    kube wait --for=condition=Ready "pod/$pod" --timeout=120s
    test "$(kube get pod "$pod" -o jsonpath='{.spec.nodeName}')" = "$NODE"
    identity
    gzip -1c "$binary" | kube exec -i "$pod" -c study -- sh -ec '
      gzip -dc > bench
      printf "%s  bench\n" "$1" | sha256sum --check -
      chmod 500 bench
    ' upload "$hash"
    identity
    kube exec "$pod" -c study -- sh -ec '
        cg=/sys/fs/cgroup
        read -r quota period < "$cg/cpu.max"
        test "$quota" = "$((period*$2))"
        test "$(cat "$cg/memory.max")" = 805306368
        test "$(cat "$cg/memory.swap.max")" = 0
        {
          sha256sum bench
          echo "cpu.max $quota $period"
          echo "memory.max 805306368"
          echo "memory.swap.max 0"
          echo "start $(cat "$cg/memory.current")"
        } >&2
        timeout 600 ./bench "$1"
        {
          echo "end $(cat "$cg/memory.current")"
          echo "peak $(cat "$cg/memory.peak")"
          cat "$cg/memory.events"
          sha256sum bench
        } >&2
    ' cycle "$cycle" "$cpu" > "$out/$cycle.csv" 2> "$out/$cycle.cgroup"
    identity
    test "$(kube get pod "$pod" -o jsonpath='{.status.containerStatuses[0].restartCount}')" = 0
    test "$(wc -l < "$out/$cycle.csv")" -eq 81
    echo "Cycle $cycle complete"
    cleanup
done
