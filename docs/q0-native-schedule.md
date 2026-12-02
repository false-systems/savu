# q0 native predictions and schedule

q0 has ledger rows with no bound, so its tier stays **no bound**
regardless of what is measured. The study covers one query, one file,
one partition and one q0 limit. It produces no benchmark result or timing.

## Observed

Host `fedora.fritz.box`, `x86_64-unknown-linux-gnu`. Controls use
individual transient services with `MemoryMax=4294967296` and
`MemorySwapMax=0`. q0 uses `MemoryMax=536870912` and `MemorySwapMax=0`.
The original [native-host preflight](q0-native-preflight.md) records
the platform and the arithmetic for both anchors.

The cooperative wrapper inside the executable leaf is accepted as a
plan match with the saved schema-only tree. Only statistics-off
case S executes. Case M's saved footer-only plan is a one-row
projection of 99,997,497 over a placeholder.

The [validated input](evidence/q0-native/file-identity.json) records
the full SHA-256, ETag and 14,779,976,446 bytes. The separately capped
footer digest and trailer match PR #18. The [full-file EXPLAIN](evidence/q0-native/explain.json)
shows the case S tree. The [same-schema tiny preflight](evidence/q0-native/tiny-visibility.jsonl)
returned 32 for two row groups, with two zero-growth actions and one
complete aggregate registration lifetime. Memory sampling was disabled.

The [file-only cache preflight](evidence/q0-native/cache-preflight.json)
returned zero resident pages for the validated inode. The
[4 GiB](evidence/q0-native/capacity-4g.json) and
[512 MiB](evidence/q0-native/capacity-512m.json) settings-only probes
confirmed fresh governor headroom in the intended leaves. Their
readings are capacity observations and do not determine the predictions.

## Proved or derived

### Required observations and predictions

The manifest records the exact native binaries and inputs. Native
values are derived from pinned source and the validated file. Case S
is one partition, batch size 8,192, statistics off, default footer
hint 524,288, and the benchmark's binary-as-string and EventDate
registration settings. An observer delegates object-store reads to
the regular local backend and records the returned range lengths.
It neither changes the ranges nor copies their buffers.

