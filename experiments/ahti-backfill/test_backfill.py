"""Check treatment boundaries, audit mutations and matched comparisons."""
from collections import Counter
import copy
import gzip
from itertools import permutations
import json
import unittest

from backfill import AMOUNTS, ARMS, FRESH, HERE, RUNWAY, SECOND, SIZES, SQL, WORKER, plan
from replay_backfill import control, controls, differences, opportunities, room, trial
from run_backfill import Dispatcher

ARCHIVE = HERE.parents[1] / "docs/evidence/ahti-backfill/store1/trials.jsonl.gz"


class DesignTests(unittest.TestCase):
    def test_matched_order(self):
        for store in (1, 2):
            rows = plan(store)
            orders = []
            for i in range(0, 18, 3):
                block = rows[i:i+3]
                orders.append(tuple(arm for _, (_, arm) in block))
                self.assertEqual(len(set(sizes for _, (sizes, _) in block)), 1)
            self.assertCountEqual(orders, permutations(ARMS))

    def test_balanced_positions(self):
        for arm in ARMS:
            for i in range(4):
                counts = Counter(sizes[i] for s in (1, 2) for _, (sizes, a) in plan(s) if a == arm)
                self.assertEqual(counts, {size: 3 for size in SIZES})


class EligibilityTests(unittest.TestCase):
    def setUp(self):
        self.d = Dispatcher(None, "alternate", 0)
        self.d.window = ("once", SECOND, 4*SECOND)
        self.reply = ["wait", SQL, 0, AMOUNTS[WORKER]]
        self.d.events = [[2*SECOND, 2*SECOND+5, AMOUNTS[SQL], self.reply]]

    def test_freshness_and_exact_fit(self):
        self.assertTrue(self.d.eligible(2*SECOND+5+FRESH))
        self.assertFalse(self.d.eligible(2*SECOND+6+FRESH))
        self.reply[3] -= 1
        self.assertFalse(self.d.eligible(2*SECOND+10))

    def test_pending_or_stale_signal(self):
        self.reply[2] = 1
        self.assertFalse(self.d.eligible(2*SECOND+10))
        self.reply[2] = 0
        self.d.events.append([2*SECOND+6, 2*SECOND+7, AMOUNTS[WORKER], ["yield", WORKER]])
        self.assertFalse(self.d.eligible(2*SECOND+10))

    def test_timing_boundaries(self):
        self.d.window = ("timed", SECOND, 4*SECOND)
        self.assertTrue(self.d.eligible(2*SECOND+10))
        self.d.events[0][0] -= 1
        self.assertFalse(self.d.eligible(2*SECOND+10))
        self.d.events[0][:2] = [4*SECOND-RUNWAY-10, 4*SECOND-RUNWAY-1]
        self.assertTrue(self.d.eligible(4*SECOND-RUNWAY))
        self.assertFalse(self.d.eligible(4*SECOND-RUNWAY+1))

    def test_unpublished_strict_and_deadline(self):
        for window in (None, ("strict", SECOND, 4*SECOND),
                       ("once", 2*SECOND+1, 4*SECOND), ("once", SECOND, 2*SECOND+10)):
            self.d.window = window
            self.assertFalse(self.d.eligible(2*SECOND+10))

    def test_refused_exception_uses_the_attempt(self):
        refusal = [10, 11, AMOUNTS[SQL], self.reply]
        refused = [12, 13, AMOUNTS[WORKER], ["wait", WORKER, 0, 0]]
        row = dict(start=0, arm="once", moves=[dict(opened=9, done=8, deadline=100),
                                             ["ram", "release", 100, 110, 0]],
                   events=[refusal, refused, [14, 15, AMOUNTS[SQL], self.reply],
                           [16, 17, AMOUNTS[WORKER], ["yield", WORKER]]], attempts=[1])
        self.assertEqual(opportunities(row)[1], {0: 1})
        row["events"][3][-1] = refused[-1]
        with self.assertRaisesRegex(ValueError, "wrong turn"):
            opportunities(row)


class ControlTests(unittest.TestCase):
    def setUp(self):
        size = 576 << 20
        self.fill = dict(opened=SECOND, deadline=3*SECOND, target=size)
        wait = ["wait", SQL, 0, AMOUNTS[WORKER]]
        self.row = dict(events=[[2200000, 2210000, AMOUNTS[SQL], wait],
                                [2250000, 2250001, AMOUNTS[WORKER], ["yield", WORKER]],
                                [2900000, 2900001, AMOUNTS[SQL], wait]],
                        trace=[[2300000, size+100, 100, size, size],
                               [2800000, size+50, 50, size, size]])

    def test_exact_runway_and_stable_file(self):
        c = control(self.row, self.fill)
        self.assertEqual(c["first_ms"], 750)
        self.assertLess(c["drift"]["anon_mib"], 0)
        counts = controls([dict(control=c)])["eligible"]
        self.assertEqual((counts[750], counts[1000]), (1, 0))
        self.row["trace"][1][-1] -= 1
        self.assertIsNone(control(self.row, self.fill)["drift"])

    def test_intervening_grant_blocks_drift(self):
        self.row["events"].insert(1, [2230000, 2230001, AMOUNTS[SQL], ["admit", SQL, AMOUNTS[SQL]]])
        self.assertEqual(control(self.row, self.fill), dict(first_ms=None, drift=None))

    def test_zero_available_is_censored(self):
        self.row["events"][0][-1][-1] = 0
        result = room(self.row["events"], SECOND, 3*SECOND, self.fill["target"])
        self.assertIsNone(result["min_other_mib"])
        self.assertEqual(result["fits"], 0)


class ArchiveTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        with gzip.open(ARCHIVE, "rt") as f:
            next(f)
            rows = [json.loads(next(f)) for _ in range(18)]
        cls.control = rows[0]
        cls.index, cls.example = next((i, r) for i, r in enumerate(rows) if r["attempts"])

    def test_invented_attempt(self):
        row = dict(self.control, attempts=[3])
        with self.assertRaisesRegex(ValueError, "exception log"):
            trial(row, *plan(1)[0])

    def test_unlogged_attempt(self):
        row = dict(self.example, attempts=[])
        with self.assertRaisesRegex(ValueError, "exception log"):
            trial(row, *plan(1)[self.index])

    def test_early_publication(self):
        row = copy.deepcopy(self.example)
        fill = next(m for m in row["moves"][::2] if m["opened"] is not None)
        fill["opened"] = fill["done"]-1
        with self.assertRaisesRegex(ValueError, "publication clock"):
            trial(row, *plan(1)[self.index])

    def test_worker_must_have_exact_eligibility(self):
        row = copy.deepcopy(self.example)
        row["events"][row["attempts"][0]-1][-1][3] = AMOUNTS[WORKER]-1
        with self.assertRaisesRegex(ValueError, "wrong turn"):
            trial(row, *plan(1)[self.index])

    def test_edited_arm(self):
        with self.assertRaisesRegex(ValueError, "arm order"):
            trial(dict(self.control, arm="once"), *plan(1)[0])

    def test_matched_comparison(self):
        t = trial(self.control, *plan(1)[0])
        same = differences(t, t)
        self.assertTrue(all(v in (0, None) for v in same.values()))
        with self.assertRaisesRegex(ValueError, "unmatched block"):
            differences(t, dict(t, pulses=t["pulses"][::-1]))


if __name__ == "__main__":
    unittest.main()
