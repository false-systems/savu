# Boundary round 2: results

Both anchor controls passed first. All 30 shape attempts completed
with zero positive operator growth and exact held-backing matches.
**All 30 allocator comparisons are undecided under the frozen rule.**
No interval contradicted the named prediction; none was wholly inside
the historical residual tolerance. No run was averaged, repeated,
replaced, or tuned.

## Provenance and controls

Draft PR #15 starts from PR #14 at `051eabe`. Commit
`d797582a6c023c1f37c1dcad4f69328f7571aa84` was pushed and confirmed
before launch. The [launch record](evidence/boundary-round-2/launch.txt)
records the remote commit and the digest of the [39-entry freeze
manifest](evidence/boundary-round-2/freeze.sha256). Host and native
binary checks passed at launch. The native anchor matched the original
round-1 binary hash. All frozen entries still match. The one
[scheduled order](evidence/boundary-round-2/preflight/schedule.tsv)
completed; each process and checker exit was zero and all 32 offline
verdict replays were byte-identical. No trace recorded a refused
callback. The fixtures have no file scan or public workload query;
results apply only to in-memory operator paths.

The unchanged round-1 checker required the full anchor reservation
sequence, the primary interval, exact peak reservation and held
capacity, and no spill. Both controls matched. All bytes are integers.

| Attempt | Witness R | Witness H | X interval | Peak query R | Held bytes | Verdict |
|---|---:|---:|---|---:|---:|---|
| [control-1000000](evidence/boundary-round-2/control-1000000/analysis.json) | 31522816 | 70633487 | [116735, 509951] | 46202880 | 16777216 | supported |
| [control-2000000](evidence/boundary-round-2/control-2000000/analysis.json) | 62980096 | 140888094 | [116750, 509966] | 92340224 | 33554432 | supported |

## Primary comparison: every shape attempt

`H` is the whole-process allocator change from the input baseline, not
an isolated allocation count. `C` is the frozen named simultaneous
payload. `X=H−C`; each interval uses `U=196608` bytes, the actual sum of
both reading bounds in every witness. The witness is the first maximum
ordinary H between the query markers; the row number is in raw stdout.
This is not a continuous maximum. The adjusted pool was zero at every
ordinary sample in the scored window, so the old growth-based selector
would not distinguish a witness.

