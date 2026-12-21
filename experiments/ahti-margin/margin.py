"""Ascending and counterbalanced sweeps, one fixed absolute ceiling."""
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0,str(HERE.parent/"ahti-refill"))
from refill import LOAD, MIB, SECOND, SIZE, TOLERANCE

SIZES = tuple(range(384,833,64))
LOW,HIGH = SIZES[:4],SIZES[4:]


def rotate(group):
    return group[2:]+group[:2]


# Each size occurs once in each position and twice per scheduler.
ORDER = (("retry",LOW), ("retry",HIGH),
         ("alternate",HIGH[::-1]), ("alternate",LOW[::-1]),
         ("alternate",rotate(LOW)), ("alternate",rotate(HIGH)),
         ("retry",rotate(HIGH)[::-1]), ("retry",rotate(LOW)[::-1]))


def moves(sizes):
    return [(t,op) for i,size in enumerate(sizes)
            for t,op in ((3+7*i,str(size)),(7+7*i,"release"))]
