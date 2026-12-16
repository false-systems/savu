import json
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest import TestCase, main

from wave import SIZES, check_trace, compare, footprint, predict, read_plan, replay, schedule


class WaveTests(TestCase):
    def test_capacity_edges_and_peer_lifetime(self):
        for i, size in enumerate((224, 448, 896)):
            for n in (size-1, size, size+1):
                a, b = [predict(n, 4, h) for h in (False, True)]
                self.assertEqual(b["current"]-a["current"], (6 << 20) << i)
                self.assertEqual(b["live_growth"], (17*262144 << i) if n==size else 0)
                self.assertGreaterEqual(a["no_reuse"], b["peak"])
                self.assertEqual(a["independent"], b["independent"])
        with self.assertRaises(ValueError):
            predict(300, 2, False)

    def test_trace_checks_engine_and_time(self):
        stages = ["admitted", "planned", 0, 447, 448, "collected", "output", "encoded", "work_dropped"]
        marks = []
        for i, k in enumerate(stages):
            n = k if isinstance(k, int) else 0
            marks.append(dict(stage="batch" if isinstance(k, int) else k, completed=n,
                              engine=footprint(448, 8192, n)["engine"] if n else 0,
                              start_ns=i, end_ns=i+1, current=10, peak=20))
        check_trace(marks, 448, 8192, 15, 25)
        for key in ("engine", "start_ns", "peak", "completed"):
            bad = marks.copy()
            bad[4] = dict(bad[4], **{key: 1})
            with self.assertRaises(ValueError):
                check_trace(bad, 448, 8192, 15, 25)

    def test_schedule_and_contrasts(self):
        cases = schedule()
        self.assertEqual(len({c["job"]["input"]["id"] for c in cases}), 108)
        self.assertEqual(len(SIZES), 9)
        rows = []
        for c in cases:
            p, j = c["prediction"], c["job"]
            rows.append(dict(id=j["input"]["id"], repeat=c["repeat"], batches=c["batches"],
                             workers=j["handoff"]["workers"], hold=j["handoff"]["hold"],
                             prediction=p, budget=j["budget"], live=p["overlap"], current=p["current"],
                             live_growth=p["live_growth"], peak=p["peak"], warm=0))
        result = compare(rows)
        self.assertEqual(result["queries"], 648)
        self.assertEqual(result["contrasts"]["current"]["wins"], 54)
        with self.assertRaises(ValueError):
            compare(rows[1:]+rows[:1])

    def test_replay_rejects_another_binary(self):
        with TemporaryDirectory() as tmp:
            plan, raw = Path(tmp)/"plan", Path(tmp)/"raw"
            plan.write_text(json.dumps(dict(cases=schedule(), binary_sha256="a"*64)))
            _, header = read_plan(plan)
            raw.write_text(json.dumps(dict(header, binary_sha256="b"*64)))
            with self.assertRaisesRegex(ValueError, "wrong worker"):
                replay(plan, raw)


if __name__ == "__main__":
    main()
