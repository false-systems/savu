"""Pin exact eligibility, clock boundaries and matched SQL grants."""
import unittest

from headroom import FRESH, MIB, QUERY, RUNWAY, first_turn, overlap, release, report

STOP = 4_000_000


class TurnTests(unittest.TestCase):
    def setUp(self):
        self.events = [
            [1_000_000, 1_000_001, QUERY, ["wait", 0, 0, 64*MIB]],
            [1_000_005, 1_000_006, 128*MIB, ["yield", 1]],
            [2_000_000, 2_000_001, QUERY, ["wait", 0, 0, 128*MIB]],
            [2_000_010, 2_000_011, 128*MIB, ["admit", 1, 128*MIB]]]

    def test_move_observation_only(self):
        self.assertEqual(first_turn(self.events, {3}, 500000, STOP, 4), 1)
        self.assertEqual(first_turn(self.events, {3}, 500000, STOP, 2), 3)
        self.assertIsNone(first_turn(self.events, set(), 500000, STOP, 2))

    def test_exact_time_and_capacity(self):
        self.events[1][0] = 1_000_001+FRESH
        deadline = self.events[1][0]+RUNWAY
        self.assertEqual(first_turn(self.events, set(), 0, deadline, 2), 1)
        self.assertIsNone(first_turn(self.events, set(), 0, deadline-1, 2))
        self.events[1][0] += 1
        self.assertIsNone(first_turn(self.events, set(), 0, deadline+1, 2))

    def test_pending_bytes_and_publication(self):
        self.assertIsNone(first_turn(self.events, set(), 1_000_001, STOP, 4))
        for bad in (["wait", 0, 1, 64*MIB], ["wait", 0, 0, 64*MIB-1]):
            self.events[0][3] = bad
            self.assertIsNone(first_turn(self.events, set(), 0, STOP, 4))

    def test_disagreeing_grants_rejected(self):
        with self.assertRaisesRegex(ValueError, "unpaired"):
            report([dict(turns={2: {}, 3: {}, 4: {}}, grants={2: 10, 3: 10, 4: 5})])


class ReleaseTests(unittest.TestCase):
    def setUp(self):
        self.row = dict(events=[
            [80, 81, QUERY, ["wait", 0, 0, 160*MIB]],
            [85, 86, 128*MIB, ["yield", 1]],
            [110, 115, QUERY, ["admit", 0, QUERY]],
            [410, 411, 0, ["released", 0, 0]]],
            jobs=[[[0, 116, [120, 400, 200], 411]], []],
            clocks=[[0, 100, 10], [500000, 500100, 500010]],
            probes=[[120099, 121000, 0, 0, 1, 1],  # may start before the HTTP request
                    [130100, 131090, 0, 0, 0, 1],
                    [150100, 151090, 0, 0, 1, 1]],
            trace=[[99, 800*MIB, 100*MIB, 640*MIB, 640*MIB],
                   [105, 704*MIB, 100*MIB, 544*MIB, 544*MIB],
                   [118, 700*MIB, 100*MIB, 540*MIB, 540*MIB],
                   [140, 500*MIB, 100*MIB, 340*MIB, 340*MIB],
                   [170, 400*MIB, 100*MIB, 240*MIB, 240*MIB]])
        self.fill = dict(baseline=[0, 0, 0, 128*MIB, 128*MIB], target=512*MIB)

    def outcome(self, start=100, end=200):
        return release(self.row, self.fill, ["ram", "release", start, end, 0], 1, 2)

    def test_partial_charge_and_post_grant_samples(self):
        r = self.outcome()
        self.assertEqual(r["phase"], "during")
        self.assertEqual(r["partial"]["released_mib"], 96)
        self.assertEqual(r["after_grant_shmem_mib"], 412)
        self.assertEqual(r["slot_lead_ms"], 0.069)
        self.assertEqual(r["after_slot_shmem_mib"], 212)
        self.assertEqual(r["after_pool_shmem_mib"], 112)

    def test_straddling_is_not_during(self):
        self.assertEqual(self.outcome(start=113)["phase"], "straddled")
        self.assertEqual(self.outcome(end=115)["phase"], "straddled")
        self.assertEqual(self.outcome(start=116)["phase"], "before")
        self.assertEqual(self.outcome(end=110)["phase"], "after")

    def test_no_credit_for_mismatched_shmem(self):
        self.row["trace"][0][4] -= 1
        self.assertNotIn("partial", self.outcome())

    def test_do_not_extend_probe_past_release(self):
        r = overlap(self.row, 2, 151, 128*MIB)
        self.assertIn("slot_lead_ms", r)
        self.assertNotIn("pool_lead_ms", r)

    def test_wrong_job_rejected(self):
        self.row["jobs"][0][0][-1] += 1
        with self.assertRaisesRegex(ValueError, "SQL job mismatch"):
            self.outcome()


if __name__ == "__main__":
    unittest.main()
