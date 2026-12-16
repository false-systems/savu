"""Check worker identity, component bytes and ownership in offline replay."""
from contextlib import redirect_stdout
from io import StringIO
import json
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest import TestCase, main
from unittest.mock import patch

from experiment import cli, digest, evaluate, read_attempts, read_plan, schedule


class Replay(TestCase):
    def setUp(self):
        tmp = TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.worker = Path(tmp.name)/"worker"
        self.worker.write_bytes(b"first build")
        self.plan = Path(tmp.name)/"predictions.json"
        self.records = Path(tmp.name)/"observations.jsonl"

    def test_predict_binds_worker_before_run_and_replay(self):
        with patch("sys.argv", ["experiment.py", "predict", str(self.worker)]), \
                redirect_stdout(StringIO()) as out:
            cli(lambda _: [1], None)
        self.plan.write_text(out.getvalue())
        cases, header = read_plan(self.plan, self.worker)
        self.assertEqual(cases, [1])
        self.worker.write_bytes(b"second build")
        with self.assertRaisesRegex(ValueError, "wrong worker"):
            read_plan(self.plan, self.worker)
        self.records.write_text(json.dumps(header)+"\n{}\n")
        self.assertEqual(list(read_attempts(self.plan, self.records)), [(1, {})])
        for bad in (dict(header, binary_sha256=digest(self.worker.read_bytes())),
                    dict(predictions_sha256=header["predictions_sha256"]),
                    dict(header, predictions_sha256="0"*64)):
            self.records.write_text(json.dumps(bad)+"\n{}\n")
            with self.assertRaisesRegex(ValueError, "wrong worker"):
                read_attempts(self.plan, self.records)

    def test_list_plan_requires_independent_worker_hash(self):
        self.plan.write_text("[1]")
        env = self.plan.with_name("environment.txt")
        with self.assertRaisesRegex(ValueError, "missing worker"):
            read_plan(self.plan)
        line = digest(self.worker.read_bytes())+"  enforce\n"
        env.write_text(line)
        _, header = read_plan(self.plan)
        self.records.write_text(json.dumps(header)+"\n{}\n")
        self.assertEqual(list(read_attempts(self.plan, self.records)), [(1, {})])
        env.write_text("0"*64+"  enforce\n")
        with self.assertRaisesRegex(ValueError, "wrong worker"):
            read_attempts(self.plan, self.records)
        env.write_text(line*2)
        with self.assertRaisesRegex(ValueError, "one worker"):
            read_plan(self.plan)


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
