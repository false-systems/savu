# q0 on the full hits file

q0 stays in the **no bound** tier because some ledger rows have no bound.
This study tests the derived rows on a real file and observes the rest.
It covers one query, one file, one partition and one q0 limit. It produces
no benchmark result or timing.

## Observed

The host was `fedora.fritz.box` (x86_64), running Linux
`7.3.6-300.fc45.x86_64`, glibc 2.44, Rust 1.97.1 and cgroup v2. Each
anchor used its own user-managed transient unit with `MemoryMax=4294967296`
(4 GiB) and `MemorySwapMax=0`. Each q0 attempt used its own unit with
`MemoryMax=536870912` (512 MiB) and `MemorySwapMax=0`. The preflight records
the available disk and memory and how the units were verified.
[Native preflight](q0-native-preflight.md)

The exact full file is 14,779,976,446 bytes, with ETag
`"6b028bb94eecf0ff4e6cde62a0f8fa48-829"` and SHA-256
`a390f6cb782f6aaef278c72fc1dd86c4f30bc843ebab3c159e9bd4d45ddb079f`.
The separately checked footer and trailer match the saved PR #18 record.
The cooperative wrapper inside the executable leaf is accepted as a plan
match with the saved schema-only tree. Case S disables statistics and
executes Projection over Single COUNT and a one-partition, zero-column
Parquet source. Case M's saved footer-only plan projects 99,997,497 over
one placeholder row. Case M remained a planning record.
[File identity](evidence/q0-native/file-identity.json) · [Case S EXPLAIN](evidence/q0-native/explain.json)

The freeze was pushed at `e05e0de326163db25218bc83cbaa9c08de247900`.
The launch check passed. All 28 manifest entries also verify against
the original commit. One repository gate
run `99f40e08b81200ca2c0f384fe1a6dbf16b7b29e76100af9f44b58143482466bb`
passed all 17 tasks. The receipt verified against the freeze commit and has
SHA-256 `85ecc4e784f42215c015fac6d0fda2dfaed996bd0b5edd9437e30d7afd762631`.
The schedule completed five attempts in order, once each.
[Freeze manifest](evidence/q0-native/freeze.sha256) · [Schedule](q0-native-schedule.md)

### Checking the freeze after integration

The initial report counted 26 entries. The original manifest contains 28.
The workspace lock and gate files have since changed. The [baseline](evidence/q0-native/baseline/)
preserves their original bytes. From the repository root, verify the
unchanged manifest using those three files for the historical inputs.

```sh
d=docs/evidence/q0-native
sed -e "s|  Cargo.lock$|  $d/baseline/Cargo.lock.txt|" \
    -e "s|  sykli.json$|  $d/baseline/sykli.json|" \
    -e "s|  sykli.lock$|  $d/baseline/sykli.lock|" \
    "$d/freeze.sha256" | sha256sum --check -
```

### Controls

Each anchor validated its result, matched the frozen source formula at the
last growth event, reached the predicted peak query reservation, and kept the
predicted result capacity. Both had zero spill events. Reservations in the
table are above the 129,048,576-byte input baseline. The generated inputs
had no hits file cache phase.

| Attempt | Before growth | Growth grant | Peak query reservation | Held result capacity | Largest sampled `memory.current` |
| --- | ---: | ---: | ---: | ---: | ---: |
| [1,000,000 groups](evidence/q0-native/attempts/control-1000000/analysis.json) | 31,522,816 | 14,680,064 | 46,202,880 | 16,777,216 | 212,762,624 |
| [2,000,000 groups](evidence/q0-native/attempts/control-2000000/analysis.json) | 62,980,096 | 29,360,128 | 92,340,224 | 33,554,432 | 306,262,016 |

The largest sampled requested-live allocator increase was 70,633,326 bytes
at 1,000,000 groups, with counter interval [70,436,718, 70,829,934]. At
2,000,000 groups it was 140,887,982 bytes, with interval
[140,691,374, 141,084,590]. Both whole-process comparisons are **undecided**.
The counter cannot identify the simultaneous table allocations. The native
analysis applies the frozen source values and no historical residual window.

The archived raw control logs remain byte-for-byte in the host's data
workspace at `.sykli/q0-native-20261202/raw-controls-e05e0de` under the
main checkout. The per-control evidence keeps the direct checks and the
selected memory readings without timing fields. Replaying the frozen
checker against those extracts reproduced the saved analyses.
[1M evidence and digests](evidence/q0-native/attempts/control-1000000) · [2M evidence and digests](evidence/q0-native/attempts/control-2000000)

### Three q0 attempts

Every attempt started after `POSIX_FADV_DONTNEED` for the validated hits
inode only, with `fincore` reporting zero resident pages immediately
before exec. That observation includes its footer pages. Shared-host
activity can change residency after the check. Each process and checker
exited successfully. Each local cgroup event record ended with zero `max`,
`oom` and `oom_kill` events.

| Attempt | Initial hits pages | COUNT | Pool registrations / unregistrations | `try_grow(0)` | Positive pool grants | Held value capacity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| [1](evidence/q0-native/attempts/q0-r1/analysis.json) | 0 | 99,997,497 | 1 / 1 | 12,218 | 0 | 8 |
| [2](evidence/q0-native/attempts/q0-r2/analysis.json) | 0 | 99,997,497 | 1 / 1 | 12,218 | 0 | 8 |
| [3](evidence/q0-native/attempts/q0-r3/analysis.json) | 0 | 99,997,497 | 1 / 1 | 12,218 | 0 | 8 |

