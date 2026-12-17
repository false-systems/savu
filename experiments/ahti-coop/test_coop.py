"""Exercise scheduler boundaries and reject inconsistent two-user histories."""
from collections import Counter
import gzip
import json
from pathlib import Path
import unittest

from cooperation import ARMS, MIB, WORKER, give_way, schedule
from replay_coop import trial

ARCHIVE = Path(__file__).resolve().parents[2]/"docs/evidence/ahti-coop/trials.jsonl.gz"


class CooperationTests(unittest.TestCase):
    def row(self, arm="shared"):
        with gzip.open(ARCHIVE,"rt") as f:
            row = next(r for r in map(json.loads,f) if r["arm"] == arm)
        trial(row)
        return row

    def test_order(self):
        order = [arm for block,arm in schedule()]
        self.assertEqual(len(order),9)
        for i in range(3):
            self.assertEqual(Counter(order[i::3]),Counter(ARMS))

    def test_priority_boundary(self):
        self.assertFalse(give_way("shared", 10, 10, False))
        self.assertFalse(give_way("priority", 9, 10, False))
        self.assertTrue(give_way("priority", 10, 10, False))
        self.assertFalse(give_way("priority", 11, 10, True))

    def test_uncovered_worker(self):
        r = self.row()
        r["events"] = [e for e in r["events"] if e[-1][1] != WORKER]
        with self.assertRaisesRegex(ValueError,"missing worker permit"):
            trial(r)

    def test_early_worker_release(self):
        r = self.row()
        event = next(e for e in r["events"] if e[-1][:2] == ["released", WORKER])
        r["moves"][1][2] = event[0]+1
        with self.assertRaisesRegex(ValueError,"early worker release"):
            trial(r)

    def test_touch_before_permit(self):
        r = self.row()
        event = next(e for e in r["events"] if e[-1][:2] == ["admit", WORKER])
        r["moves"][0][1] = event[1]-1
        with self.assertRaisesRegex(ValueError,"touched before"):
            trial(r)

    def test_priority_bypass(self):
        r = self.row("priority")
        event = next(e for e in r["events"] if e[-1][0] == "yield")
        event[-1] = ["wait",event[-1][1],0,0]
        with self.assertRaisesRegex(ValueError,"priority bypassed"):
            trial(r)

    def test_worker_charge(self):
        r = self.row("independent")
        r["moves"][0][4] -= 2*MIB
        with self.assertRaisesRegex(ValueError,"anonymous bytes"):
            trial(r)

    def test_bad_estimate(self):
        r = self.row()
        next(e for e in r["events"] if e[-1][1] == WORKER)[2] -= 1
        with self.assertRaisesRegex(ValueError,"estimate"):
            trial(r)

    def test_wait_with_capacity(self):
        r = self.row()
        event = next(e for e in r["events"] if e[-1][:2] == ["wait", WORKER])
        event[-1][-1] = event[2]
        with self.assertRaisesRegex(ValueError,"unjustified refusal"):
            trial(r)

    def test_double_spend(self):
        r = self.row()
        event = next(e for e in r["events"] if e[-1][:2] == ["wait", WORKER] and e[-1][2])
        event[-1][2] = 0
        with self.assertRaisesRegex(ValueError,"unjustified refusal"):
            trial(r)

    def test_missing_query_release(self):
        r = self.row()
        r["events"].remove(next(e for e in r["events"] if e[-1][:2] == ["released",15]))
        with self.assertRaises(ValueError):
            trial(r)


if __name__ == "__main__":
    unittest.main()
