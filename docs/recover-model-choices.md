# Re-cover continuation: choices before proof

The user's transfer decision supersedes the rejected byte-preserving branch.
Its old model and negative traces remain unchanged.
New work: recover-contract-spec, namespace ReCoverContract. Std only.

1. Factors are positive ratios n/d with d>0 and n≥d. This includes all four
   datasheet factors and k=1. Integers use denominator one. No floating point.
2. The exact envelope for integer holdings is h≤floor(nP/d)+s, equivalent to
   d*h≤n*P+d*s. Ledger charge is ceil(nP/d)+s. Rounding happens per consumer.
   Prove it never undercharges the rational quantity; excess is less than
   one byte per live consumer. This does not round the factor itself.
3. A finite registry assigns fixed factor/slack to each identity. Registration
   activates its zero-peak slot once and checks the full rounded ledger plus
   margin. Predetermined terms quantify over every possible assignment;
   registration cannot change them later. Empty start requires M≤L.
4. Peaks never decrease. Retired slots retain their historical peak but have
   zero live charge. Ordinary retirement requires held=0 as a hypothesis.
   Unregistration is not a substitute for that hypothesis.
5. Retain is a ledger no-op. The giver remains the accountable holder even
   if a physical reference is passed onward. Its attributed holdings, peak
   and charge remain unchanged until bytes are gone or re-covered.
6. Re-cover moves x bytes, 0≤x≤giver holdings, between distinct live consumers.
   Receiver target P'=max(P, ceil(d*(h+x-s)/n)); subtraction saturates at zero.
   Prove this is the smallest peak at least P satisfying its exact envelope.
   Its rise is P'-P, not the giver's peak or the transferred byte count.
7. The giver's peak remains unchanged. If its remaining holdings are zero,
   the same atomic candidate retires it and removes its entire rounded charge.
   Otherwise it stays live at its old peak. Test the complete candidate ledger.
   On refusal return the identical old state; retain applies. No commitment
   moves between identities. There is no intermediate observable release.
8. Environment moves do not change peaks. Safety remains conditional on
   holdings/background bounds. Administrative decisions preserve the envelope
   if it held before; arbitrary environment growth is not silently restricted.
9. Exact same-state reading, no observation-error premise hidden in the proof.
   Detection compares true charge to same-state live peak total. Extra rounded
   allowance is the sum of each live (rounded charge minus peak), plus margin.
10. Guard comparison models the source's saturating headroom arithmetic,
    freshness/availability gate, zero-request and infallible bypass separately.
    Counterexamples are an explicitly requested outcome of that comparison,
    not a claim that the new re-cover theorem failed.
11. Replay uses only committed traces. A missing per-call kernel observation,
    missing reservation-call stream or unobserved continuation remains unknown.
    No new experiment, reconstructed call stream or invented zeros.
12. Lean may use its standard logical foundations (propext, Quot.sound).
    A separate namespace dependency audit rejects all other axioms and proof
    placeholders. The older zero-dependency negative-result audit stays intact.

These are modelling choices, not adopted production behavior or a guarantee
that the measured residual tolerance is a contractual bound.
