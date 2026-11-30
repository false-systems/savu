# Boundary map: round 1

All six steps held under the frozen, conditional arithmetic at 1000000 and
2000000 groups. Each step has three completed attempts per size. The two anchor
controls also passed. No spill, refusal, kill, replacement or retry occurred.
The [result report](boundary-round-1-result.md) lists every attempt separately.

“Held” means that exact witness reservation, the error-bounded container
comparison, largest query reservation and retained output-buffer capacity
matched their frozen predictions. It does not mean OOM protection, a complete
allocation inventory, or proof of a contractual step.

Here b is the old table bucket count at its last doubling and n=8192.
R is reservation above the input baseline. The frozen source index and every
formula are in the [derivation](boundary-round-1-derivation.md). Source mechanisms
below are read from that index; arithmetic consequences are inferred; run
counts and comparisons are observed.

| Axis | Step taken | Held or broke | Observed boundary and source reason |
|---|---|---|---|
| S1: spill context | Enable temporary files; forbid actual spill within the step | Held, 6/6 | R at growth adds 7b/2; peak query R adds 4G. Named-container prediction and result capacity stay unchanged. All six spill counts are zero. Source T adds a reservation allowance without requiring a spill. Actual spilling remains outside the result. |
| S2: nullability | Declare Int64 nullable; replace group zero with NULL | Held, 6/6 | Tested growth R is unchanged. Output adds 125056 bytes at 1M and 250048 at 2M. Source P keeps a separate null index and constructs a validity bitmap on output. Declaration-only without null data has anchor arithmetic by source; it received one tiny path check, no large run. |
| S3: key width | Int64 becomes Int32 | Held, 6/6 | Growth R and peak query R each fall by 4b. Held buffers also fall by 4b. The container forecast falls by 4b. Source P/H keeps the same 16-byte table entry while shrinking the key vector. |
| S4: key count | Two non-null Int64 keys | Held conditionally, 6/6 | Growth R is 38b+16n−192; held buffers are 24b. Source F/M/Q selects column-key storage, adds hashes/scratch, and uses a different reported-table counter. Full-hash collision state remains an unproved condition. |
| S5: aggregate set | COUNT plus AVG(non-null Float64) | Held, 6/6 | Growth R adds 16b+48. The container forecast adds 16b. Held buffers add 8b. Source V/U/E gives two AVG state vectors, two reported Vec headers and one retained AVG output allocation. |
| S6: combined shape | Int64/Int32 keys; COUNT, SUM(Int64), AVG(Float64) | Held conditionally, 6/6 | The multi-key branch formula predicted the combined case without using S4 or S5 measurements. Every comparison below matched. Collision freedom remains unproved. |

There is no contradicted quantity and therefore no measured break magnitude or
contradiction post-mortem. A separate **source edge** remains: b and n alone do
not determine multi-key collision-list and comparison-buffer storage. Successful
forecasts under the stated condition do not remove that edge.

## Combined prediction and observations

S6 substitution from the frozen source formula:

* Growth R = 58b+16n−144.
* Named containers at table overlap = 95b+24n+16.
* Peak query R = 72b+16n−144.
* Held result buffers = 36b.

H is whole-process allocator growth, not isolated container bytes. The combined
baseline/witness counter uncertainty is 196608 bytes in each run. “Container
comparison” tests H minus predicted containers against the frozen measured
tolerance [0,857782], including that uncertainty. It does not directly read
the private hash-table allocation.

