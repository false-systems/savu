# Prospective follow-up on duplicate lookups

This schedule follows the [original contradiction](../postmortem.md).
Freeze this independent checker extension, the cases, forecasts and original
results locally before the next eight runs. Keep the first worker, source
versions, observer, invocation, grant calculation and isolation policy
identical. Use the same [witness and stop rules](../plan.md). Record the
unchanged worker grant and its misses separately. No retries, substitutions
or measured calibration. The revised model is compared on these traces,
without changing admission while testing the mechanism.

Use g+1 for hash capacity at each batch boundary and M+1 at the domain
ceiling. Use g and M for key and count capacities. These fixtures have
eight copies per key and a repeated last key in every batch. The last
replacement is now predicted for the first batch reaching at least 7b/8
groups. Keep the same two overlapping terms and fixed empirical allowance.
Require every observed reservation level, the direct output capacities,
allocation identities and order, callback intervals, work and total
coverage for both revised forecasts, correct output and isolation.

- Start with a new 749,991-group control. At the same scale, D equal to
  1,787, 1,788 and 1,793 should put COUNT growth in batches 447, 448 and
  449 around replacement in batch 448.
- Test 229,375, 229,376 and 229,377 groups at exactly eight rows per key,
  with the same batch size and D. The middle case should already require
  the larger table. Expect its pool peak to equal the plus-one case.
  The original dimensions-only work grant should be too small at equality.
- Independently test 114,688 groups at equality with 2,048 rows per batch.
  Expect another shortfall in the original work grant. No prediction of
  physical safety or exact whole-process high-water marks.

The original grant is still enforced on logical pool requests. Its possible
allocator overrun is precisely the behavior under study. The largest
corrected total is below the corresponding physical test limit in every
case. The 64 MiB test margin is separate from logical admission.
