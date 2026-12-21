"""Balanced order for the two schedulers and the two private cache states."""
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0,str(HERE.parent/"ahti-sustained"))
from sustained import MIB, SECOND

LOAD = 30*SECOND
SIZE = 384*MIB
TOLERANCE = 32*MIB
ARMS = (("retry","before"),("alternate","before"),("retry","after"),("alternate","after"))


def schedule(block):
    if block not in range(1,5):
        raise ValueError("unknown block")
    return [ARMS[(block-1+j)%4] for j in (0,1,3,2)]
