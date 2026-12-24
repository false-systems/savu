# Two-query admission on local K3s

[Research report](../../docs/df-admission-result.md) · [Protocol](../../docs/evidence/df-admission/protocol.md) · [Host code](src/main.rs)

This standalone experiment uses DataFusion 55.2.0 and two current-thread
runtimes. Each process runs one N/D pair from the [paired experiment](../df-reservations/paired.md).
A shared lock serializes reservation accounting in all three modes.
The ledger mode adds a blocking wait in the host adapter. It requires
separate workers able to make progress while the other waits. Do not
put this callback on a shared single-thread executor.

## Reproduce the comparison

Use an x86-64 Linux lab with cgroup v2, Rust 1.97.1, kubectl, jq, gzip,
GNU strip and Python 3.10 or later. Choose the cluster, namespace and
node explicitly. The node must allow pods with swap off and have room
for two pods with one CPU and 768 MiB limits each. No service is exposed.
The runner uses the [existing non-root pod template](../df-reservations/paired-pod.yaml)
with a node selector, generated pod names and a temporary volume.
It uses kubectl exec to stage one stripped binary and start each pair.
Do not run on a production node.

From the repository root, with CONTEXT, NAMESPACE and NODE set, run

```sh
set -eu
export CONTEXT NAMESPACE NODE
d=experiments/df-admission
work=$(mktemp -d)
cargo +1.97.1 build --locked --manifest-path "$d/Cargo.toml" --target-dir "$work/build"
strip -o "$work/study" "$work/build/debug/df-admission"
sh "$d/run.sh" "$work/study" "$work/raw"
python3 -B "$d/replay.py" "$work/raw"
```

The [runner](run.sh) checks pod identity before each trial and deletes
its own pods on exit. Check for remaining pods after a client interruption.
Keep incomplete captures separate. The runner records starting and ending
digests, pod counters, and a CSV plus memory event file for each pair.
A separate one-byte guard probe records whether the hierarchy is usable.

The archived run used rustc 1.97.1 directly with the workspace's cached
[DataFusion, Savu and Tokio libraries](../../docs/evidence/df-admission/libraries.sha256)
and stripped symbols. The standalone Cargo build is a reproduction path.
Its hashes may differ. The archive identifies the binary shared by both pods.
The host callback uses peaks from this fixture only. If the peak check
fails on a new build, remeasure the isolated queries and report the change.

## Replay the archive without a cluster

```sh
d=experiments/df-admission
e=docs/evidence/df-admission
sha256sum --check "$e/manifest.sha256"
python3 -B "$d/test_replay.py"
python3 -B "$d/replay.py" "$e/raw" | cmp - "$e/summary.json"
```

The Rust host checks each key frequency, the single-mode plan, the
typed root error on refusal and the final balance. The Python replay
checks recorded outcomes and accounting relationships. It cannot
reconstruct SQL results from the CSV. Times are microseconds in CSV
and milliseconds in the summary. Wait time sums the two workers' waits.
A single blocked request may wake and wait again. The sampler reads
memory.current every 10 ms when scheduled and may miss peaks.
