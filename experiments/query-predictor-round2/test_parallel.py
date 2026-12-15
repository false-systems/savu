from unittest import TestCase, main

from parallel import ARMS, REPEATS, SIZES, check, compare, fixture


def sample(c):
    p, j = c["plan"], c["job"]
    concurrent = j["handoff"]["concurrent"]
    reply = p["response_bound"]
    requests = []
    for i in range(2):
        charge = j["budget"] if concurrent else p["total"] + i*reply
        start = 1 if concurrent else 1 + i*100
        timing = dict(collect_start_ns=start+10, collect_end_ns=start+80, cpu_ns=65)
        steps = dict(factory=1, rows=j["input"]["rows"], executions=1, encodes=1, timing=timing)
        requests.append(dict(c["capacities"], thread=str(i), start_ns=start, ready_ns=start+90,
                             outcome="complete", steps=steps, engine_limit=p["engine_pool"],
                             at_factory=charge, at_output=charge, at_encode=charge, work_peak=12,
                             work_grant=p["work"], response_grant=reply, response_bytes=reply))
    return dict(plan=p, host_limit=j["budget"], concurrent=concurrent, optimized=True,
                allocator=dict(setting=c["additional"], xml='<malloc version="1"><heap nr="0"/></malloc>'),
                requests=requests, both=2*reply, remaining=reply, final_reserved=0,
                total_peak=13, elapsed_ns=100 if concurrent else 200, isolation=dict(peak=23))


class ParallelTests(TestCase):
    def test_overlap_is_inside_collect(self):
        c = fixture(229376, 1, True, "one")
        out = sample(c)
        r = check(c, out)
        self.assertEqual(r["overlap_share"], 1)
        self.assertAlmostEqual(r["cpu_per_wall"], 130/70)
        first, second = out["requests"]
        first["steps"]["timing"]["collect_end_ns"] = 30
        second["steps"]["timing"]["collect_start_ns"] = 31
        self.assertIn("no SQL overlap", check(c, out)["failures"])
        second["ready_ns"] = 25
        with self.assertRaises(ValueError):
            check(c, out)

    def test_one_worker_can_release_during_peer_encoding(self):
        c = fixture(458752, 1, True, "default")
        out = sample(c)
        first, second = out["requests"]
        first["at_encode"] = c["plan"]["total"] + c["plan"]["response_bound"]
        self.assertEqual(check(c, out)["failures"], [])
        second["at_encode"] = first["at_encode"]
        out["remaining"] = 0
        self.assertEqual(check(c, out)["failures"], ["release sequence", "early work release"])

    def test_serial_and_parallel_contrasts(self):
        rows = []
        for g in SIZES:
            for n in REPEATS:
                for arm in ARMS:
                    c = fixture(g, n, *arm)
                    rows.append(check(c, sample(c)))
        result = compare(rows)
        self.assertEqual(len(result["summaries"]), 8)
        for contrast in result["contrasts"]:
            ratio = 2 if contrast["comparison"].startswith("parallel_vs") else 1
            self.assertEqual(contrast["median_throughput_ratio"], ratio)
            self.assertEqual(contrast["median_service_ratio"], 1)
        with self.assertRaises(ValueError):
            compare(rows[:-1] + [rows[0]])

    def test_reject_serial_overlap_and_unsafe_start(self):
        c = fixture(229376, 1, False, "default")
        out = sample(c)
        out["requests"][1].update(start_ns=20, at_factory=0)
        self.assertEqual(check(c, out)["failures"], ["worker 1 at_factory", "serial overlap"])


if __name__ == "__main__":
    main()
