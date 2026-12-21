"""One SQL waiter and one known permit lifetime per one-second window."""
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
WORKER_DIR = HERE.parent/"ahti-deficit"
sys.path.insert(0, str(WORKER_DIR))
from deficit import CAP, MASKS, MIB, PAGE, QUIET, SECOND, SPREAD, choose
from allowance import budget
from materialized import CEILING, CHUNK, INTERVAL
from sustained import AMOUNTS, SQL, WORKER

QUERY = AMOUNTS[SQL]
LIMIT = CEILING-MIB
PAD = 256*1024
FILE = 512*MIB
RETRY = 25_000
RUNWAY = 100_000
ARMS = ("once", "once_pad", "return", "return_pad")
# Each policy occupies every position once per four orders.
ORDERS = ((0, 1, 3, 2), (1, 2, 0, 3), (2, 3, 1, 0), (3, 0, 2, 1))
CONDITIONS = ((32, 0), (80, 200), (112, 450), (80, 0), (112, 200), (32, 450))


def plan(store):
    for i in range(12):
        gap, hold = CONDITIONS[(i+3*(store-1)) % 6]
        order = ORDERS[(i+2*(store-1)) % 4]
        yield gap, hold, tuple(ARMS[j] for j in order)


def background_mib(current, gap):
    return min(256, max(0, round((LIMIT-QUERY-FILE-current)/MIB)+gap))


def decide(arm, reply, after_return, remaining):
    """Only a just-completed guard response may cause a trim."""
    if arm not in ARMS:
        raise ValueError("unknown policy")
    if (reply[:3] != ["wait", SQL, 0] or remaining < RUNWAY or
            (after_return and not arm.startswith("return"))):
        return 0
    size = choose("page", QUERY-reply[3])
    return min(CAP, size+PAD) if size and arm.endswith("_pad") else size
