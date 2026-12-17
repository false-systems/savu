"""Reject altered allocations, charges, FIFO clocks and grant decisions."""
from collections import Counter
import gzip
import json
from pathlib import Path
import sys
import unittest

from plan import ARMS, HORIZON, MIB, SCENARIOS, schedule
from replay import trial


class ScheduleTests(unittest.TestCase):
    def test_positions(self):
        plan = list(schedule())
        self.assertEqual(len(plan), 54)
        for case in SCENARIOS:
            arms = [arm for _,name,arm in plan if case == name]
            for i in range(3):
                self.assertEqual(Counter(arms[i::3]), Counter(ARMS))


class EvidenceTests(unittest.TestCase):
    def row(self, case, arm):
        with gzip.open(archive, "rt") as f:
            r = next(r for r in map(json.loads,f) if r["case"] == case and r["arm"] == arm)
        trial(r)
        return r

    def test_drain_cannot_enqueue_or_extend_waits(self):
        r = self.row("baseline", "physical")
        cutoff = r["start"] + HORIZON
        self.assertEqual(len(r["jobs"]), 8)
        self.assertGreater(r["jobs"][-1]["done"], cutoff)
        result, _ = trial(r)
        self.assertEqual((result["queued"], result["unoffered"]), (3, 5))
        self.assertEqual(result["oldest_pending_ms"], (cutoff-r["jobs"][4]["done"])/1000)

    def test_pressure_not_touched(self):
        r = self.row("light", "size")
        r["moves"][0][4] = r["moves"][0][3]
        with self.assertRaisesRegex(ValueError, "worker anonymous"):
            trial(r)

    def test_wrong_window(self):
        r = self.row("light", "physical")
        r["window"][1] += 128*MIB
        r["window"][2] -= 128*MIB
        with self.assertRaisesRegex(ValueError, "initial cgroup"):
            trial(r)

    def test_wrong_estimate(self):
        r = self.row("baseline", "reuse")
        r["attempts"][0][3] -= 1
        with self.assertRaisesRegex(ValueError, "estimate"):
            trial(r)

    def test_missing_release(self):
        r = self.row("baseline", "physical")
        r["jobs"][0]["release"] = None
        with self.assertRaisesRegex(ValueError, "release"):
            trial(r)

    def test_client_clock(self):
        r = self.row("baseline", "size")
        r["jobs"][0]["queued"] += 1
        with self.assertRaisesRegex(ValueError, "FIFO"):
            trial(r)

    def test_false_deferral(self):
        r = self.row("heavy", "physical")
        r["attempts"][0][-1][3] = r["attempts"][0][3]
        with self.assertRaisesRegex(ValueError, "unjustified refusal"):
            trial(r)

    def test_lost_release_transition(self):
        r = self.row("recovery", "reuse")
        r["moves"].pop()
        with self.assertRaisesRegex(ValueError, "pressure schedule"):
            trial(r)

    def test_early_pressure(self):
        r = self.row("sudden", "size")
        r["moves"][1][1] = r["start"]
        with self.assertRaisesRegex(ValueError, "switch outside"):
            trial(r)


archive = Path(__file__).resolve().parents[2]/"docs/evidence/ahti-pressure/trials.jsonl.gz"
if __name__ == "__main__":
    if len(sys.argv)>1 and sys.argv[1].endswith(".gz"):
        archive = Path(sys.argv.pop(1))
    unittest.main()
