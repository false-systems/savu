"""Experimental estimates for two fixed SQL ranges. All memory units are bytes."""
MIB = 1 << 20
SMALL, HEAVY = 32768, 131072
PHYSICAL = {SMALL: 64*MIB, HEAVY: 224*MIB}
LOGICAL = {SMALL: 48*MIB, HEAVY: 144*MIB}
ARMS = ("one", "two", "original", "credit", "logical", "reuse")
ORDER = [[ARMS[(i+j) % 6] for j in (0, 1, 5, 2, 4, 3)] for i in range(6)]


def decide(arm, size, live, baseline, probe, anon):
    # Occupied slots and pool reservations can lag a dispatch. Account for
    # every outstanding promise until the HTTP response has been received.
    _, _, slots, _, _, reserved, limit, *rest = probe
    if limit != 256*MIB:
        raise ValueError("unexpected pool limit")
    if arm in ("logical", "reuse"):
        promised = sum(LOGICAL[n] for n in live)
        if max(promised, reserved) + LOGICAL[size] > limit:
            return 0
    amount = PHYSICAL[size]
    if arm in ("credit", "reuse") and not (live or slots or reserved):
        # Only the first outstanding request can borrow against held pages.
        extra = min(probe[11]-baseline[0], anon-baseline[1])
        amount -= max(0, min(amount, extra)) // 2
    return amount
