# Last two rows and GROUP BY reservations

[Results and upstream brief](../../docs/datafusion.md#the-same-query-at-two-revisions) · [Test source](tests/reservations.rs)

This standalone Rust integration test uses DataFusion and Tokio. It needs
no Savu code, cgroup, server, external data or spill files.

See the [paired experiment](paired.md) for two sessions competing for
one pool, including an explicit hold and a simultaneous start.

## Reproduce

From the repository root with Rust 1.97.1, run the pinned release.

```sh
cargo test --locked --manifest-path experiments/df-reservations/Cargo.toml \
  --test reservations -- --nocapture
```

For the Apache source comparison use a clean checkout of the recorded
revision with its workspace lockfile. The [runner](upstream.sh) copies the
test and lockfile to a temporary package, links the checkout as a path
dependency and prints the scratch path. Cargo adjusts the package graph.
The command leaves the checkout unchanged.

```sh
upstream=$(mktemp -d)
git clone --filter=blob:none https://github.com/apache/datafusion.git "$upstream"
git -C "$upstream" checkout --detach 3f47099ee7622cd6286b5f02af20e02a31ec5882
sh experiments/df-reservations/upstream.sh "$upstream"
```

## What counts as a pass?

- The physical plan must contain a single-mode aggregate. Both inputs
  must return the correct frequency of every key under a 64 MiB pool.
- With a one-byte pool both must record a refusal and return a
  `ResourcesExhausted` root error. A generic execution error fails.
- At 9 MiB either correct completion or that same controlled refusal
  passes. This comparison is exploratory. A future implementation could
  fit both orders. Preserve that result.
- Each execution uses a fresh runtime and pool. The pool must finish
  empty, including while successful output is held. A one-element Arrow
  slice must share the first key buffer and remain readable after dropping
  all output batches. A slice can retain the backing allocation even when
  reservations are zero.

The observer samples total reservations after successful growth. Its
peak is the largest reported value observed by the callbacks. It cannot
measure allocator demand, physical charge, or the size of a refused
request. The test deliberately avoids assertions on version-specific
byte totals. Successful runs check each key against the expected distribution.
The refusal counter records failed pool requests within one query.

The [saved runs](../../docs/evidence/df-reservations/) contain the
`last-` lines from two invocations per revision in order. Compare those
lines separately from Cargo's build messages and test duration. Check
the exit status before extracting output.