| Attempt | Raw line | C | H | X interval | Allocator verdict |
|---|---:|---:|---:|---|---|
| [t1-262144-r1](evidence/boundary-round-2/t1-262144-r1/analysis.json) | 12 | 2097152 | 2105965 | [-187795, 205421] | undecided |
| [t1-262144-r2](evidence/boundary-round-2/t1-262144-r2/analysis.json) | 15 | 2097152 | 2105917 | [-187843, 205373] | undecided |
| [t1-262144-r3](evidence/boundary-round-2/t1-262144-r3/analysis.json) | 15 | 2097152 | 2105917 | [-187843, 205373] | undecided |
| [t1-4194304-r1](evidence/boundary-round-2/t1-4194304-r1/analysis.json) | 8 | 33554432 | 33566415 | [-184625, 208591] | undecided |
| [t1-4194304-r2](evidence/boundary-round-2/t1-4194304-r2/analysis.json) | 8 | 33554432 | 33566415 | [-184625, 208591] | undecided |
| [t1-4194304-r3](evidence/boundary-round-2/t1-4194304-r3/analysis.json) | 8 | 33554432 | 33566415 | [-184625, 208591] | undecided |
| [t2-all-262144-r1](evidence/boundary-round-2/t2-all-262144-r1/analysis.json) | 11 | 2097152 | 2076095 | [-217665, 175551] | undecided |
| [t2-all-262144-r2](evidence/boundary-round-2/t2-all-262144-r2/analysis.json) | 11 | 2097152 | 2076095 | [-217665, 175551] | undecided |
| [t2-all-262144-r3](evidence/boundary-round-2/t2-all-262144-r3/analysis.json) | 11 | 2097152 | 2076095 | [-217665, 175551] | undecided |
| [t2-all-4194304-r1](evidence/boundary-round-2/t2-all-4194304-r1/analysis.json) | 15 | 33554432 | 33500086 | [-250954, 142262] | undecided |
| [t2-all-4194304-r2](evidence/boundary-round-2/t2-all-4194304-r2/analysis.json) | 15 | 33554432 | 33500086 | [-250954, 142262] | undecided |
| [t2-all-4194304-r3](evidence/boundary-round-2/t2-all-4194304-r3/analysis.json) | 15 | 33554432 | 33500086 | [-250954, 142262] | undecided |
| [t2-sparse-262144-r1](evidence/boundary-round-2/t2-sparse-262144-r1/analysis.json) | 9 | 2129928 | 2075491 | [-251045, 142171] | undecided |
| [t2-sparse-262144-r2](evidence/boundary-round-2/t2-sparse-262144-r2/analysis.json) | 9 | 2129928 | 2075491 | [-251045, 142171] | undecided |
| [t2-sparse-262144-r3](evidence/boundary-round-2/t2-sparse-262144-r3/analysis.json) | 9 | 2129928 | 2075491 | [-251045, 142171] | undecided |
| [t2-sparse-4194304-r1](evidence/boundary-round-2/t2-sparse-4194304-r1/analysis.json) | 22 | 34078728 | 34027645 | [-247691, 145525] | undecided |
| [t2-sparse-4194304-r2](evidence/boundary-round-2/t2-sparse-4194304-r2/analysis.json) | 22 | 34078728 | 34027645 | [-247691, 145525] | undecided |
| [t2-sparse-4194304-r3](evidence/boundary-round-2/t2-sparse-4194304-r3/analysis.json) | 21 | 34078728 | 34027645 | [-247691, 145525] | undecided |
| [t3-262144-r1](evidence/boundary-round-2/t3-262144-r1/analysis.json) | 7 | 32776 | 11244 | [-218140, 175076] | undecided |
| [t3-262144-r2](evidence/boundary-round-2/t3-262144-r2/analysis.json) | 7 | 32776 | 11244 | [-218140, 175076] | undecided |
| [t3-262144-r3](evidence/boundary-round-2/t3-262144-r3/analysis.json) | 7 | 32776 | 11244 | [-218140, 175076] | undecided |
| [t3-4194304-r1](evidence/boundary-round-2/t3-4194304-r1/analysis.json) | 7 | 524296 | 469223 | [-251681, 141535] | undecided |
| [t3-4194304-r2](evidence/boundary-round-2/t3-4194304-r2/analysis.json) | 7 | 524296 | 469223 | [-251681, 141535] | undecided |
| [t3-4194304-r3](evidence/boundary-round-2/t3-4194304-r3/analysis.json) | 7 | 524296 | 469223 | [-251681, 141535] | undecided |
| [t4-262144-r1](evidence/boundary-round-2/t4-262144-r1/analysis.json) | 7 | 32776 | 12989 | [-216395, 176821] | undecided |
| [t4-262144-r2](evidence/boundary-round-2/t4-262144-r2/analysis.json) | 7 | 32776 | 12989 | [-216395, 176821] | undecided |
| [t4-262144-r3](evidence/boundary-round-2/t4-262144-r3/analysis.json) | 13 | 32776 | 12470 | [-216914, 176302] | undecided |
| [t4-4194304-r1](evidence/boundary-round-2/t4-4194304-r1/analysis.json) | 7 | 524296 | 470968 | [-249936, 143280] | undecided |
| [t4-4194304-r2](evidence/boundary-round-2/t4-4194304-r2/analysis.json) | 7 | 524296 | 470968 | [-249936, 143280] | undecided |
| [t4-4194304-r3](evidence/boundary-round-2/t4-4194304-r3/analysis.json) | 7 | 524296 | 470968 | [-249936, 143280] | undecided |

All intervals overlap zero; their upper endpoints are within the upper
tolerance. The six low T3/T4 comparisons were already expected
undecided because the predicted payload is below the resolution floor.
The other 24 also stayed undecided: a payload larger than counter
uncertainty does not make the **residual** separable from the lower edge
of [0,857782]. Nominal X ranges from −55073 to +11983 bytes. The
new operator witnesses do not show the approximately 313,000-byte
nominal residual seen in these two anchors, and do not justify
attributing the difference to a particular runtime or margin term.
No tolerance was changed. There is no contradicted prediction needing
a separate post-mortem.

## Exact pool and result checks: every shape attempt

Every peak pool entry below equals the admitted input baseline, not an
operator grant. COUNT registers and unregisters once, and its
fallible zero-byte callbacks match the predicted number of input
updates. Filter has no query callbacks. The separate input grant
stayed live through handoff and returned after the held output was
dropped. “Aliases” counts batches whose base address, capacity and
offset matched the source. “Held H” is signed whole-process change
after dropping the source plan while keeping the result. A negative
H is not negative allocation: baseline input has disappeared in the
COUNT cases, and plan metadata can disappear in the alias cases.
Cgroup columns are absolute readings; the ordinary maximum and held
reading are separate observations, not whole-run peaks.

