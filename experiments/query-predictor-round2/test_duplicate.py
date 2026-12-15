"""Small algebraic checks, independent of recorded SQL observations."""
from unittest import TestCase, main

from duplicate import corrected, model
from growth import pool


def fixture(groups, first=895):
    inputs = dict(rows=8*groups, batch_rows=4096, domain=groups)
    job = dict(input=inputs, groups=groups, first=first)
    v2 = dict(group_cap=groups, stable=1, overlap=1, work=1, response_bound=16*groups)
    return model(job, v2)


class DuplicateChecks(TestCase):
    def test_only_hash_capacity_needs_one_extra_entry(self):
        low, equal, high = map(fixture, (229375, 229376, 229377))
        self.assertEqual(low["grant"]["engine_pool"], low["corrected"]["engine_pool"])
        self.assertEqual(high["grant"]["engine_pool"], high["corrected"]["engine_pool"])
        self.assertEqual(equal["corrected"]["engine_pool"] - equal["grant"]["engine_pool"],
                         14 * 262144)
        for case in (low, equal, high):
            self.assertEqual(case["corrected"]["response_bound"], 16*case["job"]["groups"])
            self.assertEqual(case["corrected"]["result_capacity"], case["grant"]["result_capacity"])
            self.assertLessEqual(case["history"]["work"], case["corrected"]["work"])

    def test_history_does_not_change_blind_grant(self):
        a, b = fixture(229376, 895), fixture(229376, 896)
        self.assertEqual(a["corrected"], b["corrected"])
        self.assertNotEqual(a["history"], b["history"])
        for c in (a, b):
            p = c["exact"]
            self.assertEqual(p["reservations"][-1],
                             pool(229377, 4096, p["key_bytes"]+p["count_bytes"]))

    def test_reject_out_of_scope_batch(self):
        with self.assertRaises(ValueError):
            corrected(dict(rows=1000000, batch_rows=1024, domain=80000), dict(group_cap=80000))


if __name__ == "__main__":
    main()
