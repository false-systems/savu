# Two queries sharing one pool

[Report](../../docs/df-paired-result.md) · [Protocol](../../docs/evidence/df-paired/protocol.md) · [Rust example](examples/paired.rs)

Use Rust 1.97.1 and the [single-query fixture](README.md) first. The
paired program runs a nine-case matrix in one process. It generates its
inputs in memory and needs no server, file scan or Savu dependency.
The example is separate from the archived single-query test.

## Build the two versions

Run from the repository root. The commands below fetch an Apache
DataFusion checkout at the tested revision. A source tarball with its
Cargo.lock works as well. This builds a temporary copy with a path
dependency. The example uses the same source on both builds.

```sh
set -eu
d=experiments/df-reservations
work=$(mktemp -d)
cargo build --locked --manifest-path "$d/Cargo.toml" --example paired \
  --target-dir "$work/release-build"

git clone --filter=blob:none https://github.com/apache/datafusion.git "$work/datafusion"
upstream="$work/datafusion"
git -C "$upstream" checkout --detach 3f47099ee7622cd6286b5f02af20e02a31ec5882
mkdir -p "$work/current/examples"
cp "$d/examples/paired.rs" "$work/current/examples/"
cp "$upstream/Cargo.lock" "$work/current/"
sed 's|version = "=55.2.0"|path = "../datafusion/datafusion/core"|' \
  "$d/Cargo.toml" > "$work/current/Cargo.toml"
cargo build --manifest-path "$work/current/Cargo.toml" --example paired \
  --target-dir "$work/current-build"
```

## Run on a Linux host

Each executable writes a CSV header and nine rows. Use a new directory
for each invocation of the [six-round runner](run-paired.sh). It needs
a systemd user manager and cgroup v2 with CPU and memory controllers.
It checks each unit's limits before running and stops on a nonzero exit.
The 768 MiB unit limit is separate from the SQL pool. The CPU quota
allows one CPU's time per period and does not pin threads to a core.

```sh
sh "$d/run-paired.sh" "$work/release-build/debug/examples/paired" \
  "$work/current-build/debug/examples/paired" "$work/results"
python3 -B "$d/check_paired.py" "$work/results"
```

The measured release executable was linked with rustc against the
already-built locked test dependencies. The Apache executable was built
with Cargo using a local source dependency. Both were stripped of symbols.
Expect new binary hashes when rebuilding. The saved hashes identify the
executables used within each set of three invocations.

## Repeat on a local K3s node

The [pod template](paired-pod.yaml) is for an x86-64 local lab with one
eligible node. The recorded pod selected that node explicitly. The
template uses an architecture selector and a generated name. Check the
context, node and capacity first. Use an isolated namespace where you
can create, exec into and remove your own pod. The image must support
the binaries' glibc version. No host paths or service account token are
mounted. The binary transfer needs gzip and kubectl. Strip scratch copies
so both fit in the 448 MiB temporary volume. To compare hashes, run the
host matrix above using the same two stripped files.

```sh
# Set CONTEXT and NAMESPACE to the local lab before running.
export CONTEXT NAMESPACE
: "${CONTEXT:?choose a local cluster}" "${NAMESPACE:?choose a lab namespace}"
strip -o "$work/pinned" "$work/release-build/debug/examples/paired"
strip -o "$work/upstream" "$work/current-build/debug/examples/paired"
study_kubectl() { kubectl --context "$CONTEXT" --namespace "$NAMESPACE" "$@"; }
pod=$(study_kubectl create -f "$d/paired-pod.yaml" -o jsonpath='{.metadata.name}')
uid=$(study_kubectl get pod "$pod" -o jsonpath='{.metadata.uid}')
cleanup_study() {
  if [ "$(study_kubectl get pod "$pod" -o jsonpath='{.metadata.uid}')" = "$uid" ]; then
    study_kubectl delete pod "$pod" --wait=true
  fi
}
trap cleanup_study EXIT
study_kubectl wait --for=condition=Ready "pod/$pod" --timeout=120s
sh "$d/run-pod.sh" "$pod" "$uid" "$work/pinned" "$work/upstream" "$work/pod-results"
python3 -B "$d/check_paired.py" "$work/pod-results"
cleanup_study
trap - EXIT
```

All six invocations share one pod. Its memory peak and event counts
are cumulative, including staging the executables. Never compare the
pod high-water mark with an individual query's reservation peak.
The runner checks limits before each round and requires swap disabled.

## Replay the archive without running SQL

```sh
archive=docs/evidence/df-paired
sha256sum --check "$archive/manifest.sha256"
check=experiments/df-reservations/check_paired.py
python3 -B "$check" "$archive" | cmp - "$archive/summary.json"
python3 -B "$check" "$archive/pod" "$archive/summary.json" | cmp - "$archive/pod/summary.json"
```

The checker verifies the matrix, ownership and peak relationships,
refusal counters, final balances, binary consistency and cgroup limits
and events. It reports observed outcomes without requiring a particular
winner. The Rust executable checks every successful result and verifies
a root resource error for any refusal. A CSV cannot independently prove
the contents of a query result.
