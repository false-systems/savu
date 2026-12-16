"""Negative replay tests and checks of the CPU interference filter."""
from collections import Counter
from contextlib import redirect_stdout
import gzip
from io import StringIO
import json
from pathlib import Path
import sys
import unittest

from design import BLOCKS, background, schedule
from plot import draw
from analyze import assess


class CpuTests(unittest.TestCase):
    def test_filtered_panels(self):
        for remaining in ((), ("heavy",), ("mixed",)):
            with self.subTest(remaining=remaining):
                panels = {mix: dict(size_minus_reuse=[dict(block=1, qps=1, growth_mib=2)])
                          for mix in remaining}
                with redirect_stdout(StringIO()) as svg:
                    draw(dict(panels=panels))
                self.assertEqual(svg.getvalue().count("No qualifying pair"),
                                 2*BLOCKS-len(remaining))

    def test_schedule(self):
        plan = list(schedule())
        self.assertEqual(len(plan), 2*BLOCKS)
        for mix in ("heavy", "mixed"):
            positions = Counter((i%2, order[0]) for i,(_,m,order) in enumerate(plan) if m == mix)
            self.assertEqual(len(positions), 4)
            self.assertEqual(set(positions.values()), {BLOCKS//4})

    def test_subtract_only_owned_time(self):
        start = dict(ticks=[[0,0]]*3, owned_us=[0,0])
        end = dict(ticks=[[400,150],[200,19],[600,60]], owned_us=[1_100_000,200_000])
        self.assertEqual(background(start, end), [10,0,10])


class ReplayTests(unittest.TestCase):
    def setUp(self):
        with gzip.open(archive, "rt") as f:
            self.size, self.reuse = json.loads(next(f)), json.loads(next(f))
        assess(self.size)
        assess(self.reuse)

    def test_cannot_admit_two_heavy(self):
        event = next(e for e in self.size["events"] if e[1] == "pool")
        event[1] = "admit"
        with self.assertRaisesRegex(ValueError, "oversubscribed"):
            assess(self.size)

    def test_unjustified_wait(self):
        self.size["events"][0][1] = "pool"
        with self.assertRaisesRegex(ValueError, "wrong size"):
            assess(self.size)

    def test_early_release(self):
        events = self.size["events"]
        events[1] = [events[0][0], "released", 0]
        with self.assertRaisesRegex(ValueError, "early release"):
            assess(self.size)

    def test_heavy_sibling_load(self):
        a,b = self.size["cpu"]
        start, end = a["ticks"][2], b["ticks"][2]
        end[1] = start[1] + (end[0]-start[0])//2
        self.assertFalse(assess(self.size)[0]["clean"])

    def test_throttling(self):
        self.reuse["cpu"][1]["throttled"] += 1
        self.assertFalse(assess(self.reuse)[0]["clean"])

    def test_forged_discount(self):
        self.reuse["decisions"][0][-1] -= 1
        with self.assertRaisesRegex(ValueError, "wrong estimate"):
            assess(self.reuse)

    def test_cpu_coverage(self):
        self.size["cpu"][1]["at"] = self.size["finish"]-1
        with self.assertRaisesRegex(ValueError, "coverage"):
            assess(self.size)


archive = Path(__file__).resolve().parents[2]/"docs/evidence/ahti-size/trials.jsonl.gz"
if __name__ == "__main__":
    if len(sys.argv) > 1 and sys.argv[1].endswith(".gz"):
        archive = Path(sys.argv.pop(1))
    unittest.main()
