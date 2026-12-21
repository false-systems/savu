"""Check the size sweep, crossing boundaries and evidence integrity."""
from collections import Counter
import gzip
import json
import unittest

from margin import HERE, MIB, ORDER, SECOND, SIZES
from replay_margin import calibration, crossing, trial

ARCHIVE = HERE.parents[1]/"docs/evidence/ahti-margin/trials.jsonl.gz"


class DesignTests(unittest.TestCase):
    def test_positions(self):
        for column in zip(*(sizes for policy,sizes in ORDER)):
            self.assertCountEqual(column,SIZES)
        for policy in ("retry","alternate"):
            self.assertEqual(Counter(s for p,sizes in ORDER if p==policy for s in sizes),
                             Counter({s:2 for s in SIZES}))

    def test_strict_limit_and_half_open_interval(self):
        samples = [(9,11,101,"server"),(10,10,100,"driver"),(20,20,101,"driver")]
        result = crossing(samples,10,20,100,[[],[]])
        self.assertIsNone(result["first"])
        self.assertEqual(result["excess_mib"],0)

    def test_overlap_with_probe_uncertainty(self):
        s = [(11,13,101,"server")]
        grants = [[(9,12)],[(11,14)]]
        first = crossing(s,10,20,100,grants)["first"]
        self.assertEqual(first["uncertain"],["sql"])
        self.assertFalse(first["live"]["worker"]["held_at_start"])
        self.assertEqual(first["span_ms"],.002)

    def test_return_boundary(self):
        s = [(12,12,101,"driver"),(15,15,150,"driver")]
        grants = [[(5,12)],[(10,15)]]
        result = crossing(s,10,20,100,grants)
        self.assertEqual(result["peak_mib"],150/MIB)
        first = result["first"]
        self.assertEqual(first["at_ms"],.002)
        self.assertTrue(first["live"]["worker"]["held_at_start"])
        self.assertNotIn("sql",first["live"])


class EvidenceTests(unittest.TestCase):
    def setUp(self):
        with gzip.open(ARCHIVE,"rt") as f:
            self.setup = json.loads(next(f))
            self.row = json.loads(next(f))

    def replay(self):
        return trial(self.row,*ORDER[0],calibration(self.setup))

    def test_moved_ceiling(self):
        self.setup["window"][1] += MIB
        with self.assertRaisesRegex(ValueError,"fixed ceiling"):
            self.replay()

    def test_wrong_size(self):
        self.row["moves"][0][4] += MIB
        with self.assertRaisesRegex(ValueError,"file command"):
            self.replay()

    def test_overlapping_refills(self):
        self.row["moves"][0][3] = self.row["moves"][1][2]
        with self.assertRaisesRegex(ValueError,"pulse interval"):
            self.replay()

    def test_late_move(self):
        self.row["moves"][4][2] += SECOND
        with self.assertRaisesRegex(ValueError,"command timing"):
            self.replay()

    def test_missing_grant(self):
        events = self.row["events"]
        del events[next(i for i,e in enumerate(events) if e[-1][0]=="admit")]
        with self.assertRaises(ValueError):
            self.replay()

    def test_lost_charge_flagged(self):
        for s in self.row["trace"]:
            s[4] = 0
        pulses = self.replay()["pulses"]
        self.assertEqual(len(pulses),4)
        self.assertFalse(any(p["controlled"] for p in pulses))


if __name__=="__main__":
    unittest.main()
