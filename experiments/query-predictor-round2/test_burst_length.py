from copy import deepcopy
from unittest import TestCase, main
from unittest.mock import patch

from burst_length import JUMP, LENGTHS, check, compare, fixture, schedule
from enforce import reference
from test_sustained import series


def measured(c, rise=0):
    out = series(c)
    rounds = out["rounds"]
    small = deepcopy(next(r for r in rounds if r["index"] == 0))
    large = deepcopy(next(r for r in rounds if r["index"] == 1))
    for i, r in enumerate(rounds):
        template = large if 96-c["length"] <= i < 96 else small
        r.update(deepcopy(template))
        if i >= 96:
            r["released"]["process_anon"] += rise
    return out


class LengthTests(TestCase):
    def test_isolated_step_and_earlier_rise(self):
        c = fixture(1, 1, "default")
        out = measured(c)
        out["rounds"][96]["released"]["process_anon"] += JUMP
        r = check(c, out)
        self.assertEqual((r["step"], r["first_eight"], r["last_eight"]), (JUMP, 0, 0))
        out = measured(c, JUMP)
        out["rounds"][95]["released"]["process_anon"] += JUMP
        r = check(c, out)
        self.assertEqual((r["step"], r["first_eight"], r["last_eight"]), (0, JUMP, JUMP))
        out["rounds"][95]["index"] = 0
        with self.assertRaises(ValueError):
            check(c, out)

    def test_shortest_repeatable_length_and_control(self):
        with patch("burst_length.forecast", lambda _, i: dict(classification="estimated", plan=reference(i)[0])):
            cases = schedule("unused")
        self.assertEqual(len({c["job"]["input"]["id"] for c in cases}), 64)
        self.assertEqual({c["length"] for c in cases}, set(LENGTHS))
        rows = []
        for c in cases:
            hit = c["length"] >= 2 and c["repeat"] <= 3
            rows.append(check(c, measured(c, JUMP if hit else 0)))
        default, one = compare(rows)["groups"]
        self.assertEqual(default["shortest_jump"], 2)
        self.assertEqual(one["shortest_sustained"], 2)
        for r in rows:
            if r["length"] == 0 and r["repeat"] <= 2:
                r["step"] = JUMP
        self.assertIsNone(compare(rows)["groups"][0]["shortest_jump"])
        with self.assertRaises(ValueError):
            compare(rows[1:] + rows[1:2])


if __name__ == "__main__":
    main()
