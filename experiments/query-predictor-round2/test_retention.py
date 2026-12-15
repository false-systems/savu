from unittest import TestCase, main

from retention import MIB, PHASES, THREADS, check, compare, fixture


def trace(c):
    j, p = c["job"], c["plan"]
    runs = []
    for index, tid in enumerate(c["threads"]):
        charge = j["budget"] if index else p["total"]
        runs.append(dict(c["capacities"], thread=str(tid), outcome="complete",
                         at_factory=charge, at_output=charge, at_encode=charge,
                         work_peak=16*MIB, engine_limit=p["engine_pool"],
                         steps=dict(factory=1, rows=j["input"]["rows"], executions=1, encodes=1),
                         work_grant=p["work"], response_grant=p["response_bound"],
                         response_bytes=p["response_bound"]))
    samples = [dict(phase=k, us=i*250000, reserved=c["balances"][k], live=0,
                    peak=16*MIB, current=10*MIB, file=0, kernel=0, anon=10*MIB,
                    process_anon=(6 if k in ("post_trim", "settled") else 10)*MIB,
                    heap_anon=0) for i, k in enumerate(PHASES)]
    return dict(plan=p, host_limit=j["budget"], mode=j["handoff"]["retention"],
                controller="0", runs=runs, samples=samples, total_peak=16*MIB,
                final_reserved=0, isolation=dict(peak=24*MIB), trimmed=1)


class RetentionTests(TestCase):
    def test_matched_comparisons_and_thresholds(self):
        rows = []
        for g in (229376, 458752):
            for r in (1, 2):
                for m in THREADS:
                    c = fixture(g, r, m)
                    out = trace(c)
                    if m == "mixed":
                        out["isolation"]["peak"] += 4*MIB
                    rows.append(check(c, out))
        result = compare(rows)
        self.assertEqual(result["material_trim"], 16)
        self.assertTrue(all(p["switch_material"] and not p["churn_material"]
                            for p in result["pairs"]))
        with self.assertRaises(ValueError):
            compare(rows[:-1])

    def test_wrong_worker_and_unpaid_reply(self):
        c = fixture(229376, 1, "reuse")
        out = trace(c)
        out["runs"][1]["thread"] = "2"
        out["samples"][2]["reserved"] -= 1
        self.assertEqual(check(c, out)["failures"], ["thread placement", "ab reservation"])

    def test_bad_samples_and_short_idle(self):
        c = fixture(458752, 2, "fresh")
        for index, field, value in [(8, "us", 1999999), (0, "phase", "joined"),
                                    (10, "heap_anon", 7*MIB)]:
            out = trace(c)
            out["samples"][index][field] = value
            with self.assertRaises(ValueError):
                check(c, out)


if __name__ == "__main__":
    main()
