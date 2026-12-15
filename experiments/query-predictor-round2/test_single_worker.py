from unittest import TestCase, main
from unittest.mock import patch

from enforce import reference
from single_worker import JUMP, check, compare, fixture, schedule
from test_parallel import sample
from test_sustained import series


def measured(c):
    out = series(c)
    for n, r in enumerate(out["rounds"], 1):
        ids = [int(x == "L") for x in c["arm"]] if n == 96 else [0, 0]
        queries = [c["queries"][i] for i in ids]
        charge = sum(q["plan"]["total"] for q in queries)
        requests = [sample(q)["requests"][i] for i, q in enumerate(queries)]
        for req in requests:
            req.update(at_factory=charge, at_output=charge, at_encode=charge)
        replies = [req["response_grant"] for req in requests]
        del r["index"]
        r.update(indices=ids, requests=requests, both=sum(replies), remaining=replies[1])
        if n >= 97:
            r["released"]["process_anon"] += c["arm"].count("L")*(JUMP//2)
    return out


class WorkerTests(TestCase):
    def test_asymmetric_grants_and_ordered_release(self):
        for arm in ("LS", "SL"):
            c = fixture(arm, 1, "default")
            out = measured(c)
            probe = out["rounds"][95]
            a, b = probe["requests"]
            # B finished its work while A encoded. B's reply is still paid.
            a["at_encode"] = a["work_grant"]+probe["both"]
            self.assertEqual(check(c, out)["failures"], [])
            a["at_encode"] = a["work_grant"]+2*a["response_grant"]
            b["at_factory"] = 2*(b["work_grant"]+b["response_grant"])
            probe["remaining"] = a["response_grant"]
            self.assertEqual(check(c, out)["failures"], [
                "pair 96 release sequence", "pair 96 worker 0 balance", "pair 96 worker 1 at_factory"])
            probe["indices"].reverse()
            with self.assertRaises(ValueError):
                check(c, out)

    def test_balanced_assignments_and_two_thresholds(self):
        with patch("single_worker.forecast", lambda _, i: dict(classification="estimated",
                                                               plan=reference(i)[0])):
            cases = schedule("unused")
        self.assertEqual(len({c["job"]["input"]["id"] for c in cases}), 32)
        rows = [check(c, measured(c)) for c in cases]
        for group in compare(rows)["groups"]:
            for arm, expected in (("SS", [0, 0]), ("LS", [4, 0]), ("SL", [4, 0]), ("LL", [4, 4])):
                counts = group["blocks"][arm]["counts"]
                for key in ("jumps", "sustained"):
                    self.assertEqual([x[key] for x in counts], expected)
        with self.assertRaises(ValueError):
            compare(rows[1:]+rows[1:2])


if __name__ == "__main__":
    main()
