# Lending a protected reservation

[Findings](../../docs/df-lending-result.md) · [First protocol](../../docs/evidence/df-lending/protocol.md) · [Follow-up control](../../docs/evidence/df-lending/control.md) · [Host](src/main.rs)

The experiment drives DataFusion 55.2.0 reservations from a host on
x86-64 Linux. The two builds differ in one queue policy. The second
build uses [this patch](checked.patch) in a temporary directory.
Both import the archived [IOx port](../../docs/evidence/iox-pool/src/main.rs)
with its [notice and licence information](../../docs/evidence/iox-pool/NOTICE).
Retain those notices with redistributed code.

## Check the archive

From the repository root with Python 3.10+ and GNU coreutils, run

```sh
set -eu
d=experiments/df-lending
e=docs/evidence/df-lending
sha256sum --check "$e/manifest.sha256"
python3 -B "$d/replay.py" "$e/raw" | cmp - "$e/summary.json"
python3 -B "$d/replay.py" "$e/checked" --checked | cmp - "$e/checked.json"
python3 -B "$d/test_replay.py"
```

Replay checks the schedule and reconstructs the expected grants,
partial rollbacks, returns and refusals under the specified policies.
It checks recorded balances, deadlines, binary identity and cgroup
controls. A deviation is a reason to inspect the raw data. Replay
cannot establish that SQL ran or that a process actually freed memory.

## Build and test

Use the pinned Rust and Lean toolchains, GNU patch and GNU strip.
The recorded run used local sources based on Savu
`923b601813905b6b64cbe611a37b1af773637126` plus the new experiment,
a debug profile with debug info off and a stripped executable per build.
The source manifest identifies the study inputs. Build paths may affect
the binary hash. Compare digests within each run.

```sh
set -eu
d=experiments/df-lending
work=$(mktemp -d)
sh "$d/control.sh" "$work/control"
for variant in raw checked; do
    src=$d
    if test "$variant" = checked; then src=$work/control/$d; fi
    cargo test --locked --manifest-path "$src/Cargo.toml" --target-dir "$work/build" -- --test-threads=1
    cargo build --locked --manifest-path "$src/Cargo.toml" --target-dir "$work/build"
    strip -o "$work/$variant.bin" "$work/build/debug/df-lending"
done
(cd spec && lake build && lake exe savu-lending-vectors ../vectors/lending/recall.json)
```

[Adapter tests](src/adapter.rs) exercise the earlier
[DataFusion callbacks](../df-admission/src/main.rs) separately. One
checks a pair of queries and zero final balances. The other holds 7 MiB
and requests 4 MiB from a 14 MiB pool. It checks that the request waits
when neither worker could reach its declared peak, then wakes on release.
The test build converts inner documentation comments for inclusion.
These callbacks run on separate workers that can wake each other.

## Run on a lab node

Use an isolated K3s node, cgroup v2 with swap off, kubectl, jq and gzip.
Export CONTEXT, NAMESPACE and NODE for that cluster. In the same shell
as the build, run

```sh
export CONTEXT NAMESPACE NODE
sh "$d/run.sh" "$work/raw.bin" "$work/raw"
python3 -B "$d/replay.py" "$work/raw"
sh "$d/run.sh" "$work/checked.bin" "$work/checked"
python3 -B "$d/replay.py" "$work/checked" --checked
```

Each invocation creates three sequential, non-root, 768 MiB pods using
the [pinned image](../df-reservations/paired-pod.yaml). It checks the
selected node, pod UID, limits, executable digest and restart count.
The runner deletes its pods on exit. Check for remaining pods after
client interruption. Keep incomplete runs in separate directories.

## Reading a row

Amounts are bytes. Times are elapsed microseconds truncated to integers.

- `estimate` and `demand` are B's first and final targets. `other` is the
  fixed producer charge. Extra adds a further 1 MiB at the final check.
- `promised` is an input used only by the lending policy. `cut` is the
  proposed ledger reduction. `released` includes late cleanup and
  cancellation. `credited` includes only timely acknowledgements.
- `rolled_back` records provisional bytes surrendered on the way to
  deferral or refusal. `deferred` includes a queued cancellation.
- `a` and `b` report validated completion, capacity refusal, cancellation,
  short repayment or timeout. Only two successes count as a pair.
- `ack_us` and `admission_us` start at recall. The latter includes late
  cleanup before the decision. The 250 ms criterion classifies a miss,
  while a separate five-second receive timeout aborts a stuck run.
  `queue_b_us` measures trial start to B's retry, zero if none.
  `pair_us` covers the trial, including SQL and worker teardown.
- `peak` is the maximum accounted host total including the fixed ring.
  `final` is the zero pair balance asserted by the host. `before` and
  `after` sample memory.current. The cgroup peak includes binary staging.
  `background_writes` repeats the case total on every row of that case.
