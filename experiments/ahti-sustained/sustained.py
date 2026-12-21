"""Finite observation of continuously replenished queues."""
from collections import deque
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent/"ahti-fairness"))
from fairness import CLIENTS, POLICIES
from cooperation import MIB, QUERY, ROWS

SECOND = 1_000_000
DURATION = 300*SECOND
DRAIN = 45*SECOND
RECOVERY = 30*SECOND
CHUNK = 128*MIB
HOLD = SECOND//3
SQL, WORKER = 0,1
AMOUNTS = (QUERY, CHUNK)


class Queues:
    def __init__(self, policy, start):
        self.policy = policy
        self.end = start+DURATION
        self.waiting = [deque([start]*CLIENTS),deque([start])]
        self.live = set()
        self.latest = None

    def defer(self, side):
        if self.live or not all(self.waiting) or self.policy == "retry":
            return False
        if self.policy == "alternate":
            return side == (WORKER if self.latest is None else self.latest)
        return side != (WORKER if self.waiting[WORKER][0] < self.waiting[SQL][0] else SQL)

    def grant(self, side):
        self.latest = side
        self.live.add(side)
        return self.waiting[side].popleft()

    def finish(self, side, at):
        self.live.remove(side)
        if at < self.end:
            self.waiting[side].append(at)
