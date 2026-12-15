from unittest import TestCase, main
from unittest.mock import patch

from enforce import reference
from work_hold import compare, release, schedule


class HoldTests(TestCase):
    def test_requires_post_boundary_sample_before_drop(self):
        def mark(t, stage, charge):
            return dict(start_ns=t, end_ns=t+1, current=charge, peak=100,
                        stage=stage, completed=0, engine=0)

        large = [mark(10, "batch", 80)]*227
        small = [mark(1, "encoded", 70), mark(12, "before_drop", 80),
                 mark(15, "work_dropped", 50)]
        r = release(small, large, True)
        self.assertEqual((r["drop_change"], r["wait_ns"], r["offset_ns"]), (-30, 10, 1))
        small[1] = mark(9, "before_drop", 80)
        with self.assertRaises(ValueError):
            release(small, large, True)
        self.assertFalse(release(small, large, False)["dropped_before"])
        small[1] = mark(12, "encoded", 80)
        with self.assertRaises(ValueError):
            release(small, large, True)

    def test_matched_schedule_and_missing_class(self):
        with patch("work_hold.forecast", lambda _, i: dict(classification="estimated",
                                                           plan=reference(i)[0])):
            cases = schedule("unused")
        self.assertEqual(len({c["job"]["input"]["id"] for c in cases}), 48)
        rows = []
        for a, b in zip(cases[::2], cases[1::2]):
            self.assertEqual([q["plan"] for q in a["queries"]], [q["plan"] for q in b["queries"]])
            for c in (a, b):
                setup = c["job"]["handoff"]
                self.assertTrue(setup["trace_batches"] and setup["sample_held"])
                hold = setup["hold_small_work"]
                rows.append(dict(batches=c["batches"], repeat=c["repeat"], arm=c["arm"],
                                 first=c["first"], hold=hold, failures=[], budget=c["job"]["budget"],
                                 id=c["job"]["input"]["id"], timing="delayed", L=dict(peak=[10]),
                                 both_paid=True, encoded_before=True, dropped_before=not hold,
                                 current224=10, peak224=10+int(hold), growth224=0, held_peak=20,
                                 last_eight=1, wait_ns=2, pair_ns=4, first_crossing=None))
            self.assertNotEqual(rows[-1]["hold"], rows[-2]["hold"])
        result = compare(rows)
        self.assertEqual(result["queries"], 12288)
        self.assertTrue(all(g["first_stable"] is None for g in result["groups"]))
        self.assertEqual(result["pairs"][0]["median_change"]["peak224"], 1)
        with self.assertRaises(ValueError):
            compare(rows[1:]+rows[1:2])


if __name__ == "__main__":
    main()
