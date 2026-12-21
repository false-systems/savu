"""One 64 MiB reservation per appended chunk. Keep it through truncation."""
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0,str(HERE.parent/"ahti-margin"))
from margin import LOAD, MIB, ORDER, SECOND, SIZE, SIZES, TOLERANCE, moves

CEILING = 961*MIB+MIB//4
CHUNK = 64*MIB
FIRST_ID = 2
