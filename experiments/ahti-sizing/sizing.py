"""Cross background charge, file size and mapping policy on two stores."""
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "ahti-backfill"))
from backfill import ALLOWANCE, AMOUNTS, CEILING, FRESH, LOAD, MIB, RUNWAY, SECOND, SQL, WORKER

SIZES = (384, 448, 512, 576)
BACKGROUNDS = (128, 192, 256)
ARMS = ("large", "small_extra", "adaptive", "small_all")
# Two blocks at each level per store. Each level gets all four file
# rotations and all four balanced scheduling orders across stores.
BLOCKS = (((0, 0), (1, 1), (2, 2), (1, 3), (2, 0), (0, 1)),
          ((2, 3), (0, 2), (1, 0), (0, 3), (1, 2), (2, 1)))


def plan(store):
    return tuple(("alternate", (SIZES[i:]+SIZES[:i], BACKGROUNDS[level],
                                 ARMS[(i+level+offset) % 4]))
                 for level, i in BLOCKS[store-1] for offset in (0, 1, 3, 2))
