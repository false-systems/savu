"""Two independent stores. Six complete blocks on each store."""
from itertools import permutations
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
ALLOWANCE = HERE.parent / "ahti-allowance"
sys.path.insert(0, str(ALLOWANCE))
from allowance import CEILING, CHUNK, LOAD, MIB, WRITER
from sustained import AMOUNTS, SECOND, SQL, WORKER

SIZES = (512, 576, 640, 704)
ARMS = ("strict", "once", "timed")
FRESH = 100_000
RUNWAY = 750_000
# Each ordering occurs once per store. Each target occurs three times
# in each refill position per arm across the two stores.
ORDERS = tuple(permutations(ARMS))
BLOCKS = (((0, 0), (3, 1), (4, 3), (2, 2), (5, 0), (1, 1)),
          ((4, 2), (1, 3), (2, 1), (5, 0), (0, 2), (3, 3)))


def plan(store):
    return tuple(("alternate", (SIZES[i:] + SIZES[:i], arm))
                 for order, i in BLOCKS[store-1] for arm in ORDERS[order])
