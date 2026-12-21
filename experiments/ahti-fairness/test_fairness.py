"""Test arbitration boundaries and reject inconsistent recorded schedules."""
import gzip
import json
import unittest

from fairness import ARMS, HERE, POLICIES, Turns, schedule
from cooperation import CLIENTS, MIB, WORKER
from replay_fairness import trial

ARCHIVE = HERE.parents[1]/"docs/evidence/ahti-fairness/trials.jsonl.gz"


class TurnTests(unittest.TestCase):
    def test_schedule(self):
        plan = list(schedule())
        self.assertEqual(len(plan),54)
        for block in (1,2,3):
            self.assertCountEqual([arm for b,arm in plan if b==block], ARMS.keys())
        for arm in ARMS:
            self.assertEqual(sorted(i%3 for i,(_,a) in enumerate(plan) if a==arm),[0,1,2])

    def test_retry_never_yields(self):
        turn = Turns("start_64_retry",0)
        self.assertFalse(turn.defer(0,0))
        self.assertFalse(turn.defer(WORKER,0))

    def test_ties_favor_sql(self):
        for policy in POLICIES[1:]:
            turn = Turns("start_128_"+policy,0)
            self.assertTrue(turn.defer(WORKER,0))
            self.assertFalse(turn.defer(0,0))

    def test_alternate_after_release(self):
        turn = Turns("late_64_alternate",0)
        turn.record(["admit",0],1)
        turn.record(["released",0],2)
        self.assertFalse(turn.defer(1,999999))
        self.assertTrue(turn.defer(1,1000000))
        self.assertFalse(turn.defer(WORKER,1000000))
        turn.record(["wait",WORKER],1000001)
        self.assertTrue(turn.defer(1,1000002))
        turn.record(["admit",WORKER],1000003)
        self.assertFalse(turn.defer(1,1000004))
        turn.record(["released",WORKER],1000005)
        self.assertTrue(turn.defer(WORKER,1000006))

    def test_oldest_compares_original_arrival(self):
        turn = Turns("late_128_oldest",0)
        for i in range(CLIENTS):
            self.assertFalse(turn.defer(i,1000001))
            turn.record(["admit",i],1000002+i*2)
            turn.record(["released",i],1000003+i*2)
        self.assertTrue(turn.defer(CLIENTS,1000020))
        self.assertFalse(turn.defer(WORKER,1000020))

    def test_drained_worker_cannot_block_sql(self):
        turn = Turns("start_192_alternate",0)
        for i in range(2):
            turn.record(["admit",i],10*i+1)
            turn.record(["admit",WORKER],10*i+2)
            turn.record(["released",WORKER],10*i+3)
            turn.record(["released",i],10*i+4)
        turn.record(["admit",2],21)
        turn.record(["released",2],22)
        self.assertFalse(turn.defer(3,23))


class EvidenceTests(unittest.TestCase):
    def row(self, arm):
        with gzip.open(ARCHIVE,"rt") as f:
            row = next(r for r in map(json.loads,f) if r["arm"]==arm)
        trial(row)
        return row

    def test_bypass(self):
        row = self.row("start_64_alternate")
        event = next(e for e in row["events"] if e[-1][0]=="yield")
        event[-1] = ["wait",event[-1][1],0,0]
        with self.assertRaisesRegex(ValueError,"priority bypass"):
            trial(row)

    def test_spurious_yield(self):
        row = self.row("start_64_retry")
        first = row["events"][0]
        first[-1] = ["yield",first[-1][1]]
        with self.assertRaisesRegex(ValueError,"unjustified yield"):
            trial(row)

    def test_missing_chunk(self):
        row = self.row("late_192_oldest")
        del row["moves"][-2:]
        with self.assertRaisesRegex(ValueError,"missing mapping"):
            trial(row)

    def test_unmatched_permit(self):
        row = self.row("start_128_retry")
        grant = next(e for e in row["events"] if e[-1][0]=="admit")
        grant[-1][2] += MIB
        with self.assertRaisesRegex(ValueError,"bad grant"):
            trial(row)

    def test_wrong_arrival(self):
        row = self.row("start_64_oldest")
        row["arm"] = "late_64_oldest"
        with self.assertRaisesRegex(ValueError,"worker eligibility"):
            trial(row)

    def test_wrong_worker_charge(self):
        row = self.row("start_192_retry")
        row["moves"][0][4] -= 2*MIB
        with self.assertRaisesRegex(ValueError,"worker charge"):
            trial(row)

    def test_bad_quota(self):
        row = self.row("late_128_retry")
        row["jobs"].pop()
        with self.assertRaisesRegex(ValueError,"missing SQL"):
            trial(row)


if __name__ == "__main__":
    unittest.main()
