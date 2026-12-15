from unittest import TestCase, main
from unittest.mock import patch

from enforce import reference
from sustained import MIB, PAIRS, check, compare, fixture, indices, schedule
from test_parallel import sample


def series(c):
    memory = dict(reserved=0, live=1, total_peak=13, current=12, kernel_peak=20,
                  cgroup_anon=9, process_anon=10)
    rounds = []
    for i in indices(c["pattern"]):
        pair = sample(c["queries"][i])
        rounds.append(dict(index=i, requests=pair["requests"], elapsed_ns=pair["elapsed_ns"],
                           both=pair["both"], remaining=pair["remaining"], released=memory.copy()))
    return dict(host_limit=c["job"]["budget"], plans=[q["plan"] for q in c["queries"]],
                rounds=rounds, pattern=c["job"]["handoff"]["sustained"], baseline=memory.copy(),
                idle=memory.copy(), joined=memory.copy(), optimized=True, elapsed_ns=PAIRS*101,
                isolation=dict(peak=23), allocator=pair["allocator"])


class SustainedTests(TestCase):
    def test_repeat_changes_sizes_and_requires_three_matched_passes(self):
        def forecast(_, inputs):
            return dict(classification="estimated", plan=reference(inputs)[0])

        with patch("sustained.forecast", forecast):
            cases = schedule("unused", study_repeat=True)
        self.assertEqual(len(cases), 24)
        self.assertEqual(len({c["job"]["input"]["id"] for c in cases}), 24)
        rows = []
        for c in cases:
            for q in c["queries"]:
                i = q["job"]["input"]
                self.assertEqual(i["rows"], 384*i["batch_rows"])
                self.assertIn(i["domain"], (196608, 393216))
            self.assertEqual(c["job"]["budget"], 55406592 if c["pattern"] == "small" else 106393600)
            rows.append(check(c, series(c)))
        self.assertEqual(compare(rows, study_repeat=True)["total_queries"], 6144)
        with self.assertRaises(ValueError):
            compare(rows[:-1], study_repeat=True)
        with self.assertRaises(ValueError):
            compare(rows[:16])

    def test_peak_miss_is_distinct_from_an_idle_miss(self):
        c = fixture("small", 1, "default")
        out = series(c)
        peak = out["host_limit"] + 1
        for r in out["rounds"][64:]:
            r["released"]["kernel_peak"] = peak
        for name in ("idle", "joined"):
            out[name]["kernel_peak"] = peak
        out["isolation"]["peak"] = peak
        out["rounds"][65]["released"]["current"] = peak
        r = check(c, out)
        self.assertEqual(r["failures"], [])
        self.assertEqual((r["first_crossing"], r["first_idle_crossing"]), (65, 66))
        self.assertFalse(r["flat_peak"])
        self.assertTrue(r["flat_windows"])

    def test_burst_compares_small_windows(self):
        c = fixture("burst", 2, "one")
        out = series(c)
        for i, r in enumerate(out["rounds"]):
            s = r["released"]
            s["total_peak"] = 20*MIB if i < 32 else 120*MIB
            s["process_anon"] += (0 if i < 32 else 50 if i < 96 else 4)*MIB
        out["idle"]["total_peak"] = out["joined"]["total_peak"] = 120*MIB
        r = check(c, out)
        self.assertEqual(r["failures"], [])
        self.assertEqual(r["anonymous_change"], 4*MIB)
        self.assertFalse(r["flat_windows"])

    def test_worker_replacement_and_early_release(self):
        c = fixture("alternating", 1, "default")
        out = series(c)
        out["rounds"][41]["requests"][0]["thread"] = "new"
        out["rounds"][62]["remaining"] = 0
        self.assertEqual(check(c, out)["failures"], ["pair 42 changed workers",
                                                   "pair 63 release sequence"])
        out["rounds"][3]["index"] = 0
        with self.assertRaises(ValueError):
            check(c, out)

    def test_incomplete_or_reversed_series(self):
        c = fixture("large", 2, "one")
        out = series(c)
        out["rounds"][42]["released"]["kernel_peak"] = 19
        with self.assertRaises(ValueError):
            check(c, out)
        out = series(c)
        out["rounds"].pop()
        with self.assertRaises(ValueError):
            check(c, out)


if __name__ == "__main__":
    main()
