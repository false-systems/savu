# q0 native-host preflight

q0 has ledger rows with no bound, so its tier stays **no bound**
regardless of what is measured. The study covers one query, one file,
one partition and one q0 limit. It produces no benchmark result or timing.

## Observed

| Property | Host preflight, 2026-12-02 |
| --- | --- |
| Host and architecture | `fedora.fritz.box`, `x86_64`, little endian, 64-bit pointers, Rust target `x86_64-unknown-linux-gnu` |
| Linux kernel and glibc | `7.3.6-300.fc45.x86_64`, glibc 2.44 |
| Rust | 1.97.1, commit `8bab26f4f68e0e26f0bb7960be334d5b520ea452`, LLVM 22.1.6. Default target cfg has SSE2. Workspace dev/test profiles disable debug info. |
| Memory and cgroups | cgroup v2. `MemTotal=32565948 kB`, `MemAvailable=22512904 kB`, host `SwapTotal=8388604 kB`. Both workload cgroups set swap to zero. |
| Storage | Btrfs at `/home/yair/projects/savu` had 805,315,272,704 bytes available, enough for the 14,779,976,446-byte file and builds. The `/tmp` worktree is on tmpfs with 14,539,182,080 bytes available, too small for even the file. Data and bulk build output use disk-backed storage. |
| Systemd | 262.2. The host user manager is reachable outside the command sandbox. `user@1000.service` is active, has `Delegate=yes` with `memory` in `DelegateControllers`, and its cgroup has `memory` in `cgroup.subtree_control`. Initial inspection was read-only. Follow-up settings-only probes created two transient services and verified the requested leaf limits, zero swap and unlimited parent memory.max values. Neither probe ran Savu. |
| Control cgroups | `MemoryMax=4294967296` (4 GiB), `MemorySwapMax=0`, one transient unit per attempt. |
| q0 cgroups | `MemoryMax=536870912` (512 MiB), `MemorySwapMax=0`. |

These are platform and configuration readings. No allocator or query
measurement from this host enters the control predictions.

## Proved or derived

### Native Int64 + COUNT anchor

Use the [unchanged anchor](../crates/savu/examples/boundary_round1.rs)
from the earlier frozen schedule: 16,000,000 rows, one non-null Int64
key equal to the row index modulo the group count, owned 8,192-row
batches, one partition, Single aggregate, COUNT of a non-null literal,
and temporary files disabled. The two group counts are 1,000,000 and
2,000,000. The original pool, 64 MiB guard margin and 250 ms maximum
observation age are unchanged. The table below predicts layout and
pool effects for the default x86_64 build with pinned DataFusion
55.2.0, Arrow 59.3.2, hashbrown 0.17.1 and Rust 1.97.1.

**Read.** DataFusion's primitive-key table starts with capacity for 128
entries. It stores a `(usize,u64)` per group and a separate
`Vec<i64>` of key values. It inserts into the table before appending
a new key. The key allocation and the table's usable capacity times
the entry size feed its reported size. The group index vector stores
one `usize` per input row and is cleared and reused per batch. The
grouped COUNT has a separate `Vec<i64>` resized after keys are
interned. It reports its allocated vector bytes with no bitmap. The
aggregate reserves its table estimate after a completed batch, with
no spill term on the chosen path. DF physical-plan
`aggregates/group_values/single_group_by/primitive.rs:122–181`,
`aggregates/aggregate_hash_table/common.rs:143–147,188–213,271–283`,
`aggregates/single_stream.rs:393–407,438–456`. DF
functions-aggregate `count.rs:624–664,777–779`.

