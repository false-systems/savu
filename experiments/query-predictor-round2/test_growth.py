from itertools import combinations_with_replacement
from unittest import TestCase, main

from growth import check, exact, history, limits


class CapacityTests(TestCase):
    def test_blind_limits_cover_small_histories(self):
        for arrivals in combinations_with_replacement(range(1, 17), 5):
            p = exact(arrivals, 1024)
            bound = limits(5120, 1024, arrivals[-1])
            self.assertLessEqual(p["count_bytes"], bound["count_bytes"])
            self.assertLessEqual(p["key_bytes"], bound["key_bytes"])
            self.assertLessEqual(max(p["reservations"]), bound["pool_bytes"])
        self.assertEqual(limits(5120, 1024, None), limits(5120, 1024, 5120))
        with self.assertRaises(ValueError):
            limits(5120, 1024, 0)

    def test_history_can_break_the_equal_capacity_assumption(self):
        def counts(first, burst):
            a = list(history(6000123, 8192, 777777, first, burst))
            return exact(a, 8192)["count_bytes"]
        self.assertEqual(counts(0, False), 8699904)
        self.assertEqual(counts(1519, False) - counts(1520, False), 6217728)
        self.assertNotEqual(counts(1519, False), counts(1519, True))

    def test_checker_catches_offsetting_errors_and_missing_growth(self):
        a = [600, 800, 900]
        p = exact(a, 1024)
        case = dict(job=dict(input=dict(id="fault"), groups=900), exact=p,
                    limits=limits(3072, 1024, 900),
                    grant=dict(work=50000, total=65000, engine_pool=50000,
                               result_capacity=20000, response_bound=14400))
        trace = dict(arrivals=a, reservations=p["reservations"], key_bytes=p["key_bytes"],
                     count_bytes=p["count_bytes"], work_peak=50000, total_peak=50000,
                     final_reserved=0, response_bytes=14400)
        out = dict(trace=trace, grant=case["grant"])
        self.assertEqual(check(case, out)["failures"], [])
        trace["key_bytes"] -= 8
        trace["count_bytes"] += 8
        trace["reservations"] = trace["reservations"][1:]
        self.assertEqual(check(case, out)["failures"],
                         ["key_bytes", "count_bytes", "reservations"])
        trace["arrivals"][0] -= 1
        with self.assertRaises(ValueError):
            check(case, out)


if __name__ == "__main__":
    main()
