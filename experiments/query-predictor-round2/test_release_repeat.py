from unittest import TestCase, main
from unittest.mock import patch

from enforce import reference
from release_repeat import BATCHES, HALF, JUMP, check, compare, schedule, separation
from test_single_worker import measured


def cases():
    with patch("release_order.forecast", lambda _, i: dict(classification="estimated",
                                                           plan=reference(i)[0])):
        return schedule("unused")


def trace(c):
    out = measured(c)
    for r in out["rounds"]:
        r["drop_b_first"] = False
    r = out["rounds"][95]
    r["drop_b_first"] = c["first"] == "B"
    r["remaining"] = r["requests"][0 if r["drop_b_first"] else 1]["response_grant"]
    out["held"] = dict(r["released"], reserved=r["both"])
    if c["first"] == "A":
        r["released"]["process_anon"] += HALF
    for later in out["rounds"][96:]:
        later["released"]["process_anon"] += JUMP//2
    return out


class RepeatTests(TestCase):
    def test_sizes_and_matched_orders(self):
        fixtures = cases()
        self.assertEqual(len({c["job"]["input"]["id"] for c in fixtures}), 96)
        for a, b in zip(fixtures[::2], fixtures[1::2]):
            self.assertEqual({a["first"], b["first"]}, {"A", "B"})
            for field in ("batches", "arm", "repeat", "additional"):
                self.assertEqual(a[field], b[field])
        rows = [check(c, trace(c)) for c in fixtures]
        results = compare(rows)
        self.assertEqual(results["queries"], 24576)
        self.assertEqual([s["batches"] for s in results["studies"]], list(BATCHES))
        for study in results["studies"]:
            for group in study["groups"]:
                self.assertEqual(group["counts"], dict(split=8, delayed=8, other=0))
                self.assertEqual(group["held_peak"]["gap"], 0)
        with self.assertRaises(ValueError):
            compare(rows[1:]+rows[1:2])

    def test_rejects_wrong_size_or_mistimed_sample(self):
        c = cases()[0]
        for field, value in (("reserved", 0), ("kernel_peak", 21), ("total_peak", 12)):
            out = trace(c)
            out["held"][field] = value
            with self.assertRaises(ValueError):
                check(c, out)
        with self.assertRaises(ValueError):
            check(dict(c, batches=BATCHES[1]), trace(c))

    def test_gap_requires_both_classes_and_strict_separation(self):
        rows = [dict(timing="split", peak=30)]
        self.assertIsNone(separation(rows, "peak")["gap"])
        rows.append(dict(timing="delayed", peak=20))
        self.assertEqual(separation(rows, "peak")["gap"], 10)
        rows.append(dict(timing="delayed", peak=31))
        self.assertEqual(separation(rows, "peak")["gap"], -1)


if __name__ == "__main__":
    main()
