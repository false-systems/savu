"""Keep the balanced wait study design, replacing 900 ms with a selective wait."""
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent/"ahti-patience"))
import patience

THRESHOLD = 96*patience.MIB
WAITS = {"immediate": 0, "fixed": 600, "selective": 600}


def plan(store):
    labels = dict(zip(patience.WAITS, WAITS, strict=True))
    return tuple((policy, (sizes, target, labels[slot]))
                 for policy, (sizes, target, slot) in patience.plan(store))
