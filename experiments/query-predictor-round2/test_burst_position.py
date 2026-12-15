from unittest import TestCase, main

from burst_position import JUMP, PASSES, PREFIXES, SETTINGS, check, compare, fixture
from test_sustained import series


def shifted(c, jump_at):
    # Reorder the two kinds of valid synthetic request without changing their grants.
    out = series(c)
    prefix = c["prefix"]
    by_size = [[r for r in out["rounds"] if r["index"] == i] for i in (0, 1)]
    small, large = by_size
    out["rounds"] = small[:prefix] + large + small[prefix:]
    for r in out["rounds"][jump_at-1:]:
        r["released"]["process_anon"] += JUMP
    return out


class PositionTests(TestCase):
    def test_return_and_fixed_time_hypotheses_are_distinguishable(self):
        rows = []
        for p in PREFIXES:
            for n in PASSES:
                for a in SETTINGS:
                    c = fixture(p, n, a)
                    rows.append(check(c, shifted(c, p+65 if a == "default" else 97)))
        moving, fixed = compare(rows)["groups"]
        self.assertEqual((moving["on_target"], moving["controls"]), (12, 0))
        self.assertTrue(moving["follows_return"])
        self.assertEqual((fixed["on_target"], fixed["controls"]), (4, 12))
        self.assertFalse(fixed["follows_return"])
        with self.assertRaises(ValueError):
            compare(rows[:-1] + [rows[0]])

    def test_end_control_has_no_return_sample(self):
        c = fixture(64, 1, "default")
        r = check(c, shifted(c, 97))
        self.assertEqual(r["probe_changes"]["97"], JUMP)
        for k in ("return_change", "first_small", "next_eight", "last_eight"):
            self.assertIsNone(r[k])

    def test_one_pair_spike_and_wrong_schedule(self):
        c = fixture(48, 1, "one")
        out = shifted(c, 129)
        out["rounds"][112]["released"]["process_anon"] += JUMP
        r = check(c, out)
        self.assertEqual(r["return_change"], JUMP)
        self.assertEqual((r["next_eight"], r["last_eight"]), (0, 0))
        out["rounds"][112]["index"] = 1
        with self.assertRaises(ValueError):
            check(c, out)


if __name__ == "__main__":
    main()
