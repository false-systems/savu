# Boundary round 2: frozen predictions

Draft PR #15. Prospective conditions and arithmetic are in the
[derivation](boundary-round-2-derivation.md). No sampled run informed
this file, the checker or the order. Native plan/visibility probes use
16 rows per batch, 16 batches, target 8, and no allocation sampler or
allocator readings at pool callbacks.

## Envelope and resolution

The scheduled target is 8,192, batch count 16, one partition, no disk.
Both envelopes admit all input backings before the baseline. The low
envelope is `N=262144` with `B<=33554432`; the high envelope is
`N=4194304` with `B<=536870912`. T1–T3 use 16 disjoint backings at
`8N` per batch; T4 uses the full B for every slice. Both families
have the same unique input bytes at each N. Baseline input grants
`P0` are 34,603,008 and 537,919,488 bytes, including 1 MiB padding.

The pre-run comparison scale is the prior combined counter allowance
196,608 bytes (not a measurement of these runs). Require named C to
exceed **twice** that scale (393,216 bytes) for a resolved prediction.
Measure the actual baseline-plus-witness counter error for judgment.
Low T3 and T4 are frozen **expected undecided** for the allocator
comparison. Exact zero-grow and held-backing assertions still apply.

| Case | N | Actual B per batch | Named transient C | Positive query growth | Zero grow callbacks | Held result backing bytes | Input allocation owners in result | C resolvable at pre-run scale |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| T1 | 262144 | 2097152 | 2097152 | 0 | 16 | 8 | 0 | yes |
| T1 | 4194304 | 33554432 | 33554432 | 0 | 16 | 8 | 0 | yes |
| T2 all | 262144 | 2097152 | 2097152 | 0 | 16 | 8 | 0 | yes |
| T2 all | 4194304 | 33554432 | 33554432 | 0 | 16 | 8 | 0 | yes |
| T2 sparse | 262144 | 2097152 | 2129928 | 0 | 1 | 8 | 0 | yes |
| T2 sparse | 4194304 | 33554432 | 34078728 | 0 | 8 | 8 | 0 | yes |
| T3 | 262144 | 2097152 | 32776 | 0 | 0 | 33554432 | 16 | expected undecided |
| T3 | 4194304 | 33554432 | 524296 | 0 | 0 | 536870912 | 16 | yes |
| T4 | 262144 | 33554432 | 32776 | 0 | 0 | 33554432 | 1 | expected undecided |
| T4 | 4194304 | 536870912 | 524296 | 0 | 0 | 536870912 | 1 | yes |

In T3/T4 the bytes in the held column are original, not new. T4 must
return 16 aliased batch slices, each reporting the same allocation's
base address/capacity with its original offset, and retain the full
single allocation after source plan drop. That exact check is not
an allocator counter reading.

## Frozen sample selector and verdicts

`A0` and `P0` are captured after input, plan and runtime creation.
`H=allocator−A0`. Use the **first maximum H among complete ordinary
samples written between query_start and query_end**. Exclude baseline,
forced end, pool effects, and the held marker. Selection uses neither
predicted values nor a pool decrease: the previous growth-based rule
cannot locate a witness on a flat pool. The 5 ms sampler can miss a
short allocation; event writes and counter reads are not atomic.

For the selected H, `X=H−C`, `U=baseline error+witness error`. Compare
`[X−U,X+U]` with the unchanged **measured** interval [0,857782].
That interval is not an allowance for safety or a source-derived residual
bound. A fully contained interval supports the named comparison unless
the prediction is below the resolution floor. A wholly above interval
contradicts; a below-range sample is undecided because the transient may
have been missed. Overlap, no sample and low-resolution predictions
are undecided, not passes. Counter tolerances do not relax exact pool,
zero-grow, or held backing checks; a mismatch in either contradicts.
An incomplete run or refusal is partial with no peak claim. A torn
final record is preserved and only usable complete rows contribute.
An evidence error stops the schedule; a resolved shape contradiction
does not, and requires a separate post-hoc explanation.

## Authorized schedule and capacity

The first two attempts are the unchanged round-1 Int64 + COUNT anchor
at 1,000,000 and 2,000,000 groups. The original prediction and exact
reservation sequence, peak-query R=46,202,880/92,340,224, held bytes
16,777,216/33,554,432 and residual interval must all match under
the round-1 checker. Either failure stops before the shape schedule.
Then T1, T2 all, T2 sparse, T3, T4; low then high; three attempts
each. The frozen TSV lists all 32 attempts. Existing attempt
directories stop launch. No replacements, retries or tuning.

Each process has a dedicated 4 GiB cgroup with zero swap and a
300-second timeout. The 3 GiB pool and original 64 MiB, 250 ms
pressure guard are unchanged. For shape runs the sole positive
request is the input grant, at most 537,919,488, before input
construction. `PressurePool::try_grow` (Savu `pressure.rs` 308–322)
forwards zero-byte calls directly; the positive grant observes
headroom and checks `request <= remaining−margin−pending` with
saturation (`reserve_with,observe_status` 177–214). For the one request
pending is initially zero. The prior conservative planning
assumption of physical charge below 2 GiB yields a sufficient sum
of 2,147,483,648+67,108,864+537,919,488=2,752,512,000, below 4 GiB.
It is not a source guarantee, and unavailable/stale observations
can refuse anyway. Controls retain the older conservative cutoff
and setup/grant arithmetic, unchanged from round 1. The largest
named shape overlap is 536,870,912+34,078,728=570,949,640 bytes
before metadata and allocator retention; it is not a cgroup peak
bound or a prediction of peak process charge.
