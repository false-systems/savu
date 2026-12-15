from unittest import TestCase, main
from unittest.mock import patch

from enforce import reference
from release_order import ARMS, HALF, JUMP, ORDERS, check, compare, fixture, schedule
from test_single_worker import measured


def trace(c):
    out = measured(c)
    for r in out["rounds"]:
        r["drop_b_first"] = False
    r = out["rounds"][95]
    r["drop_b_first"] = c["first"] == "B"
    r["remaining"] = r["requests"][0 if r["drop_b_first"] else 1]["response_grant"]
    # Synthetic large-first split and small-first delayed rise, whichever worker.
    if r["remaining"] == 3145728:
        r["released"]["process_anon"] += HALF
    for r in out["rounds"][96:]:
        r["released"]["process_anon"] = 10 + JUMP
    return out


class ReleaseTests(TestCase):
    def test_only_pair_96_can_reverse_and_balance_must_match(self):
        for arm in ARMS:
            for first in ORDERS:
                c = fixture(arm, 1, "default", first)
                out = trace(c)
                self.assertEqual(check(c, out)["failures"], [])
                probe = out["rounds"][95]
                probe["remaining"] = probe["both"]-probe["remaining"]
                self.assertIn("pair 96 release sequence", check(c, out)["failures"])
                probe["drop_b_first"] = not probe["drop_b_first"]
                with self.assertRaises(ValueError):
                    check(c, out)
                out = trace(c)
                out["rounds"][96]["drop_b_first"] = True
                with self.assertRaises(ValueError):
                    check(c, out)
                del out["rounds"][96]["drop_b_first"]
                with self.assertRaises(ValueError):
                    check(c, out)

    def test_reversing_workers_preserves_size_contrast(self):
        with patch("release_order.forecast", lambda _, i: dict(classification="estimated",
                                                               plan=reference(i)[0])):
            cases = schedule("unused")
        self.assertEqual(len({c["job"]["input"]["id"] for c in cases}), 32)
        rows = [check(c, trace(c)) for c in cases]
        for group in compare(rows)["groups"]:
            for block in group["blocks"]:
                changes = block["large_first_minus_small_first"]
                self.assertEqual(changes["early"], [HALF]*4)
                self.assertEqual(changes["step"], [-HALF]*4)
                for order in block["orders"]:
                    self.assertEqual(order["split"], 4 if order["large_first"] else 0)
                    self.assertEqual(order["delayed"], 0 if order["large_first"] else 4)
                    self.assertEqual(order["sustained"], 4)
        with self.assertRaises(ValueError):
            compare(rows[1:]+rows[1:2])


if __name__ == "__main__":
    main()
