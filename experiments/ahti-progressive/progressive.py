"""Balanced comparisons of a staged scratch release one second before cutoff."""
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent/"ahti-patience"))
import patience
from patience import MIB, SECOND

STEPS = (0, 64, 128)
LEAD = SECOND


def plan(store):
    labels = dict(zip(patience.WAITS, STEPS, strict=True))
    return tuple((policy, (sizes, target, labels[slot]))
                 for policy, (sizes, target, slot) in patience.plan(store))
