"""Pin policy boundaries, plan balance and trace rejection."""
from collections import defaultdict
import gzip
import json
import unittest
from unittest.mock import patch

from recheck import (ARMS, CAP, FILE, HERE, LIMIT, MASKS, MIB, PAD, PAGE, QUERY, RUNWAY, SECOND, SQL,
                     background_mib, decide, plan)
from replay_recheck import balance, charge_check, design, verify_decision, window


def refused(short, pending=0):
    return ["wait", SQL, pending, QUERY-short]


class Policy(unittest.TestCase):
    def test_schedule(self):
        slots = defaultdict(list)
        for store in (1, 2):
            rows = list(plan(store))
            self.assertEqual(len(rows), 12)
            for gap, hold, arms in rows:
                self.assertCountEqual(arms, ARMS)
                for i, arm in enumerate(arms):
                    slots[gap, hold, arm].append(i)
        self.assertEqual(len(slots), 24)
        for positions in slots.values():
            self.assertCountEqual(positions, range(4))

    def test_after_return(self):
        for arm in ARMS:
            size = 2*PAGE+(PAD if arm.endswith("_pad") else 0)
            self.assertEqual(decide(arm, refused(PAGE+1), False, SECOND), size)
            expected = size if arm.startswith("return") else 0
            self.assertEqual(decide(arm, refused(PAGE+1), True, RUNWAY), expected)

    def test_no_credit_for_pending_or_wrong_events(self):
        for arm in ARMS:
            for reply in (refused(MIB, 64*MIB), ["wait", 1, 0, MIB],
                          ["released", SQL, 0], ["admit", SQL, QUERY]):
                self.assertEqual(decide(arm, reply, True, SECOND), 0)
                self.assertEqual(decide(arm, reply, False, SECOND), 0)

    def test_caps_and_deadline(self):
        for arm in ARMS:
            for gap in (0, CAP+1, QUERY):
                self.assertEqual(decide(arm, refused(gap), False, SECOND), 0)
            self.assertEqual(decide(arm, refused(CAP-1), False, SECOND), CAP)
            self.assertEqual(decide(arm, refused(MIB), False, RUNWAY-1), 0)

    def test_background_bounds(self):
        self.assertEqual(background_mib(0, 112), 256)
        self.assertEqual(background_mib(768*MIB, 32), 0)
        self.assertEqual(background_mib(192*MIB, 80), 112)


class Replay(unittest.TestCase):
    def test_return_must_follow_grant(self):
        with self.assertRaisesRegex(ValueError, "unknown release"):
            balance([[1, 2, 0, ["released", SQL, 0]]], 0)
        with self.assertRaisesRegex(ValueError, "unbalanced"):
            balance([[1, 2, QUERY, ["admit", SQL, 0]]], 0)

    def test_no_trim_on_pending_or_old_refusal(self):
        w = dict(start=1, arm="return", hold=200,
                 events=[[10, 11, QUERY, refused(PAGE)], [20, 21, QUERY, refused(PAGE)]],
                 decision=[0, 12, PAGE, ["ram", f"trim{PAGE}", 13, 14, FILE-PAGE]],
                 drop=["ram", "release", SECOND+1, SECOND+2, 0])
        self.assertEqual(verify_decision(w, 0), (PAGE, PAGE))
        with self.assertRaisesRegex(ValueError, "stale decision"):
            verify_decision(w, 1)
        w["events"][0][3][2] = MIB
        with self.assertRaisesRegex(ValueError, "stale decision"):
            verify_decision(w, 0)

    def test_counterfactual_requires_fresh_sample_before_grant(self):
        point = [100, LIMIT-QUERY, MIB, FILE, FILE-PAGE]
        w = dict(start=0, decision=[0, 0, PAGE, ["ram", "trim4096", 1, 2, FILE-PAGE]],
                 trace=[point])
        self.assertTrue(charge_check(w, [101, 102], 0, PAGE)["needs_trim"])
        self.assertIsNone(charge_check(w, [100, 102], 0, PAGE))
        self.assertIsNone(charge_check(w, [30000, 30001], 0, PAGE))
        point[1] -= PAGE
        self.assertFalse(charge_check(w, [101, 102], 0, PAGE)["needs_trim"])
        point[4] += PAGE
        self.assertIsNone(charge_check(w, [101, 102], 0, PAGE))

    def test_archived_policy_and_confirmation(self):
        path = HERE.parents[1]/"docs/evidence/ahti-recheck/store1/trials.jsonl.gz"
        with gzip.open(path, "rt") as f:
            next(f)
            rows = [json.loads(next(f)) for _ in range(3)]
        w = next(w for row in rows for w in row["windows"]
                 if w["hold"] and w["decision"] and w["decision"][2])
        args = (w, w["gap"], w["hold"], w["arm"])
        with patch.object(design, "MASKS", MASKS):
            window(*args)
        w["decision"][2] -= PAGE
        with self.assertRaisesRegex(ValueError, "policy amount"):
            window(*args)
        w["writes"][0][1][4] += PAGE
        with self.assertRaisesRegex(ValueError, "unconfirmed charge"):
            window(*args)


if __name__ == "__main__":
    unittest.main()
