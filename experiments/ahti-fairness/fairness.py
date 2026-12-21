"""One FIFO head and one worker can compete for the next physical permit."""
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent/"ahti-chunks"))
from chunks import SWITCH
from cooperation import CLIENTS, JOBS, WORKER

POLICIES = ("retry", "alternate", "oldest")
CASES = [(delay,size) for size in (64,128,192) for delay in (0,SWITCH)]
ARMS = {f"{'late' if delay else 'start'}_{size}_{policy}": (delay,384//size)
        for delay,size in CASES for policy in POLICIES}


def schedule():
    for block in range(3):
        for j in range(len(CASES)):
            case = (j+2*block) % len(CASES)
            arms = list(ARMS)[3*case:3*case+3]
            for k in range(3):
                yield block+1, arms[(case+block+k) % 3]


class Turns:
    """Track eligibility only. The shared Savu guard decides if a request fits."""

    def __init__(self, arm, start):
        delay, self.remaining = ARMS[arm]
        self.policy = arm.split("_")[-1]
        self.due = start + delay
        self.sql = [start]*CLIENTS
        self.head = 0
        self.live = set()
        self.last = None

    def defer(self, i, at):
        # If either side is running, the other may still fit alongside it.
        if (self.live or self.head == JOBS or not self.remaining or at < self.due
                or self.policy == "retry"):
            return False
        if self.policy == "alternate":
            worker_turn = self.last == "sql"
        else:
            worker_turn = self.due < self.sql[self.head]
        return worker_turn != (i == WORKER)

    def record(self, reply, end):
        kind,i,*_ = reply
        if kind == "admit":
            self.live.add(i)
            self.last = "worker" if i == WORKER else "sql"
        elif kind == "released":
            self.live.remove(i)
            if i == WORKER:
                self.remaining -= 1
                self.due = end
            else:
                self.head += 1
                if len(self.sql) < JOBS:
                    self.sql.append(end)
