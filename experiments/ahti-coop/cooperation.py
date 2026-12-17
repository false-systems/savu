"""One fixed SQL estimate and a competing allocation, with a bounded drain."""
from pathlib import Path
import sys

PRESSURE = Path(__file__).resolve().parents[1]/"ahti-pressure"
sys.path.insert(0, str(PRESSURE))
from plan import CLIENTS, HORIZON, JOBS, MIB, ROWS, SWITCH

ARMS = ("independent", "shared", "priority")
WORKER = JOBS
MAPPING = 384 * MIB
QUERY = 224 * MIB
HOLD = 1_000_000
TIMEOUT = 45_000_000


def schedule():
    for i in range(len(ARMS)):
        for arm in ARMS[i:] + ARMS[:i]:
            yield i+1, arm


def give_way(arm, at, due, admitted):
    return arm == "priority" and at >= due and not admitted