In each attempt the two object-store metadata reads returned 524,288 and
2,439,316 bytes. Those are the only observed object-store body reads.
There were no infallible growth actions, shrinks or refusals. Each
caller received one non-null Int64 result with one live 8-byte value
backing. The collector Vec had capacity for four `RecordBatch` values.

| Attempt | Largest sampled allocator increase from before registration | Counter interval for that increase | Before-registration `memory.current` | Largest sampled `memory.current` | Largest sampled `file` |
| --- | ---: | --- | ---: | ---: | ---: |
| [1](evidence/q0-native/attempts/q0-r1/stdout.jsonl) | 13,023,840 | [12,696,160, 13,351,520] | 116,166,656 | 146,083,840 | 126,189,568 |
| [2](evidence/q0-native/attempts/q0-r2/stdout.jsonl) | 13,023,839 | [12,696,159, 13,351,519] | 7,680,000 | 23,461,888 | 2,482,176 |
| [3](evidence/q0-native/attempts/q0-r3/stdout.jsonl) | 13,023,332 | [12,695,652, 13,351,012] | 7,905,280 | 24,526,848 | 2,498,560 |

All memory values are bytes. Run 1 already had 107,618,304 bytes in
the cgroup `file` channel before table registration. Runs 2 and 3
each had 4,096 bytes there. All three hit-inode cache checks found zero
resident pages. The `file` channel covers the cgroup's file-backed charge
and does not identify which file caused the difference. These are sample
values. Each whole-process comparison is **undecided** because the witness
and baseline cannot exclude unrelated frees or a missed peak.

## Proved or derived

The native and historical anchor reservation and held capacities are equal.
Both targets have 8-byte entry fields, key and COUNT values and group indices,
and the same 7/8 load rule. The requested old and new hash table allocations
each add 8 bytes on SSE2 relative to NEON. The simultaneous named native
table-and-vector terms are 70,320,160 and 140,574,752 bytes at the two group
counts, 16 bytes higher than on aarch64. The COUNT literal contributes
another 65,536 initialized bytes on either target at a full batch. The
reserved and held values have exact witnesses. The simultaneous allocation
inventory has a source derivation and lacks a direct witness.
[Native and aarch64 formula comparison](q0-native-preflight.md#native-int64--count-anchor)

For the validated file, the two footer payloads total 2,963,604 returned
bytes, including overlap. The exact ranges matched. The empty projection
and the recorded ranges match the derived absence of compressed column
pages, decoded column values and page dictionaries or codec scratch.
The executed tree excludes the Case M placeholder, and the result capacity
matches the 8-byte source value. This closes the direct checks for six
rows, including the conditional footer row. The 65,536-byte literal upper
term and 8-byte accumulator body remain undecided by this measurement.
[Source derivation and final ledger](q0-ledger.md#a-holders-accounting-and-bounds)

## Unknown

**Final tier: no bound.** The 23 ledger rows resolve to five derived and
matched, one conditional on the file and matched, three observed only,
two undecided and twelve missing. The observed and undecided holders are
kernel and external cgroup charge, process and allocator background,
collection, the COUNT literal, and the accumulator body. The missing rows
are listing metadata, local I/O and read-ahead, parser scratch, parsed footer
and indexes, schema, statistics, scan bookkeeping, in-flight batches,
expression administration, result bookkeeping, catalog/plan/runtime
objects, and error/cancellation paths. The final ledger gives the scope of
each finding. [Final ledger](q0-ledger.md#a-holders-accounting-and-bounds)

The following sized observations are ordered by the largest recorded value
for each named quantity. The quantities describe different scopes and
cannot be added. Each attempt remains separate.

| Observed-only row and sized witness | Run 1 | Run 2 | Run 3 |
| --- | ---: | ---: | ---: |
| Kernel and external cgroup charge, largest sampled `memory.current` | 146,083,840 | 23,461,888 | 24,526,848 |
| Process and allocator background, before-registration requested-live counter | 112,570 | 112,570 | 112,570 |
| Collector, requested storage for four observed batch slots | 160 | 160 | 160 |

The first row includes the whole cgroup and leaves per-file and per-owner
attribution open. The background row is a point sample of requested-live
bytes, with uncertainty of 131,072 bytes in each attempt. It leaves glibc
retained pages, stacks and the rest of the physical background open. The
collector value sizes slots only. Arrow Array 59.3.2 `record_batch.rs:224–231`
and Arrow Schema `schema.rs:179` give one thin schema pointer, a three-word
Vec and one row-count word, or 40 bytes per slot on this target. It leaves
the handed-off objects and potential collector growth open. These measured
observations cannot be used as independent predictions for these attempts.

The accepted retain rule assigns one charge through the last accountable
owner. Successful completion and pool unregistration do not establish
last-owner destruction or I/O teardown. No enforcement follows from the
three completions or the cgroup readings.

## Blocked

The schedule and closure completed with the authorized five attempts.
There is no run blocker. Whole-query admission remains unproved because
the missing, observed-only and undecided rows remain outside a complete
bound. The program stops here.
