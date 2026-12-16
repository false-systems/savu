"""The offline checker must reject a byte error and an owner mismatch."""
from unittest import TestCase, main
from unittest.mock import patch

from experiment import evaluate, schedule


class Check(TestCase):
    def test_components_and_ownership(self):
        with patch("experiment.forecast", return_value=dict(input=8388608, work=1, total=1)):
            cases = schedule(None)
        self.assertEqual([c["one_clone"] for c in cases[:5]],
                         [286720, 286480, 327920, 573440, 655600])
        c = cases[0]
        stages = [dict(stage=s, max_refs=n, min_refs=n, high_water=1, live=0)
                  for s, n in c["owners"].items()]
        t = dict(stages=stages, built_bytes=8388608+229376, copy_bytes=57344, copy_remaining=0,
                 clone_delta=0, drop_delta=0, plan_capacity=1024, batch_capacity=1024,
                 growth=dict(witness=stages[5], requests=1, reserved=1), engine_peak=1,
                 work_peak=1, total_peak=1, response_bytes=640000, final_reserved=0)
        self.assertEqual(evaluate(c, dict(trace=t))["failures"], [])
        t["copy_bytes"] += 1
        stages[4]["min_refs"] = 1
        errors = evaluate(c, dict(trace=t))["failures"]
        self.assertIn("one_clone", errors)
        self.assertIn("opened", errors)


if __name__ == "__main__":
    main()
