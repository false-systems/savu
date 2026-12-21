"""One private memory-backed file and no other intentional shmem in the service."""
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
WRITER = HERE.parent/"ahti-writer"
sys.path.insert(0,str(WRITER))
from writer_plan import CEILING, CHUNK, FIRST_ID, LOAD, MIB, ORDER, SECOND, SIZE, SIZES, moves

INTERVAL = 5_000  # monotonic microseconds


def matches(point,length):
    _,current,_,files,shmem = point
    return shmem==length and files>=length and current>=length
