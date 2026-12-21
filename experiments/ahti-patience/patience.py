"""Look for a second, larger opportunity while the same SQL request waits."""
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent/"ahti-sizing"))
from sizing import CEILING, FRESH, MIB, RUNWAY, SECOND, SQL, WORKER


def candidates(row, fill):
    """Only inspect the first continuous queue stall, ending at any grant."""
    if fill["opened"] is None:
        return []
    stop = fill["deadline"]
    start = max(fill["opened"], stop-2*SECOND)
    found = []
    for i, (at, _, _, reply) in enumerate(row["events"]):
        if at < start or not i:
            continue
        if at > stop-RUNWAY:
            break
        a, b, _, prev = row["events"][i-1]
        if (reply[1] == WORKER and (reply[0] == "yield" or i in row["attempts"])
                and a >= start and at-b <= FRESH and prev[:3] == ["wait", SQL, 0]
                and prev[3] >= 64*MIB):
            found.append((at, prev[3]))
        if found and (reply[0] == "admit" or i in row["attempts"]):
            break
    return found


WAITS = (0, 600, 900)  # milliseconds
FALLBACK = 850_000  # microseconds before scheduled truncation
SIZES = (384, 448, 512, 576)
LEVELS = (128, 192)
# Each store has all six orders. Each target has each order once across stores.
ORDERS = ((0, 600, 900), (900, 0, 600), (600, 900, 0),
          (600, 0, 900), (0, 900, 600), (900, 600, 0))


def plan(store):
    indices = ((0, 3, 1, 4, 2, 5), (2, 4, 0, 5, 1, 3))[store-1]
    return tuple(("alternate", (SIZES[i:]+SIZES[:i], LEVELS[(block+store-1) % 2], wait))
                 for block, order in enumerate(indices)
                 for i in [(block+2*(store-1)) % 4] for wait in ORDERS[order])
