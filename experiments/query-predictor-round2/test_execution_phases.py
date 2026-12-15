from unittest import TestCase, main
from unittest.mock import patch

from enforce import reference
from execution_phases import GAP, compare, labels, levels, schedule, trajectory, verify_marks


class PhaseTests(TestCase):
    def test_exact_reservations_and_clock(self):
        for batch, before, after in ((4096, 7897088, 11567104), (8192, 15794176, 23134208)):
            engine = levels(448, batch)
            self.assertEqual(engine[447:], [before, after])
            self.assertEqual(levels(447, batch), engine[:-1])
            marks = [dict(stage="batch" if isinstance(k, int) else k,
                          completed=k if isinstance(k, int) else 0,
                          engine=engine[k] if isinstance(k, int) else 0,
                          start_ns=i, end_ns=i+1, current=10, peak=20)
                     for i, k in enumerate(labels(448))]
            req = dict(start_ns=0, ready_ns=455, engine_peak=after,
                       steps=dict(timing=dict(collect_start_ns=2, collect_end_ns=451)))
            args = req, 448, batch, dict(kernel_peak=20), dict(kernel_peak=20)
            verify_marks(marks, *args)
            for field, value in (("completed", 447), ("engine", before),
                                 ("peak", 21), ("current", 0), ("end_ns", 452)):
                bad = list(marks)
                bad[450] = dict(bad[450], **{field: value})
                with self.assertRaises(ValueError):
                    verify_marks(bad, *args)
            with self.assertRaises(ValueError):
                verify_marks(marks[:-1], *args)

    def test_gap_must_persist(self):
        rows = [dict(timing="split", L=dict(peak=[GAP, GAP]+[2*GAP]*7))]
        self.assertIsNone(trajectory(rows, "L", 2))
        rows.append(dict(timing="delayed", L=dict(peak=[0]+[GAP]*8)))
        self.assertEqual(trajectory(rows, "L", 2)["first_stable"], 0)
        rows[1]["L"]["peak"][-1] += 1
        self.assertIsNone(trajectory(rows, "L", 2)["first_stable"])

    def test_controls_match_inputs_and_order(self):
        with patch("execution_phases.forecast", lambda _, i: dict(classification="estimated",
                                                                  plan=reference(i)[0])):
            cases = schedule("unused")
        self.assertEqual(len({c["job"]["input"]["id"] for c in cases}), 48)
        rows = []
        for a, b in zip(cases[::2], cases[1::2]):
            self.assertEqual(a["queries"][0]["plan"], b["queries"][0]["plan"])
            self.assertEqual(a["queries"][1]["plan"], b["queries"][1]["plan"])
            for c in (a, b):
                rows.append(dict(batches=c["batches"], repeat=c["repeat"], arm=c["arm"],
                                 first=c["first"], traced=c["job"]["handoff"]["trace_batches"],
                                 timing="other", failures=[], budget=c["job"]["budget"],
                                 held_peak=20, last_eight=0, first_crossing=None))
            self.assertNotEqual(rows[-1]["traced"], rows[-2]["traced"])
        self.assertEqual(compare(rows)["queries"], 12288)
        with self.assertRaises(ValueError):
            compare(rows[1:]+rows[1:2])


if __name__ == "__main__":
    main()
