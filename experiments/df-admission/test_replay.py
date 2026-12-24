"""Mutation tests for the three archived K3s admission cycles."""
from pathlib import Path
import shutil
import tempfile
import unittest

from replay import replay

RAW = Path(__file__).resolve().parents[2] / "docs/evidence/df-admission/raw"


class ArchiveTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.raw = shutil.copytree(RAW, Path(tmp.name) / "raw")

    def test_missing_result(self):
        (self.raw / "18/3-direct.csv").unlink()
        with self.assertRaises(FileNotFoundError):
            replay(self.raw)

    def test_events(self):
        path = self.raw / "22/6-savu.events"
        path.write_text(path.read_text().replace("oom_kill 0", "oom_kill 1"))
        with self.assertRaises(AssertionError):
            replay(self.raw)

    def test_changed_binary(self):
        path = self.raw / "savu.end"
        path.write_text("0" * 64 + path.read_text()[64:])
        with self.assertRaises(AssertionError):
            replay(self.raw)

    def test_leak(self):
        path = self.raw / "14/1-peak.csv"
        path.write_text(path.read_text().rstrip().rsplit(",", 1)[0] + ",1\n")
        with self.assertRaises(AssertionError):
            replay(self.raw)


if __name__ == "__main__":
    unittest.main()
