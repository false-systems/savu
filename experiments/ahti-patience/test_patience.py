"""Pin timing, single-stall eligibility, coverage and matched workloads."""
from collections import Counter
import copy
import gzip
from itertools import permutations
import json
import unittest

from patience import FALLBACK, FRESH, HERE, LEVELS, MIB, RUNWAY, SECOND, SIZES, WAITS, plan
from replay_patience import audit, by_room, candidates, during_wait, trial
from run_patience import Dispatcher

ARCHIVE = HERE.parents[1] / "docs/evidence/ahti-patience/store1/trials.jsonl.gz"


class PlanTests(unittest.TestCase):
    def test_orders_and_levels(self):
        for store in (1, 2):
            rows = plan(store)
            orders = []
            for i in range(0, 18, 3):
                block = [c for _, c in rows[i:i+3]]
                self.assertEqual(len(set((s, b) for s, b, _ in block)), 1)
                orders.append(tuple(w for _, _, w in block))
            self.assertCountEqual(orders, permutations(WAITS))
            self.assertEqual(Counter(b for _, (_, b, _) in rows), {n: 9 for n in LEVELS})

    def test_position_balance(self):
        for wait in WAITS:
            rows = [s for store in (1, 2) for _, (s, _, w) in plan(store) if w == wait]
            for i in range(4):
                self.assertEqual(Counter(s[i] for s in rows), {s: 3 for s in SIZES})

    def test_orders_by_target(self):
        for target in LEVELS:
            orders = []
            for store in (1, 2):
                waits = [w for _, (_, b, w) in plan(store) if b == target]
                orders.extend(tuple(waits[i:i+3]) for i in range(0, len(waits), 3))
            self.assertCountEqual(orders, permutations(WAITS))

    def test_initial_room_counts_misses_and_late_returns(self):
        def pulse(room, margin):
            return dict(signal=dict(room_mib=room, remaining_ms=1000, delay_ms=155),
                        extra=None if margin is None else
                        dict(mib=128, admitted=True, finish_before_truncate_ms=margin))
        ps = [pulse(64, None), pulse(95.99, -1), pulse(96, 1), pulse(128, 1)]
        result = by_room([dict(wait_ms=w, pulses=ps) for w in (0, 900)])
        self.assertEqual((result[64]["n"], result[64]["finished_large"]), (2, 0))
        self.assertEqual(result[64]["total_delay_ms"], 155)
        self.assertEqual((result[96]["n"], result[96]["finished_large"]), (1, 1))

    def test_time_for_nominal_wait(self):
        ps = [dict(signal=dict(room_mib=96, remaining_ms=ms), extra=None) for ms in (1449, 1450)]
        rows = [dict(wait_ms=w, pulses=ps) for w in (600, 900)]
        self.assertEqual(by_room(rows, full_wait=True)[96]["n"], 1)

    def test_server_probe_must_fit_entire_wait(self):
        # The wall clock offset lies between 90 and 100 ns.
        row = dict(clocks=[[0, 100, 10]], trace=[], probes=[
            [1099, 1110, MIB, 9*MIB, MIB, 1],
            [1100, 1200, MIB, 2*MIB, 0, 0],
            [1800, 2089, MIB, MIB, 0, 0],
            [2089, 2090, MIB, 0, MIB, 1]])
        self.assertEqual(during_wait(row, 1, 2),
                         dict(probes=2, held_change_mib=-1, max_reserved_mib=0, max_slots=0))
        self.assertEqual(during_wait(row, 1, 1), dict(probes=0))


class TimingTests(unittest.TestCase):
    def setUp(self):
        self.d = Dispatcher(None, "alternate", 0, 600)
        self.d.window = ("timed", SECOND, 4*SECOND)

    def signal(self, at, size=64*MIB, age=1):
        self.d.events.append([at-age, at-age, 224*MIB, ["wait", 0, 0, size]])
        return self.d.extra(at)

    def test_timeout_and_new_signal(self):
        self.assertIsNone(self.signal(2100000))
        self.assertIsNone(self.signal(2699999))
        self.assertIsNone(self.signal(2700000, age=FRESH+1))
        self.assertEqual(self.signal(2700001), 64*MIB)

    def test_upgrade_immediately(self):
        self.assertIsNone(self.signal(2100000))
        self.assertEqual(self.signal(2150000, 128*MIB), 128*MIB)

    def test_fallback_and_last_safe_attempt(self):
        self.assertIsNone(self.signal(4*SECOND-FALLBACK-1))
        self.assertEqual(self.signal(4*SECOND-FALLBACK), 64*MIB)
        self.assertEqual(self.signal(4*SECOND-RUNWAY), 64*MIB)
        self.assertIsNone(self.signal(4*SECOND-RUNWAY+1))

    def test_no_reservation_from_expired_capacity(self):
        self.assertIsNone(self.signal(2100000))
        self.assertIsNone(self.signal(2800000, 64*MIB-1))

    def test_another_grant_ends_the_stall(self):
        self.assertIsNone(self.signal(2100000))
        self.d.events.append([2200000, 2200001, 224*MIB, ["admit", 0, 224*MIB]])
        self.assertIsNone(self.signal(2900000, 128*MIB))
        self.d.window = ("timed", 8*SECOND, 11*SECOND)
        self.assertEqual(self.signal(9400000, 128*MIB), 128*MIB)

    def test_historical_replay_stops_at_grant(self):
        self.signal(2100000)
        self.d.events.extend([[2100000, 2100001, 128*MIB, ["yield", 1]],
                              [2200000, 2200001, 224*MIB, ["admit", 0, 224*MIB]]])
        self.signal(2900000, 128*MIB)
        self.d.events.append([2900000, 2900001, 128*MIB, ["yield", 1]])
        result = candidates(dict(events=self.d.events, attempts=[]), dict(opened=SECOND, deadline=4*SECOND))
        self.assertEqual(result, [(2100000, 64*MIB)])


class ArchiveTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        with gzip.open(ARCHIVE, "rt") as f:
            next(f)
            cls.rows = [json.loads(next(f)) for _ in range(3)]

    def test_edited_policy(self):
        with self.assertRaisesRegex(ValueError, "trial order"):
            trial(dict(self.rows[0], wait_ms=900), *plan(1)[0])

    def test_wrong_calibration(self):
        row = copy.deepcopy(self.rows[1])
        row["calibration"][3] += 8*MIB
        with self.assertRaisesRegex(ValueError, "calibration mismatch"):
            trial(row, *plan(1)[1])

    def test_missing_grant_record(self):
        with self.assertRaisesRegex(ValueError, "attempt indices"):
            audit(dict(self.rows[1], attempts=[]), {})

    def test_early_attempt(self):
        row = copy.deepcopy(self.rows[2])
        signals = {}
        audit(row, signals)
        first = next(t for _, t, v in signals.values() if v < 128*MIB)
        event = next(e for e in row["events"] if e[0] == first and e[3] == ["yield", 1])
        event[2:] = [64*MIB, ["wait", 1, 0, 0]]
        with self.assertRaisesRegex(ValueError, "wrong wait"):
            audit(row, {})

    def test_exact_bytes_and_drift(self):
        t = trial(self.rows[2], *plan(1)[2])
        upgrades = [p for p in t["pulses"] if p["signal"] and p["signal"].get("upgrade")]
        self.assertTrue(upgrades)
        for p in upgrades:
            self.assertEqual(p["extra"]["mib"], 128)
            self.assertLess(p["signal"]["room_mib"], 128)
            self.assertGreaterEqual(p["extra"]["available_mib"], 128)


if __name__ == "__main__":
    unittest.main()