| Attempt | Full pool max | Zero calls | Held backing bytes | Allocations | Alias batches | Held H | Ordinary cgroup max | Held cgroup |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| t1-262144-r1 | 34603008 | 16 | 8 | 1 | 0 | -33551639 | 39673856 | 5787648 |
| t1-262144-r2 | 34603008 | 16 | 8 | 1 | 0 | -33551639 | 39596032 | 6238208 |
| t1-262144-r3 | 34603008 | 16 | 8 | 1 | 0 | -33551639 | 39641088 | 6017024 |
| t1-4194304-r1 | 537919488 | 16 | 8 | 1 | 0 | -536868152 | 575508480 | 4362240 |
| t1-4194304-r2 | 537919488 | 16 | 8 | 1 | 0 | -536868152 | 575586304 | 4157440 |
| t1-4194304-r3 | 537919488 | 16 | 8 | 1 | 0 | -536868152 | 575442944 | 5115904 |
| t2-all-262144-r1 | 34603008 | 16 | 8 | 1 | 0 | -33615008 | 39665664 | 5783552 |
| t2-all-262144-r2 | 34603008 | 16 | 8 | 1 | 0 | -33615008 | 39641088 | 6017024 |
| t2-all-262144-r3 | 34603008 | 16 | 8 | 1 | 0 | -33615008 | 39817216 | 6193152 |
| t2-all-4194304-r1 | 537919488 | 16 | 8 | 1 | 0 | -536931615 | 576004096 | 5033984 |
| t2-all-4194304-r2 | 537919488 | 16 | 8 | 1 | 0 | -536931615 | 576110592 | 5070848 |
| t2-all-4194304-r3 | 537919488 | 16 | 8 | 1 | 0 | -536931615 | 576028672 | 4968448 |
| t2-sparse-262144-r1 | 34603008 | 1 | 8 | 1 | 0 | -33615759 | 39903232 | 6021120 |
| t2-sparse-262144-r2 | 34603008 | 1 | 8 | 1 | 0 | -33615759 | 39645184 | 6279168 |
| t2-sparse-262144-r3 | 34603008 | 1 | 8 | 1 | 0 | -33615759 | 39641088 | 6275072 |
| t2-sparse-4194304-r1 | 537919488 | 8 | 8 | 1 | 0 | -536932423 | 576237568 | 5361664 |
| t2-sparse-4194304-r2 | 537919488 | 8 | 8 | 1 | 0 | -536932423 | 576192512 | 5566464 |
| t2-sparse-4194304-r3 | 537919488 | 8 | 8 | 1 | 0 | -536932423 | 576425984 | 5132288 |
| t3-262144-r1 | 34603008 | 0 | 33554432 | 16 | 16 | -55651 | 37756928 | 37527552 |
| t3-262144-r2 | 34603008 | 0 | 33554432 | 16 | 16 | -55651 | 37601280 | 37601280 |
| t3-262144-r3 | 34603008 | 0 | 33554432 | 16 | 16 | -55651 | 37801984 | 37556224 |
| t3-4194304-r1 | 537919488 | 0 | 536870912 | 16 | 16 | -55778 | 542543872 | 542576640 |
| t3-4194304-r2 | 537919488 | 0 | 536870912 | 16 | 16 | -55778 | 542507008 | 542576640 |
| t3-4194304-r3 | 537919488 | 0 | 536870912 | 16 | 16 | -55778 | 542461952 | 542461952 |
| t4-262144-r1 | 34603008 | 0 | 33554432 | 1 | 16 | -53906 | 37707776 | 37474304 |
| t4-262144-r2 | 34603008 | 0 | 33554432 | 1 | 16 | -53906 | 37560320 | 37560320 |
| t4-262144-r3 | 34603008 | 0 | 33554432 | 1 | 16 | -53906 | 37580800 | 37318656 |
| t4-4194304-r1 | 537919488 | 0 | 536870912 | 1 | 16 | -54033 | 542728192 | 542818304 |
| t4-4194304-r2 | 537919488 | 0 | 536870912 | 1 | 16 | -54033 | 542732288 | 542470144 |
| t4-4194304-r3 | 537919488 | 0 | 536870912 | 1 | 16 | -54033 | 542502912 | 542527488 |

## What the envelope did and did not establish

T1, T2-all and T2-sparse each held a fresh 8-byte COUNT result in all
six attempts; none of those results kept the admitted input backing.
In every T3 attempt, the 16 returned batches held 16 original
allocations. In every T4 attempt, 16 returned slices referred to one
allocation at their original offsets after the plan owner was gone.
The common backing was 33,554,432 bytes at low N or 536,870,912 bytes at
high N. Each slice was an owner of the whole backing and the last
returned slice retained it until output destruction. This is direct
buffer identity/capacity evidence and source ownership reasoning, not
a demonstration that the allocator or kernel returned those bytes.

The observations are **consistent with a batch-count bound on named
operator temporaries**: the source predicts one current predicate
and/or literal term and the recorded intervals do not contradict it.
The allocator comparisons did not establish that bound for whole
process growth. A per-batch `(N,B)` cap is not a cap for all live
owners: T3 retains 16 distinct backings here, while T4's result
retains one shared backing because that sharing was part of the
fixture. The batch count M, ownership and aliasing policy, result
collection, expression/runtime metadata, and allocator/cgroup
behavior are additional terms or assumptions. No safety margin,
admission formula, public query coverage or file-backed result follows.

Preparation verified five tiny, unsampled Linux plans; native Clippy
passed; three pure checker tests passed and the deliberate comparison
fault failed. The freeze and earlier manifests are unchanged.

The repository gate stopped before executing any task at closure
commit `018ec7a`. Its input validator requires the new
`crates/savu/examples/support/boundary_round2_case.rs` to be listed in
both the existing `input-consumer` and `retained-query` tasks because
they already declare neighboring support files. The gate contract and
lock are in the freeze manifest; neither was altered and the gate
was not retried. The draft carries the complete schedule evidence,
not an exact-commit gate pass.
