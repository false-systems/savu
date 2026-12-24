"""A corrupted copy must fail before summary comparison."""
import csv
import shutil
import tempfile
import unittest
from pathlib import Path

from replay import replay

ARCHIVE = Path(__file__).resolve().parents[2] / "docs/evidence/df-lending"


class Audit(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name) / "raw"
        shutil.copytree(ARCHIVE / "raw", self.root)

    def test_bad_rows(self):
        path = self.root / "1.csv"
        with path.open() as stream:
            rows = list(csv.DictReader(stream))
        for case, field, value in [
            ("Late", "credited", 14 << 20),
            ("Partial", "a", "ok"),
            ("Extra", "a", "ok"),
            ("Exact", "cut", 0),
            ("UnderWeak", "rolled_back", 0),
            ("Cancel", "b", "ok"),
            ("Pressure", "background_writes", 0),
            ("PressurePaid", "final", 1),
            ("Fits", "round", 2),
        ]:
            with self.subTest(case=case):
                with path.open("w") as stream:
                    writer = csv.DictWriter(stream, fieldnames=rows[0].keys())
                    writer.writeheader()
                    for row in rows:
                        if row["case"] == case and row["policy"] == "Savu":
                            row = {**row, field: value}
                        writer.writerow(row)
                with self.assertRaises(ValueError):
                    replay(self.root)

    def test_missing_row(self):
        path = self.root / "3.csv"
        path.write_text("\n".join(path.read_text().splitlines()[:-1]) + "\n")
        with self.assertRaises(ValueError):
            replay(self.root)

    def test_mixed_cohorts(self):
        with self.assertRaises(ValueError):
            replay(self.root, checked=True)

    def test_counter(self):
        path = self.root / "2.cgroup"
        path.write_text(path.read_text().replace("oom_kill 0", "oom_kill 1"))
        with self.assertRaises(ValueError):
            replay(self.root)

    def test_different_binary(self):
        path = self.root / "2.cgroup"
        text = path.read_text()
        path.write_text(text.replace(text[:64], "f" * 64))
        with self.assertRaises(ValueError):
            replay(self.root)


if __name__ == "__main__":
    unittest.main()
