#!/bin/sh
# Usage: CONTEXT=... NAMESPACE=... NODE=... sh run.sh STRIPPED_BINARY NEW_DIRECTORY
set -eu
: "${CONTEXT:?choose a local cluster}" "${NAMESPACE:?choose a namespace}" "${NODE:?choose the node}"
binary=$1
out=$2
hash=$(sha256sum "$binary" | cut -d' ' -f1)
mkdir "$out"
state=$(mktemp -d)
kube() { kubectl --context "$CONTEXT" --namespace "$NAMESPACE" "$@"; }
template=$(dirname "$0")/../df-reservations/paired-pod.yaml
# Pin both pods to the same eligible node via the scheduler.
kube get node "$NODE" -o json | jq -er '
  select(.status.nodeInfo.architecture=="amd64" and
    any(.status.conditions[]; .type=="Ready" and .status=="True")) |
  .metadata.labels["kubernetes.io/hostname"]' > "$state/hostname"
identity() {
  read -r pod uid < "$state/$1"
  test -n "$uid" && test "$(kube get pod "$pod" -o jsonpath='{.metadata.uid}')" = "$uid"
}
cleanup() {
  for role in df savu; do
    if test -s "$state/$role" && identity "$role"; then
      kube delete pod "$pod" --wait=true --timeout=90s || echo "Check deletion of $pod" >&2
    fi
  done
}
trap cleanup EXIT
trap 'exit 1' INT TERM
echo "Temporary pod identity files in $state"
for role in df savu; do
  kube create --dry-run=client -f "$template" -o json |
    jq --arg role "$role" --arg host "$(cat "$state/hostname")" '
      .metadata.generateName=("savu-cycle-"+$role+"-") |
      .metadata.labels["app.kubernetes.io/name"]="savu-cycle" |
      .spec.nodeSelector["kubernetes.io/hostname"]=$host' |
    kube create -f - -o jsonpath='{.metadata.name}{" "}{.metadata.uid}{"\n"}' > "$state/$role"
  identity "$role"
  echo "Created $pod"
done
for role in df savu; do
  identity "$role"
  kube wait --for=condition=Ready "pod/$pod" --timeout=150s
  test "$(kube get pod "$pod" -o jsonpath='{.spec.nodeName}')" = "$NODE"
  gzip -1c "$binary" | kube exec -i "$pod" -c study -- sh -ec '
      gzip -dc > bench
      printf "%s  bench\n" "$1" | sha256sum --check -
      chmod 500 bench
    ' upload "$hash"
  kube exec "$pod" -c study -- sh -ec '
    sha256sum bench
    ./bench probe
    for f in cpu.max memory.max memory.swap.max memory.current memory.peak memory.events; do
      echo "$f $(cat /sys/fs/cgroup/$f)"
    done
  ' > "$out/$role.start"
  head -2 "$out/$role.start"
done
for limit in 14 18 22; do
  mkdir "$out/$limit"
  for rep in 1 2 3 4 5 6; do
    case $rep in
      1) modes="direct peak savu";;
      2) modes="savu peak direct";;
      3) modes="peak savu direct";;
      4) modes="direct savu peak";;
      5) modes="savu direct peak";;
      6) modes="peak direct savu";;
    esac
    for mode in $modes; do
      role=df
      if test "$mode" = savu; then role=savu; fi
      identity "$role"
      file=$out/$limit/$rep-$mode
      kube exec "$pod" -c study -- sh -ec '
        cg=/sys/fs/cgroup
        read -r quota period < "$cg/cpu.max"
        test "$quota" = "$period"
        test "$(cat "$cg/memory.max")" = 805306368
        test "$(cat "$cg/memory.swap.max")" = 0
        timeout 180 ./bench "$@"
        cat "$cg/memory.events" >&2
      ' trial "$mode" "$limit" "$rep" > "$file.csv" 2> "$file.events"
      tail -1 "$file.csv"
    done
  done
  echo "Completed $limit MiB cycle"
done
for role in df savu; do
  identity "$role"
  test "$(kube get pod "$pod" -o jsonpath='{.status.containerStatuses[0].restartCount}')" = 0
  kube exec "$pod" -c study -- sh -ec '
    sha256sum bench
    for f in memory.current memory.peak memory.events; do echo "$f $(cat /sys/fs/cgroup/$f)"; done
  ' > "$out/$role.end"
done
