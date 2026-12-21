"""Pin initial-room decisions and the live comparison design."""
from collections import Counter
import gzip
from itertools import permutations
import json
import unittest

from selective import HERE, WAITS, patience, plan
from patience import FALLBACK, FRESH, MIB, RUNWAY, SECOND
from replay_selective import after_mapping, delay, later_signal, trial
from run_selective import Dispatcher


class DesignTests(unittest.TestCase):
    def test_orders(self):
        for store in (1, 2):
            rows = plan(store)
            orders = []
            for i in range(0, len(rows), 3):
                group = [c for _, c in rows[i:i+3]]
                self.assertEqual(len(set((s, b) for s, b, _ in group)), 1)
                orders.append(tuple(m for _, _, m in group))
            self.assertCountEqual(orders, permutations(WAITS))
        for target in patience.LEVELS:
            orders = []
            for store in (1, 2):
                modes = [m for _, (_, b, m) in plan(store) if b == target]
                orders.extend(tuple(modes[i:i+3]) for i in range(0, len(modes), 3))
            self.assertCountEqual(orders, permutations(WAITS))
        for mode in WAITS:
            rows = [(s, b) for i in (1, 2) for _, (s, b, m) in plan(i) if m == mode]
            self.assertEqual(Counter(b for _, b in rows), {128: 6, 192: 6})
            for i in range(4):
                self.assertEqual(Counter(s[i] for s, _ in rows), {s: 3 for s in patience.SIZES})


class DecisionTests(unittest.TestCase):
    def setUp(self):
        self.d = Dispatcher(None, "alternate", 0, 600)
        self.d.window = ("timed", SECOND, 4*SECOND)

    def signal(self, room, at=2100000, age=1):
        self.d.events.append([at-age, at-age, 224*MIB, ["wait", 0, 0, room]])
        return self.d.extra(at)

    def test_below_threshold(self):
        self.assertIsNone(self.signal(64*MIB-1))
        self.assertIsNone(self.signal(80*MIB, age=FRESH+1))
        self.assertEqual(self.signal(96*MIB-1), 64*MIB)

    def test_initial_room_latches(self):
        self.assertIsNone(self.signal(96*MIB))
        self.assertIsNone(self.signal(80*MIB, 2699999))
        self.assertEqual(self.signal(80*MIB, 2700000), 64*MIB)

    def test_large_fits(self):
        self.assertEqual(self.signal(128*MIB), 128*MIB)

    def test_upgrade(self):
        self.assertIsNone(self.signal(128*MIB-1))
        self.assertEqual(self.signal(128*MIB, 2150000), 128*MIB)

    def test_deadlines(self):
        self.assertEqual(self.signal(96*MIB, 4*SECOND-FALLBACK), 64*MIB)
        self.assertIsNone(self.signal(64*MIB, 4*SECOND-RUNWAY+1))

    def test_intervening_grant_and_new_refill(self):
        self.assertIsNone(self.signal(100*MIB))
        self.d.events.append([2200000, 2200001, 224*MIB, ["admit", 0, 224*MIB]])
        self.assertIsNone(self.signal(128*MIB, 2300000))
        self.d.window = ("timed", 8*SECOND, 11*SECOND)
        self.assertEqual(self.signal(64*MIB, 9100000), 64*MIB)


class GapTests(unittest.TestCase):
    def setUp(self):
        self.deadline = 4*SECOND
        self.events = [
            [2100000, 2100001, 64*MIB, ["admit", 1, 64*MIB]],
            [2500000, 2500001, 0, ["released", 1]],
            [3000000, 3000001, 224*MIB, ["wait", 0, 0, 64*MIB]],
            [3000002, 3000003, 128*MIB, ["yield", 1]]]

    def test_return_and_new_signal(self):
        self.assertEqual(later_signal(self.events, 0, self.deadline),
                         dict(index=3, room_mib=64, remaining_ms=999.998))
        del self.events[1]
        self.assertIsNone(later_signal(self.events, 0, self.deadline))

    def test_stale_or_interrupted(self):
        self.events[-1][0] = 3000002+FRESH
        self.assertIsNone(later_signal(self.events, 0, self.deadline))
        self.events[-1][0] = 3000002
        self.events.insert(2, [2600000, 2600001, 224*MIB, ["admit", 0, 224*MIB]])
        self.assertIsNone(later_signal(self.events, 0, self.deadline))

    def test_insufficient_time_or_room(self):
        self.assertIsNone(later_signal(self.events, 0, 3000001+RUNWAY))
        self.events[2][-1][-1] -= 1
        self.assertIsNone(later_signal(self.events, 0, self.deadline))

    def test_stop_gap_at_first_of_grant_or_truncation(self):
        ps = [dict(signal=dict(sql_before_truncate_ms=x),
                   extra=dict(admitted=True, finish_before_truncate_ms=500))
              for x in (-20, 200, 600)]
        gaps = after_mapping(ps)
        self.assertEqual(gaps["sql_before_truncate"], 2)
        self.assertEqual(gaps["gap_ms"], dict(n=3, minimum=0, median=300, maximum=500))


class ArchiveTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        archive = HERE.parents[1] / "docs/evidence/ahti-selective/store1/trials.jsonl.gz"
        with gzip.open(archive, "rt") as f:
            next(f)
            cls.immediate, cls.fixed, cls.selective = [json.loads(next(f)) for _ in range(3)]

    def test_trial_order(self):
        with self.assertRaisesRegex(ValueError, "wrong mode"):
            trial(self.fixed, *plan(1)[2])

    def test_excluded_clock_discontinuity(self):
        archive = HERE.parents[1] / "docs/evidence/ahti-selective/excluded/trial6.jsonl.gz"
        with gzip.open(archive, "rt") as f:
            row = json.load(f)
        with self.assertRaisesRegex(ValueError, "clock uncertainty"):
            trial(row, *plan(2)[5])

    def test_fixed_cannot_skip_low_room_wait(self):
        with self.assertRaisesRegex(ValueError, "wrong wait"):
            trial(dict(self.selective, mode="fixed"), *plan(1)[1])

    def test_selective_cannot_delay_low_room(self):
        with self.assertRaisesRegex(ValueError, "wrong wait"):
            trial(dict(self.fixed, mode="selective"), *plan(1)[2])

    def test_wrong_timer(self):
        with self.assertRaisesRegex(ValueError, "trial order"):
            trial(dict(self.selective, wait_ms=0), *plan(1)[2])

    def test_missing_attempt(self):
        with self.assertRaisesRegex(ValueError, "attempt indices"):
            trial(dict(self.immediate, attempts=[]), *plan(1)[0])

    def test_delay_on_observed_attempts(self):
        fixed = trial(self.fixed, *plan(1)[1])
        selective = trial(self.selective, *plan(1)[2])
        self.assertAlmostEqual(delay(fixed["pulses"]), 601.115)
        self.assertEqual(delay(selective["pulses"]), 0)
        self.assertEqual(delay([dict(signal=dict(room_mib=80), extra=None)]), 0)


if __name__ == "__main__":
    unittest.main()
