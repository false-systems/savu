# Stage 4 replay boundary, fixed before analysis

No new measurements. Canonical inputs are committed stdout logs with memory
samples, plus experiment members of gap-raw, batch-raw and group-state-raw
archives. Derived concatenations/summaries are not separate attempts. Tiny
unsampled checks and deliberate parser-fault fixtures are excluded and listed.
Read every canonical trace, including malformed and partial ones.

Three comparisons:
1. Present guard: reproduce recorded pool decisions where exposed. No exact
   call-time cgroup observation is recorded in pool-effect data, so numerical
   available room and peak observed-plus-pending charge remain unknown.
   A successful TryGrow establishes acceptance on that actual path, not a new
   simulation under invented kernel observations. Infallible Grow is labelled
   a bypass, not a tested headroom decision.
2. Plain ledger benchmark: query current reservation R, plus fixed input
   baseline P0 and recorded margin M, checked against recorded limit L.
   This is the unscaled, releasing-reservation comparison, not the new kept-
   peak contract and not an OOM claim.
3. Datasheet benchmark: ceil(k*P), P the largest successful query reservation
   so far, plus P0 and M. Keep P through the whole observed window, including
   unregistration and output holding. No retirement is inferred.

The prior user-approved cost comparison excludes the residual tolerance from
the factor. Accordingly the numerical benchmark uses explicit s=0, **not a
claim that unknown slack is zero**. Report remaining admissible s at the
largest charge, and counter samples exceeding the factor-only charge.
The deployable rule still needs a justified s. No value is selected here.

Queries without a matching datasheet or without recorded calls have unknown
decision replay. Do not reconstruct requests from periodic reservation samples.
Do not infer completion beyond a refusal, kill or deliberate cancellation.
For complete unchanged paths, say only that all recorded requests pass the
benchmark. Changed scheduling and unrecorded future behavior are not proved.

H is whole-process allocator growth above its own baseline. Compare charge
and H at each recorded allocator reading after that baseline. Point excess
and excess beyond the sum of counter bounds are separate. Peak comparisons
are independent observed maxima, not simultaneous or continuous peaks.
Pool-effect and periodic streams are sequential, not atomic; their clocks
have different origins. No cross-clock timestamp subtraction.

The numerical ledger replay covers query execution after input setup.
Input P0 is conservatively kept throughout this window. It is a fixture
reservation, not proof of all input/process charge. Setup and actual retirement
are not counterfactually replayed. Older missing call streams remain unknown
even when their sampled peaks or source-predicted sequence are available.

The older `ObservedPool::try_grow` logs only calls numbered below eight;
`shrink` delegates without logging (admission_boundary.rs, 73–91).
These prefix lines are counted, not mistaken for a complete event stream.
Charge comparisons after a benchmark's first refusal describe the recorded
path only, not the changed execution that refusal would cause.
