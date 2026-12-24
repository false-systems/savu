"""Mutation checks for the archived paired-query replay."""
import csv
from pathlib import Path
import tempfile
import unittest

from check_paired import check_unit, validate

ARCHIVE = Path(__file__).resolve().parents[2] / "docs/evidence/df-paired"


class PairedReplay(unittest.TestCase):
    def setUp(self):
        with (ARCHIVE / "pinned-1.csv").open(newline="") as src:
            self.rows = list(csv.DictReader(src))
        validate(self.rows)

    def test_incomplete(self):
        with self.assertRaises(ValueError):
            validate(self.rows[:-1])

    def test_interrupted_pod_capture(self):
        partial = ARCHIVE / "pod/incomplete/pinned-2.csv"
        with partial.open(newline="") as src:
            with self.assertRaises(ValueError):
                validate(list(csv.DictReader(src)))

    def test_unwitnessed_overlap(self):
        self.rows[4]["overlap_peak"] = "0"
        with self.assertRaises(ValueError):
            validate(self.rows)

    def test_missing_refusal(self):
        self.rows[5]["target_refusals"] = "0"
        with self.assertRaises(ValueError):
            validate(self.rows)

    def test_outstanding_grant(self):
        self.rows[-1]["final"] = "1"
        with self.assertRaises(ValueError):
            validate(self.rows)

    def test_oom(self):
        data = (ARCHIVE / "pinned-1.cgroup").read_text()
        with tempfile.TemporaryDirectory() as work:
            path = Path(work) / "unit.cgroup"
            path.write_text(data.replace("oom_kill 0", "oom_kill 1"))
            with self.assertRaises(ValueError):
                check_unit(path)


if __name__ == "__main__":
    unittest.main()
