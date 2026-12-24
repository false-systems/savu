# How long does the first Parquet read stay live?

[Research index](research.md) · [Original q0 ledger](q0-ledger.md) · [Reproduction](../experiments/q0-metadata/README.md)

**The replay can hold its raw footer copies in 2,439,316 bytes.**
In this case the decoder reads the trailer, then asks for the entire body.
Releasing its previous ranges at that point removed one 524,288-byte
copy from the peak. The parsed metadata alone still held considerably
more requested memory than the raw limit.

This is an exploratory replay of the metadata path. The earlier
[whole-query study](q0-result.md) remains closed and q0 still has
**no whole-query bound**. No SQL ran in this replay.

## Where the overlap comes from

The [saved planning record](clickbench-q0-plan.json) gives a file length of
14,779,976,446 bytes and a 524,288-byte metadata hint. All three native
attempts recorded the same two ranges in the same order
([first](evidence/q0-native/attempts/q0-r1/analysis.json),
[second](evidence/q0-native/attempts/q0-r2/analysis.json),
[third](evidence/q0-native/attempts/q0-r3/analysis.json)).
The end offsets are exclusive.

| Read | Start | End | Requested bytes |
| --- | ---: | ---: | ---: |
| Initial suffix | 14,779,452,158 | 14,779,976,446 | 524,288 |
| Metadata body | 14,777,537,122 | 14,779,976,438 | 2,439,316 |

The suffix includes the eight-byte trailer. The second read repeats
524,280 bytes of the first. The distinct file span is 2,439,324 bytes.
Two independent copies can therefore occupy more memory than the span.

**Source reading.** In DataFusion 55.2.0,
[the metadata fetch loop](https://github.com/apache/datafusion/blob/500744d5c25499055e3b2ca46b022bc425989203/datafusion/datasource-parquet/src/metadata.rs#L289-L343)
pushes the hinted range before requesting further ranges. In Parquet
59.3.2, `src/file/metadata/push_decoder.rs` lines 368–410, the decoder
parses the trailer, stores its length information and requests the entire
body when that range is unavailable. The staged buffers remain in
`PushBuffers` until cleared or dropped (`src/util/push_buffers.rs`
lines 96–115 and 166–169). The replay uses the same push decoder with
page indexes skipped. It replaces object-store I/O with verified bytes.

## What the budget covers

The [fixture](../experiments/q0-metadata/src/main.rs) charges the length
of each new boxed byte slice **before** copying. Aliases share one
charge through `Bytes::from_owner`. The owner drops the box before
returning the charge. The decoder must request exactly the saved body
range. Any other request stops the experiment.

- **Keep** leaves the suffix staged when copying the body. The two
  charges coexist, so their sum is 2,963,604 bytes.
- **Clear** calls `clear_all_ranges()` only after the decoder requests
  the complete body. It checks that the suffix owner released its
  charge before copying the body. With disjoint ownership intervals the
  larger length, 2,439,316 bytes, suffices.

Both policies read the same bytes. Each succeeded at the derived limit
and refused one byte below it before copying the body. The decoder
reported 99,997,497 rows, 226 row groups and 105 leaf columns in each
successful case. The checks do not compare every parsed field.
A modified footer was rejected by the replay wrapper.

## Requested allocations during decoding

The [meter](../experiments/q0-metadata/src/meter.rs) counts successful
Rust allocation layouts through the system allocator in a single-threaded
process. Values are deltas from just before decoder creation. The input
tail, budget object and command-line arguments already existed. The raw
copies are **included** in the layout totals. Do not add the columns.

| Policy | Peak charged raw bytes | Peak live layout bytes | At decoded return | After dropping decoder | After dropping metadata |
| --- | ---: | ---: | ---: | ---: | ---: |
| Keep | 2,963,604 | 12,943,538 | 12,943,370 | 9,979,494 | 0 |
| Clear | 2,439,316 | 12,419,210 | 12,419,042 | 9,979,494 | 0 |

[First replay](evidence/q0-metadata/meta-1.txt) · [Second replay](evidence/q0-metadata/meta-2.txt) · [Pinned dependencies](../experiments/q0-metadata/Cargo.lock) · [Checksums](evidence/q0-metadata/manifest.sha256)

Both invocations gave the same readings on x86-64 Linux, Rust 1.97.1,
in the development profile. Each case used a fresh process. Dropping
the decoder released all raw charges in both successful cases. The
metadata remained usable. Its `memory_size()` estimate was 9,886,275
bytes, 93,219 below the live layout delta after decoder drop. The two
methods count different things. That gap does not identify a missing
allocation or establish a correction factor.

## What remains open

This bound applies only to the fixture's charged copies, conditional on
the checked file geometry, range sequence and last-owner release. An
object store could use larger buffers, share a backing allocation or
retain another owner. A cancellation could leave a read in flight.
The fixture has no session cache, concurrent readers or page-index reads.

The meter counts a successful resize as a replacement. It misses internal
copying during reallocation, allocator overhead, stack use, kernel pages
and allocations outside the global Rust allocator. The observed peak
cannot serve as a promised upper bound for parser scratch or decoded
metadata. The next comparison should track the last raw owner through
the actual object store and the last decoded owner through cache eviction.