**Inferred.** Let `n=8192`, and let `b` be the old bucket count at the
last rehash. The 7/8 usable-capacity rule and insertion order give
`b=1048576` and `b=2097152` respectively. The old table fills at
`7b/8`, an integral number of full batches in both cases. The next
batch starts the rehash. With no deletions, capacity advances to
`2b` buckets. Key and COUNT capacities are both `b` at that boundary
and still `b` after the last distinct key. The group index vector
capacity is `n`. The capacity progression uses Rust 1.97.1
`alloc/src/raw_vec/mod.rs:502–532` and `alloc/src/vec/mod.rs:3522,3648`
as indexed in the [frozen source derivation](boundary-round-1-derivation.md#pinned-source-index).
Hashbrown `raw.rs:151–167,182–190,2739–2791`.

**Inferred.** A table with `q` buckets reports `(7q/8) × 16 = 14q`
bytes on both targets because `usize` and `u64` are 8 bytes each.
Neither load ratio nor declared entry width depends on the SIMD
control-group width. The pre-growth reservation above the input
baseline is `30b+8n`, the successful growth request is `14b`, and
the peak query reservation is `44b+8n`. The no-null Emit All
paths move the key and COUNT vectors to Arrow without a value copy,
retaining `16b` total capacity. DF physical-plan
`aggregates/group_values/single_group_by/primitive.rs:180–211`,
functions-aggregate `count.rs:700–707`, Arrow Buffer
`buffer/immutable.rs:128–132,502–505` and
`buffer/mutable.rs:879–895`.

**Target-dependent layout.** Hashbrown selects SSE2 on this build,
with a 16-byte aligned, 16-byte control group. The earlier
little-endian aarch64 build selects NEON with an 8-byte control group.
The bucket payload is already aligned to both at these sizes.
For group width `W`, the requested table layout is
`16q + q + W`. Both allocations coexist until the rehash finishes.
The native core named overlap is therefore
`(17b+16)+(34b+16)+8b+8b+8n = 67b+8n+32`. Hashbrown
`control/group/mod.rs:17–33`, `control/group/sse2.rs:20–26`,
`control/group/neon.rs:16–21`, `raw.rs:201–235,2885–2956`.

| Quantity, bytes | x86_64, 1M | aarch64, 1M | x86_64, 2M | aarch64, 2M |
| --- | ---: | ---: | ---: | ---: |
| Reservation at growth point, before last rehash | 31,522,816 | 31,522,816 | 62,980,096 | 62,980,096 |
| Last-rehash growth request | 14,680,064 | 14,680,064 | 29,360,128 | 29,360,128 |
| Peak query reservation | 46,202,880 | 46,202,880 | 92,340,224 | 92,340,224 |
| Held result capacity, two buffers | 16,777,216 | 16,777,216 | 33,554,432 | 33,554,432 |
| Old table allocation at overlap | 17,825,808 | 17,825,800 | 35,651,600 | 35,651,592 |
| New table allocation at overlap | 35,651,600 | 35,651,592 | 71,303,184 | 71,303,176 |
| Key vector at overlap | 8,388,608 | 8,388,608 | 16,777,216 | 16,777,216 |
| COUNT vector at overlap | 8,388,608 | 8,388,608 | 16,777,216 | 16,777,216 |
| Group index vector at overlap | 65,536 | 65,536 | 65,536 | 65,536 |
| Core named overlap on the historical inventory | 70,320,160 | 70,320,144 | 140,574,752 | 140,574,736 |

Only the two table layouts differ in this inventory, by 8 bytes each.
The named overlap differs by 16 bytes at both group counts. The
aarch64 comparison follows the earlier source formulas, with the
reservation and held capacities checked against the saved runs. It
provides no pass criterion on this host. [Earlier derivation](boundary-round-1-derivation.md#single-key-parametric-arithmetic)
and [results](boundary-round-1-result.md).

The COUNT literal is a separate live term from the historical core
inventory. Argument evaluation runs before interning and materializes
the literal for the whole batch. It contributes `8n=65536` initialized
value bytes at the overlap, with no validity buffer, on either target.
The input value array is borrowed from the already established
owned-input baseline. Adding the literal gives 70,385,696 and
140,640,288 named native bytes. These counts leave expression and
batch wrappers, shared Arc/object layouts, Vec headers outside their
allocated backing, allocator size classes, thread/runtime state, and
kernel charge unresolved. Those can depend on pointer layout, Rust
build, glibc, and the host. DF physical-plan
`aggregates/aggregate_hash_table/common.rs:154–179,188–213,538–561`,
DF common `scalar/mod.rs:1183–1188,3491–3494`, Arrow Array
`array/primitive_array.rs:825–829`.

Direct control checks will use the actual growth callback to reconstruct
the prior reservation from the successful delta, then independently
check peak query reservation, validated result values, the two result
buffer capacities, no spill and successful exit. The sampler need not
hit the resize for those checks. Requested table layouts are a source
prediction. No stock public callback exposes the instant when both
tables coexist. Whole-process observations may therefore miss that
overlap and **cannot contradict it by a shortfall**. Counter uncertainty
is the sum of the native baseline and witness bounds, each derived
from that reading's thread bound and the 64 KiB settlement threshold
in [CountingAllocator](../crates/savu/src/allocator.rs).
The frozen control will use no historical residual window.

### File-specific cache protocol proposed for the freeze

Use one privately owned immutable data inode on disk-backed storage.
After data validation and before any prospective attempt, finish writes
to that inode. At each q0 launch, in the unit before registration, use
`posix_fadvise(POSIX_FADV_DONTNEED)` for that file from offset zero
with length zero. Require a zero-resident-page reading for that inode
from the installed `fincore` immediately before invoking q0. Record
device, inode, size, method, and the starting resident-page count.
A zero whole-file reading establishes that the footer pages were
uncached at the check. The advice is advisory. If verification fails,
stop before executing q0. Record the check-to-open ordering and retain
the shared-host uncertainty between those operations. No host-wide
cache drop is part of the protocol. The controls use generated input.

## Unknown

Whole-process residual and continuous physical charge are open. Direct
control quantities are conditional on the specified build and plan
shape. Settings-only probes verified delegation and both leaf limits. Actual
ancestor headroom needs checking before executing workload code.

## Blocked

This report records the preflight source values, ahead of the Stage 3
freeze. Data identity, the source-preserving EXPLAIN check, the tiny
visibility checks and the capacity gate are the next program steps.
