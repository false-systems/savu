"""Interleave all guard settings within each of the eight workloads."""
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "ahti-materialized"))
from materialized import CEILING, CHUNK, LOAD, MIB, ORDER, WRITER

EXTRAS = (0, 1, 4, 16)  # MiB
PLAN = tuple(
    (policy, (sizes, EXTRAS[(block + offset) % 4]))
    for block, (policy, sizes) in enumerate(ORDER)
    for offset in (0, 1, 3, 2)
)


def budget(extra):
    return ["budget", extra * MIB, (6144 + extra) * MIB - CEILING]
