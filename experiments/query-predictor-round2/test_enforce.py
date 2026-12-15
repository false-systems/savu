from unittest import TestCase, main

from enforce import case, check


class EnforcementTests(TestCase):
    def test_refused_means_no_factory(self):
        c = case("short", 229376, 4096, "short")
        self.assertEqual(c["job"]["budget"], 39777295)
        self.assertEqual(c["expected"], "refused")
        out = dict(outcome="refused", host_limit=39777295, plan=c["plan"],
                   final_reserved=0, steps=dict(factory=0, rows=0, executions=0, encodes=0))
        self.assertEqual(check(c, out)["failures"], [])
        out["steps"]["factory"] = 1
        self.assertIn("work after refusal", check(c, out)["failures"])

    def test_matched_histogram_and_held_charge(self):
        a = case("a", 229376, 4096, "exact", "last_new")
        b = case("b", 229376, 4096, "exact", "last_duplicate")
        p = a["plan"]
        self.assertEqual(p, b["plan"])
        self.assertEqual(b["capacities"]["engine_peak"] - a["capacities"]["engine_peak"],
                         14*262144)
        out = dict(outcome="complete", host_limit=p["total"], plan=p, final_reserved=0,
                   steps=dict(factory=1, rows=1835008, executions=1, encodes=1),
                   at_factory=p["total"], at_output=p["total"], at_encode=p["total"],
                   work_grant=p["work"], response_grant=p["response_bound"],
                   held=p["response_bound"], response_bytes=16*229376,
                   engine_limit=p["engine_pool"], work_peak=p["work"],
                   total_peak=p["total"], **a["capacities"])
        self.assertEqual(check(a, out)["failures"], [])
        out["held"] = 0
        out["engine_limit"] += 1
        out["work_peak"] += 1
        self.assertEqual(check(a, out)["failures"], ["response", "engine cap", "work"])


if __name__ == "__main__":
    main()
