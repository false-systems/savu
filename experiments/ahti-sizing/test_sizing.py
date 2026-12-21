"""Protect size choice, cache calibration and accounting for completed work."""
from collections import Counter
import copy
import gzip
import json
import unittest

from sizing import AMOUNTS, ARMS, BACKGROUNDS, FRESH, HERE, MIB, RUNWAY, SECOND, SIZES, SQL, WORKER, plan
from replay_sizing import cache_state, schedule, trial
from run_sizing import Dispatcher

ARCHIVE = HERE.parents[1] / "docs/evidence/ahti-sizing/store1/trials.jsonl.gz"


class DesignTests(unittest.TestCase):
    def test_matched_blocks(self):
        for store in (1, 2):
            rows = plan(store)
            self.assertEqual(len(rows), 24)
            for i in range(0, 24, 4):
                block = [c for _, c in rows[i:i+4]]
                self.assertEqual(len({(s, b) for s, b, _ in block}), 1)
                self.assertCountEqual([a for _, _, a in block], ARMS)
            self.assertEqual(Counter(b for _, (_, b, _) in rows), {n: 8 for n in BACKGROUNDS})

    def test_each_target_gets_all_positions(self):
        for target in BACKGROUNDS:
            rows = [(i % 4, sizes, arm) for store in (1, 2)
                    for i, (_, (sizes, b, arm)) in enumerate(plan(store)) if b == target]
            for arm in ARMS:
                self.assertCountEqual([i for i, _, a in rows if a == arm], range(4))
                for pos in range(4):
                    self.assertCountEqual([s[pos] for _, s, a in rows if a == arm], SIZES)


class DecisionTests(unittest.TestCase):
    def setUp(self):
        self.d = Dispatcher(None, "alternate", 0, "adaptive")
        self.d.window = ("timed", SECOND, 4*SECOND)
        self.reply = ["wait", SQL, 0, 128*MIB]
        self.d.events = [[2*SECOND, 2*SECOND+5, AMOUNTS[SQL], self.reply]]

    def test_exact_thresholds(self):
        for room, values in ((64*MIB-1, (None, None, None, None)),
                             (64*MIB, (None, 64, 64, 64)),
                             (128*MIB-1, (None, 64, 64, 64)),
                             (128*MIB, (128, 64, 128, 64))):
            self.reply[-1] = room
            for arm, expected in zip(ARMS, values):
                self.d.arm = arm
                self.assertEqual(self.d.extra(2*SECOND+10), expected and expected*MIB)

    def test_stale_pending_or_wrong_side(self):
        self.assertIsNone(self.d.extra(2*SECOND+6+FRESH))
        self.reply[2] = 1
        self.assertIsNone(self.d.extra(2*SECOND+10))
        self.reply[1:3] = [WORKER, 0]
        self.assertIsNone(self.d.extra(2*SECOND+10))

    def test_last_eligible_microsecond(self):
        self.d.events[0][:2] = [4*SECOND-RUNWAY-2, 4*SECOND-RUNWAY-1]
        self.assertEqual(self.d.extra(4*SECOND-RUNWAY), 128*MIB)
        self.assertIsNone(self.d.extra(4*SECOND-RUNWAY+1))

    def test_missed_grant_consumes_exception(self):
        row = dict(start=0, sizing="adaptive", jobs=[[], []], drained=100*SECOND,
                   moves=[dict(opened=SECOND, done=SECOND, deadline=4*SECOND),
                          ["ram", "release", 4*SECOND, 4*SECOND+1, 0]], attempts=[1])
        self.reply[3] = 80*MIB
        at = 2*SECOND+10
        row["events"] = self.d.events + [
            [at, at+1, 64*MIB, ["wait", WORKER, 0, 0]],
            [at+2, at+3, AMOUNTS[SQL], self.reply],
            [at+4, at+5, 128*MIB, ["yield", WORKER]]]
        self.assertEqual(schedule(row)[1], {0: 1})
        row["events"][-1][2:] = [64*MIB, ["wait", WORKER, 0, 0]]
        with self.assertRaisesRegex(ValueError, "wrong mapping"):
            schedule(row)


class ArchiveTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        with gzip.open(ARCHIVE, "rt") as f:
            next(f)
            cls.rows = [json.loads(next(f)) for _ in range(4)]

    def test_cache_addition(self):
        row = copy.deepcopy(self.rows[0])
        row["cache"]["added"][0] += 1
        with self.assertRaisesRegex(ValueError, "cache plan"):
            cache_state(row, 128)

    def test_reclaimed_pages_stay_visible(self):
        row = copy.deepcopy(self.rows[0])
        row["cache"]["removed"][3] = 0
        self.assertEqual(cache_state(row, 128)["resident_end_mib"], 0)
        row["cache"]["removed"][3] = 512*MIB
        with self.assertRaisesRegex(ValueError, "cache residency"):
            cache_state(row, 128)

    def test_charge_requires_coverage(self):
        row = copy.deepcopy(self.rows[0])
        row["cache"]["removed"][1] = row["start"]
        with self.assertRaisesRegex(ValueError, "cache clock"):
            cache_state(row, 128)

    def test_worker_must_touch_reserved_size(self):
        row = copy.deepcopy(self.rows[0])
        row["jobs"][1][0][2][0][0] = 64
        with self.assertRaisesRegex(ValueError, "worker size"):
            trial(row, *plan(1)[0])

    def test_no_larger_reservation_than_needed(self):
        row = copy.deepcopy(self.rows[1])
        idx = row["attempts"][0]
        row["events"][idx][2] = 128*MIB
        with self.assertRaisesRegex(ValueError, "wrong mapping"):
            schedule(row)

    def test_recorded_exception_indices_are_derived(self):
        row = dict(self.rows[0], attempts=[])
        with self.assertRaisesRegex(ValueError, "exception log"):
            schedule(row)

    def test_count_completed_bytes_not_just_jobs(self):
        for i in (0, 2):
            t = trial(self.rows[i], *plan(1)[i])
            size = 128 if i == 0 else 64
            self.assertEqual(t["work_mib"], t["chunks"]*size)
            for p in t["pulses"]:
                self.assertEqual(p["work_mib"], p["worker"]["completions"]*size)


class StableTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        with gzip.open(ARCHIVE.parent.parent / "store3/trials.jsonl.gz", "rt") as f:
            next(f)
            cls.row = json.loads(next(f))

    def test_residency_is_mandatory(self):
        row = copy.deepcopy(self.row)
        row["cache"]["removed"][3] -= 4096
        with self.assertRaisesRegex(ValueError, "fixed background"):
            cache_state(row, 64, fixed=True)

    def test_adjust_only_shmem(self):
        from stable_plan import shift
        row = copy.deepcopy(self.row)
        shift(row, -64*MIB)
        self.assertEqual(row["idle"][4], 0)
        self.assertEqual(row["idle"][:4], self.row["idle"][:4])
        self.assertEqual(row["moves"][0]["baseline"][4], 0)
        shift(row, 64*MIB)
        self.assertEqual(row, self.row)


if __name__ == "__main__":
    unittest.main()
