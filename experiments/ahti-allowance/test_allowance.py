"""Check the sweep design, replay boundaries and diagnostic arithmetic."""
from collections import Counter
import gzip
import json
import unittest

from allowance import CEILING, CHUNK, EXTRAS, HERE, MIB, ORDER, PLAN, budget
from replay_allowance import KIB, change, fits_without_margin, growth, trial, turns

ARCHIVE = HERE.parents[1] / "docs/evidence/ahti-allowance/trials.jsonl.gz"


class PlanTests(unittest.TestCase):
    def test_matched_and_balanced(self):
        self.assertEqual(len(PLAN), 32)
        for extra in EXTRAS:
            self.assertEqual(tuple((p, sizes) for p, (sizes, e) in PLAN if e == extra), ORDER)
        for i in range(0, 32, 4):
            self.assertCountEqual([e for _, (_, e) in PLAN[i:i+4]], EXTRAS)
        for i in range(4):
            self.assertEqual(Counter(e for _, (_, e) in PLAN[i::4]), {e: 2 for e in EXTRAS})

    def test_fixed_outer_ceiling(self):
        for extra in EXTRAS:
            _, amount, allowance = budget(extra)
            self.assertEqual(amount, extra*MIB)
            self.assertEqual((6 << 30) - allowance + amount, CEILING)

    def test_refusals_at_exact_boundary_and_clipped_zero(self):
        self.assertTrue(fits_without_margin(CHUNK-MIB, CHUNK, 1))
        self.assertFalse(fits_without_margin(CHUNK-MIB-1, CHUNK, 1))
        self.assertFalse(fits_without_margin(0, CHUNK, 16))
        with self.assertRaisesRegex(ValueError, "refusal arithmetic"):
            fits_without_margin(0, CHUNK, 64)


class TurnTests(unittest.TestCase):
    def setUp(self):
        self.events = [[10, 11, 128*MIB, ["yield", 1]],
                       [12, 13, 224*MIB, ["wait", 0, 0, 128*MIB]],
                       [14, 15, 128*MIB, ["yield", 1]]]

    def test_exact_fit_and_time_boundaries(self):
        self.assertEqual(turns(self.events, 10, 16)["fits_after_done"], 1)
        self.assertEqual(turns(self.events, 11, 16)["fits_after_done"], 0)
        self.assertEqual(turns(self.events, 10, 15)["observed"], 0)
        self.events[1][3][-1] -= 1
        self.assertEqual(turns(self.events, 10, 16)["fits"], 0)

    def test_no_intervening_writer_or_pending_permit(self):
        self.events[1][3][2] = CHUNK
        self.assertEqual(turns(self.events, 10, 16)["observed"], 0)
        self.events[1][3][2] = 0
        self.events.insert(2, [13, 14, CHUNK, ["admit", 2, CHUNK]])
        self.assertEqual(turns(self.events, 10, 16)["observed"], 0)


class ChangeTests(unittest.TestCase):
    def setUp(self):
        self.pair = [[10, 11, CEILING-CHUNK, MIB, MIB, 0, MIB],
                     [20, 21, CEILING+256*KIB, MIB, MIB+CHUNK, CHUNK, MIB+128*KIB]]

    def measure(self, grants=((), ())):
        return change(self.pair, 9, ["ram", "append", 12, 19, CHUNK], 22, grants)

    def test_file_already_includes_shmem(self):
        c = self.measure()
        self.assertTrue(c["exact"])
        self.assertEqual(c["spare_kib"], 0)
        self.assertEqual(c["extra_kib"], 256)
        self.assertEqual(c["other_file_kib"], 0)
        self.assertEqual(c["residual_kib"], 128)

    def test_stale_shmem_is_retained_and_flagged(self):
        self.pair[1][5] -= 4096
        self.assertFalse(self.measure()["exact"])

    def test_strict_thresholds_and_negative_changes(self):
        self.pair[1][2] = CEILING+MIB
        one = self.measure()
        self.pair[1][2] = CEILING-4096
        g = growth([one, self.measure()])
        self.assertEqual(g["above_mib"], {0: 1, 1: 0, 4: 0, 16: 0})
        self.assertEqual(g["negative"], 1)

    def test_permit_overlap_at_edges(self):
        self.assertEqual(self.measure(([(9, 10)], [(22, 23)]))["overlap"], [])
        self.assertEqual(self.measure(([(9, 11)], [(21, 22)]))["overlap"], ["sql", "worker"])

    def test_snapshots_must_surround_sync_and_follow_grant(self):
        for index, field, value in [(0, 0, 8), (0, 1, 13), (1, 0, 18), (1, 1, 23)]:
            with self.subTest(index=index, field=field):
                self.setUp()
                self.pair[index][field] = value
                with self.assertRaisesRegex(ValueError, "bracket clock"):
                    self.measure()


class ArchiveTests(unittest.TestCase):
    def setUp(self):
        with gzip.open(ARCHIVE, "rt") as f:
            next(f)
            self.row = json.loads(next(f))

    def test_wrong_budget(self):
        self.row["budget"][2] -= 1
        with self.assertRaisesRegex(ValueError, "guard allowance"):
            trial(self.row, *PLAN[0])

    def test_missing_pair(self):
        self.row["moves"][0]["brackets"].pop()
        with self.assertRaisesRegex(ValueError, "bracket count"):
            trial(self.row, *PLAN[0])

    def test_negative_counter(self):
        self.row["moves"][0]["brackets"][0][0][-1] = -1
        with self.assertRaisesRegex(ValueError, "bracket sample"):
            trial(self.row, *PLAN[0])


if __name__ == "__main__":
    unittest.main()
