"""One opportunity to discard at most 128 MiB of disposable scratch."""
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent/"ahti-progressive"))
from progressive import LEAD, MIB, SECOND, patience
from sustained import AMOUNTS, SQL

ARMS = ("fixed", "chunk", "page")
PAGE = 4096
CAP = 128*MIB
MASKS = ((4, 5, 6, 7), (0, 3), (8, 11, 12, 13, 14, 15))
QUIET = 15
SPREAD = 5
TRIES = 30


def plan(store):
    labels = dict(zip(patience.WAITS, ARMS, strict=True))
    return tuple((policy, (sizes, target, labels[slot]))
                 for policy, (sizes, target, slot) in patience.plan(store))


def shortage(events, at):
    """Call under the dispatcher lock. A later grant invalidates any refusal."""
    for _, end, _, reply in reversed(events):
        if not 0 <= at-end <= patience.FRESH or reply[0] == "admit":
            return None
        if reply[:2] == ["wait", SQL]:
            return AMOUNTS[SQL]-reply[3] if reply[2] == 0 else None
    return None


def choose(arm, gap):
    if arm == "fixed":
        return CAP
    unit = {"chunk": 64*MIB, "page": PAGE}[arm]
    if gap is None or not 0 < gap <= CAP:
        return 0
    return (gap+unit-1)//unit*unit
