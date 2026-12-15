from unittest import TestCase, main

from handoff import check, pair


def completed(plan, buffers, inputs, held):
    charge = held + plan["total"]
    rows = inputs["rows"]
    return dict(buffers, steps=dict(factory=1, rows=rows, executions=1, encodes=1),
                outcome="complete", work_grant=plan["work"], response_grant=plan["response_bound"],
                engine_limit=plan["engine_pool"], work_peak=1, response_bytes=2*rows,
                at_factory=charge, at_output=charge, at_encode=charge)


def refused():
    return dict(outcome="refused", steps=dict(factory=0, rows=0, executions=0, encodes=0))


def race(c):
    j, p = c["job"], c["balances"]
    first = completed(c["first_plan"], c["first_buffers"], j["handoff"]["first"], 0)
    args = c["plan"], c["buffers"], j["input"]
    return dict(p, host_limit=j["budget"], plan=c["plan"], first_plan=c["first_plan"],
                total_peak=1, first_cgroup_peak=1, wave_cgroup_peak=2, isolation=dict(peak=3),
                first=first, attempts=[completed(*args, p["before"]), refused()],
                retry=completed(*args, p["released"]) if c["retry"] == "complete" else refused())


class HandoffTests(TestCase):
    def test_release_cannot_always_pay_for_retry(self):
        c = pair("asymmetric", "race", loose=True)
        self.assertEqual(c["balances"]["before"], 1920000)
        self.assertEqual(c["balances"]["released"], 3670016)
        self.assertEqual(c["retry"], "refused")
        self.assertEqual(check(c, race(c))["failures"], [])
        self.assertEqual(pair("payload", "payload", loose=True)["winners"], 0)

    def test_both_interleavings_and_over_admission(self):
        c = pair("equal", "race")
        out = race(c)
        self.assertEqual(c["retry"], "complete")
        self.assertEqual(check(c, out)["failures"], [])
        out["attempts"].reverse()
        self.assertEqual(check(c, out)["failures"], [])
        out["attempts"][0] = out["attempts"][1]
        self.assertIn("winners", check(c, out)["failures"])

    def test_premature_release_and_wrongful_execution(self):
        c = pair("equal", "race")
        out = race(c)
        out["attempts"][1]["steps"]["factory"] = 1
        out["released"] = 0
        out["retry"]["at_encode"] -= 1
        out["total_peak"] = out["host_limit"] + 1
        self.assertEqual(check(c, out)["failures"],
                         ["released", "thread-1 constructed after refusal",
                          "retry reservation", "shared allocator peak"])


if __name__ == "__main__":
    main()
