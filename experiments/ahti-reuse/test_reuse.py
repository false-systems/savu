"""Boundary tests for the estimates and negative tests of the recorded replay."""
import gzip
import json
from pathlib import Path
import sys
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

from evaluate import trial
from policy import HEAVY, SMALL, MIB, decide
from probes import read_probe


class ProbeTests(unittest.TestCase):
    def test_baseline_cursor_preserves_next_record(self):
        baseline = b"1,2," + b"0,"*13 + b"0\n"
        following = b"3,4," + b"0,"*13 + b"0\n"
        with TemporaryDirectory() as tmp, patch("probes.time.time_ns", return_value=5):
            path = Path(tmp)/"memory.csv"
            for split in (0, 3, len(following)-1):
                with self.subTest(split=split):
                    path.write_bytes(baseline*100 + following[:split])
                    probe, _, offset = read_probe(path)
                    self.assertEqual(probe[:2], [1, 2])
                    with path.open("ab") as f:
                        f.write(following[split:])
                    self.assertEqual(path.read_bytes()[offset:], following)
                    self.assertEqual(read_probe(path)[0][:2], [3, 4])


class PolicyTests(unittest.TestCase):
    def grant(self, arm="reuse", size=HEAVY, live=(), reserved=0, slots=0, held=400, anon=400):
        probe = [0, 0, slots, 0, 0, reserved*MIB, 256*MIB, 0, 0, 0, 0, held*MIB]
        return decide(arm, size, live, [10*MIB, 20*MIB], probe, anon*MIB) / MIB

    def test_credit_needs_both_signals_and_has_a_cap(self):
        self.assertEqual(self.grant(), 112)
        self.assertEqual(self.grant(held=110), 174)
        self.assertEqual(self.grant(anon=60), 204)
        self.assertEqual(self.grant(held=9), 224)
        self.assertEqual(self.grant(anon=19), 224)
        self.assertEqual(self.grant(size=SMALL), 32)

    def test_never_discount_when_occupied(self):
        self.assertEqual(self.grant(slots=1), 224)
        self.assertEqual(self.grant(reserved=1), 224)
        self.assertEqual(self.grant(live=[SMALL]), 224)

    def test_logical_budget_accounts_for_invisible_work_and_live_use(self):
        self.assertEqual(self.grant(live=[HEAVY]), 0)
        self.assertEqual(self.grant(live=[HEAVY, SMALL], size=SMALL), 64)
        self.assertEqual(self.grant(live=[SMALL], reserved=112), 224)
        self.assertEqual(self.grant(live=[SMALL], reserved=113), 0)

    def test_factorial_controls(self):
        self.assertEqual(self.grant(arm="original"), 224)
        self.assertEqual(self.grant(arm="logical"), 224)
        self.assertEqual(self.grant(arm="credit"), 112)
        self.assertEqual(self.grant(arm="credit", live=[HEAVY]), 224)
        self.assertEqual(self.grant(arm="logical", live=[HEAVY]), 0)


class ReplayTests(unittest.TestCase):
    def setUp(self):
        with gzip.open(archive, "rt") as f:
            self.row = next(r for r in map(json.loads, f) if r["arm"] == "reuse")
        trial(self.row)

    def test_stale(self):
        self.row["decisions"][0][1] += 101_000_000
        with self.assertRaisesRegex(ValueError, "stale"):
            trial(self.row)

    def test_fictitious_credit(self):
        self.row["decisions"][0][-1] -= 1
        with self.assertRaisesRegex(ValueError, "wrong estimate"):
            trial(self.row)

    def test_substituted_probe(self):
        self.row["decisions"][0][2][11] += 1
        with self.assertRaisesRegex(ValueError, "unrecorded"):
            trial(self.row)

    def test_server_disagrees(self):
        self.row["jobs"][0]["reply"][2] = 507
        with self.assertRaisesRegex(ValueError, "client/server mismatch"):
            trial(self.row)

    def test_lost_permit(self):
        self.row["events"][0][3] = 0
        with self.assertRaisesRegex(ValueError, "outstanding bytes"):
            trial(self.row)

    def test_wrong_range(self):
        self.row["jobs"][0]["rows"] = SMALL
        with self.assertRaisesRegex(ValueError, "range"):
            trial(self.row)


archive = Path(__file__).resolve().parents[2]/"docs/evidence/ahti-reuse/trials.jsonl.gz"
if __name__ == "__main__":
    if len(sys.argv) > 1 and sys.argv[1].endswith(".gz"):
        archive = Path(sys.argv.pop(1))
    unittest.main()
