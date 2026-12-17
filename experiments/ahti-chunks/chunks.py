"""Balanced comparisons of allocation size and arrival time."""
from pathlib import Path
import sys

COOP = Path(__file__).resolve().parents[1]/"ahti-coop"
sys.path.insert(0, str(COOP))
from cooperation import HOLD, MAPPING, SWITCH

ARMS = {
    "late_whole": (SWITCH, 1),
    "late_chunks": (SWITCH, 3),
    "start_whole": (0, 1),
    "start_chunks": (0, 3),
}


def schedule():
    # Each treatment occupies each position and follows each other one once.
    names = list(ARMS)
    for i in range(4):
        for j in (0, 1, 3, 2):
            yield i+1, names[(i+j) % 4]


def portions(arm):
    _, count = ARMS[arm]
    for i in range(count):
        yield MAPPING//count, HOLD*(i+1)//count - HOLD*i//count
