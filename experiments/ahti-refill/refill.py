"""One fixed Savu ceiling, two storage types and two live release/refill cycles."""
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0,str(HERE.parent/"ahti-cache"))
from cache_plan import LOAD, MIB, SECOND, SIZE, TOLERANCE

FIRST = (("retry","ram"),("alternate","ram"),("alternate","disk"),("retry","disk"))
ORDER = FIRST + FIRST[::-1]
MOVES = ((5,"drop"),(10,"prime"),(17,"drop"),(22,"prime"))
