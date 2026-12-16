"""Balanced comparisons on this host's eight physical cores."""
SERVER = (4, 5, 6, 7)
DRIVER = (1, 2)
SIBLINGS = (9, 10, 12, 13, 14, 15)
MASKS = (SERVER, DRIVER, SIBLINGS)
HZ = 100
MAX_BUSY = 10
BLOCKS = 8
ATTEMPTS = 3


def schedule():
    for block in range(1, BLOCKS+1):
        mixes = ("heavy", "mixed") if block % 2 else ("mixed", "heavy")
        for mix in mixes:
            # Balance order independently of whether a pair starts the block.
            size_first = (block % 4 in (1, 2)) == (mix == "heavy")
            yield block, mix, ("size", "reuse") if size_first else ("reuse", "size")


def background(start, end):
    """Approximate competing work as a percent of capacity in each CPU set."""
    values = []
    for i, mask in enumerate(MASKS):
        ticks, busy = [b-a for a,b in zip(start["ticks"][i], end["ticks"][i], strict=True)]
        if ticks <= 0 or busy < 0:
            raise ValueError("CPU accounting failed")
        own = 0 if i == 2 else (end["owned_us"][i]-start["owned_us"][i])*HZ/1e6
        values.append(100*max(0, busy-own)/ticks)
    return values
