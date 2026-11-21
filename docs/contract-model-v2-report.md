# Peak-commitment contract v2: model choices before proof

Stage 3 preparation. No v2 theorem has been proved yet.
Stages 1 and 2 are closed. No measurement is planned for this stage.
New work lives in peak-contract-spec and namespace PeakContractV2.
Existing Lean files, admission logic and adapter stay unchanged.

## Ambiguities and choices, recorded before proof

1. **Consumer and identity.** Use a finite set of registered units of work.
   Each slot registers at most once. Its factor and slack stay fixed.
   Retired slots keep historical peak data but contribute zero live charge.
2. **Bytes and factors.** Bytes are natural numbers. First check the
   nonnegative integer-factor subdomain, with k at least one. This is enough
   to refute a universal scaling claim if it fails here. It is not a rounding
   scheme for the rational datasheet factors, nor a completed rational model.
3. **Allowance.** Registration adds s to live charge at P=0 and checks the
   full ledger plus margin against the limit. No uncharged registration slack
   is assumed. Start requires M≤L.
4. **Peak grant.** A grant increases P only after the full scaled-charge
   check. No ordinary release lowers P. Retirement requires zero holdings
   and removes the consumer's entire live kP+s charge. Historical P remains.
5. **Environment.** Growth, shrink and background are environment moves.
   The envelope is an explicit state hypothesis, not a silent restriction
   on the environment. Unregistered slots hold nothing; background≤M.
6. **Reading.** Exact true charge in the same state. No stale comparison,
   physical-counter error or conversion from allocated to charged bytes.
7. **Transfer.** The text says memory moves with its commitment atomically.
   Check its literal byte-preserving meaning first: move all sender holdings
   and its P bytes of commitment to an already registered receiver. The
   sender then retires empty in that atomic action; its historical P does
   not decrease. The receiver adds the transferred P to its peak. Both
   registered factors/slacks stay unchanged. There is no extra grant check
   stated for transfer. Do not silently add one.
8. **Transfer alternatives not selected.** Re-price at the receiver's factor,
   carry the sender's charge/factor as a separate ownership unit, or retain
   the sender's commitment until the memory disappears. The text permits
   the last approach, but also purports to permit atomic movement. Proving
   only the retain branch would not prove the whole stated rule.
9. **Retirement inside transfer.** Memory is moved first within the atomic
   action, so the sender is empty when retired. Ordinary retirement still
   requires empty holdings before it. This is not retirement while leaving
   memory unowned; all moved bytes belong to the receiver.
10. **Scope of the first check.** Test authorization and transfer-envelope
    preservation on that rule before completing a general scaling model.
    If either universal obligation is false, preserve the concrete trace
    and stop. Do not add a compatibility condition and call the original
    statement proved.

## Planned obligations

- Reachable states from M≤L satisfy sum of live (kP+s)+M≤L.
- Reachable states with the envelope have true charge≤L.
- Same-state detection relative to unscaled live P has debt bounded by
  sum of live ((k-1)P+s)+M.
- Empty retirement returns exactly the retired live kP+s charge.
- The stated transfer rule preserves the envelope.
- Only after these checks: model the present guard and compare it.

No empirical datasheet residual is assumed proved. Any eventual safety result
would be conditional on actual consumer and background bounds.

## What is still unknown

Whether the literal transfer rule satisfies these obligations is pending.
Rational factors, a complete general model, present-guard comparison and
Stage 4 replay have not been implemented or proved.