| Attempt | Predicted R | Observed R | Predicted containers | Observed H | Peak query R: predicted=observed | Held buffers: predicted=observed | Container comparison |
|---|---:|---:|---:|---:|---:|---:|---|
| S6 1M r1 | 60948336 | 60948336 | 99811344 | 100252978 | 75628400 | 37748736 | Supported |
| S6 1M r2 | 60948336 | 60948336 | 99811344 | 100252978 | 75628400 | 37748736 | Supported |
| S6 1M r3 | 60948336 | 60948336 | 99811344 | 100252978 | 75628400 | 37748736 | Supported |
| S6 2M r1 | 121765744 | 121765744 | 199426064 | 199867762 | 151125872 | 75497472 | Supported |
| S6 2M r2 | 121765744 | 121765744 | 199426064 | 199867762 | 151125872 | 75497472 | Supported |
| S6 2M r3 | 121765744 | 121765744 | 199426064 | 199867762 | 151125872 | 75497472 | Supported |

## Is the rule additive?

**The single steps and S6 are consistent with the frozen, branch-specific
additive inventory.** The changed vector widths and accumulator state can be
added once the correct key-storage implementation and its bookkeeping terms
are selected. S6 supplies a combined check, not an average of single-axis runs.

A rule that only adds scalar widths to the anchor is insufficient. Multi-key
storage adds a hash vector and scratch storage, changes table accounting by
192 bytes, and can allocate collision lists. AVG reports 48 header bytes and
keeps fewer vectors at handoff than during accumulation. S1 reserves space
that need not be allocated. Those terms must be explicit.

No additive rule for all process growth was established. The residual differs
by shape. The leading container/growth-reservation ratios derived from source
are 67/30 for the anchor, 2 for S1, 67/30 for S2, 63/26 for S3, 75/38 for S4,
83/46 for S5 and 95/58 for S6. Finite-size ratios include the frozen constants.
These are growth-event ratios, not ratios to the later reservation peak and
not whole-process safety factors.

## Limits of this map

The results are limited to the named synthetic data order, two sizes, batch
bound, platform and pinned versions. Sampling can miss events. Actual spill,
other hash collision patterns and a source bound on residual process growth
remain unknown. Partial/Final modes, several partitions, strings, non-grouped
aggregates, filters, top-k, joins and sorts are outside the round.
The four existing datasheets and all admission modes remain unchanged.

## Round 2: in-memory filter and scalar COUNT

The two anchor controls passed. Every shape case ran three times at
each batch envelope; the [result report](boundary-round-2-result.md)
lists each attempt. “Held” below refers only to the exact pool and
backing predictions. No shape had a resolved allocator comparison.

| Shape | Exact checks that held | Whole-process transient comparison |
|---|---|---|
| T1: COUNT without filter | 6/6; zero positive query growth; fresh 8-byte result | 0 supported, 0 contradicted, 6 undecided |
| T2 all: zero-column filter + COUNT, bypass | 6/6; zero positive growth, 16 zero-byte COUNT callbacks; fresh 8-byte result | 0 supported, 0 contradicted, 6 undecided |
| T2 sparse: zero-column filter + COUNT, coalesced | 6/6; zero positive growth, one low or eight high zero-byte COUNT callbacks; fresh 8-byte result | 0 supported, 0 contradicted, 6 undecided |
| T3: standalone filter, owned batches | 6/6; no query pool callbacks; 16 distinct retained backings, no new values backing | 0 supported, 0 contradicted, 6 undecided (3 expected) |
| T4: standalone filter, shared backing | 6/6; no query pool callbacks; 16 aliases kept one full backing alive after source plan drop | 0 supported, 0 contradicted, 6 undecided (3 expected) |

The source terms are consistent with bounding the named transient
buffers as a number of batches: one current predicate/remainder or
COUNT literal, not an accumulator that grows with total input rows.
The measured intervals do not establish a whole-process bound. The
reservation stayed flat, but input bytes and result ownership were
real. Per-batch `N,B` does not bound the number or sharing of retained
backings, collector metadata, expression/runtime overhead or physical
retention. T4's single full allocation was retained until its last
result slice dropped, not until a pool event. That allocation was
33,554,432 or 536,870,912 bytes, depending on the envelope. No
conclusion covers a file scan, public query, or a new admission mode.