| Quantity | Frozen check |
| --- | --- |
| Native anchor pool values and held capacity | Exact successful growth event above the input baseline, exact peak query reservation, exact capacity of the held key and COUNT buffers, validated output, complete lifetime, and no spill. The [native derivation](q0-native-preflight.md#native-int64--count-anchor) predicts both values. The named concurrent table-layout bytes are not visible at the pool event. |
| File-conditional footer buffers | Verify file size, ETag and full SHA-256. Before planning, separately compare the capped footer SHA-256 and exact eight-byte trailer with the saved record. Under the cold metadata path, the local backend returns one suffix of 524,288 bytes and one 2,439,316-byte footer body. Their requested and returned lengths match exactly. This is the named raw payload check, including overlap, with no inference about allocator capacity or parser peak. |
| Zero data-column bytes, pages, dictionaries and codec scratch | Use the empty-projection Parquet leaf and observe that every local object-store body request is one of the two metadata ranges. These checks cover source-level reads and derivation of the absent decode path. They do not measure Linux read-ahead or inspect transient Rust allocator containers. |
| Absent placeholder | Require the saved case S tree in EXPLAIN and in the plan sent to execution. |
| COUNT literal and accumulator | With one current batch of at most 8,192 rows, the non-null literal contributes at most 65,536 initialized value bytes and the scalar accumulator has one 8-byte body. The emitted batch count is the sum of `ceil(group_rows / 8192)` over the validated row groups. Require one fallible zero-growth action per batch, no positive growth, and one registration and unregistration in order. The stock pool observer cannot read the literal's transient buffer or the accumulator body directly. These payload quantities remain source-derived even if the pool prediction matches. |
| Output | Require exactly one non-null Int64 result equal to the footer row-count oracle, one visible result backing of 8 bytes and capacity 8. Record its live identity and the collector capacity. The projected column shares its original value backing by source. An external identity at final handoff cannot identify all prior references. |
| Whole-process counter | Keep the run's actual baseline and witness uncertainty bounds. Use their sum for the measured difference, and report observations at phase markers and the largest sampled value in the window. **Cannot be contradicted by this counter** for every named payload: baseline and witness cannot exclude unrelated frees or missed allocation peaks. There is no native residual pass window and no aarch64 window is reused. The whole-process verdict is undecided. |
| Cgroup and cache | Record starting inode residency, current charge and sampled file and shmem channels. Record cgroup events on successful teardown. These are observations without a continuous peak or per-holder attribution. |

Only the exact pool, plan, I/O and lifetime effects directly exposed at
the chosen boundaries receive a direct verdict. Changes to live
allocator counts around registration, execution and destruction are
shared phase observations. Individually sized missing rows require
individual witnesses. The ledger records which channels are absent.
[Stage 1 and Step A ledger](q0-ledger.md#e-planned-observations-for-all-15-missing-rows)
The Step A ledger used here is Git blob
`6d99176f45d9968a76f8985336cd9391fb5f9cd4`. The closure will append
its final status column.

### Capacity

For each anchor, one 128,000,000-byte Int64 original and its owned copy
have one 1,048,576-byte reservation padding each. The largest setup
pool total is 258,097,152 bytes. The larger group count has
129,048,576 + 92,340,224 = 221,388,800 bytes of pool reservation during
execution. Both fit the unchanged 3 GiB logical pool. The largest
individual positive request is at most 129,048,576 bytes across setup
and the derived aggregate progression. The 64 MiB allowance and up to
258,097,152 bytes of outstanding pool promises leave enough room for
that request if observed charge is at most
`4294967296 - 67108864 - 258097152 - 129048576 = 3840712704`.
This is a sufficient governor inequality. Actual charge and fresh
headroom still govern each real request.

Case S uses a 448 MiB logical pool below the 512 MiB leaf limit and
the present guard's 64 MiB allowance with the 250 ms freshness limit.
The exact pool prediction is zero positive grants. Setup and
pre-execution readiness require a fresh guard observation with
nonzero available headroom and no outstanding promises. The
metadata parser and physical background are still outside a
complete bound. The cgroup limits the observation, and readiness
does not ensure completion. If a governor or a control cannot fit,
the schedule stops under the original decision. [Guard rule](../crates/savu/src/pressure.rs)

### Cache and launch order

Before each q0 attempt, check the frozen file identity and use
`posix_fadvise(POSIX_FADV_DONTNEED)` only for that inode. After any
identity checks that read file bytes, verify zero resident pages
with `fincore` inside the transient unit immediately before exec.
Record device, inode, size and resident count. A nonzero reading
stops that scheduled attempt before executing q0. This observation
does not prevent another actor from changing residency after the
check. No host-wide cache drop is authorized. The synthetic controls
have no hits file cache phase.

| Order | Attempt | Limit in bytes | Swap |
| --- | --- | ---: | ---: |
| 1 | Int64 + COUNT anchor, 1,000,000 groups | 4,294,967,296 | 0 |
| 2 | Int64 + COUNT anchor, 2,000,000 groups | 4,294,967,296 | 0 |
| 3 | q0 case S, run 1 | 536,870,912 | 0 |
| 4 | q0 case S, run 2 | 536,870,912 | 0 |
| 5 | q0 case S, run 3 | 536,870,912 | 0 |

Each attempt is unique. Check each control before the next attempt.
Retain failure prefixes as prefixes. Do not retry, tune, replace,
or use allocator or cgroup samples as a whole-run peak.

## Unknown

The unresolved terms include parser and metadata/cache overlap,
transient expression and collector allocations, and process/kernel
background. Ownership follows retain attribution on paper. This
schedule records visible teardown and cannot establish enforcement
or the last owner of every backing and I/O operation.

## Blocked

No scheduled attempts are authorized before the commit, push, hash
verification and passing exact-commit repository gate for this freeze.
