"""Pin release timing, retained length, query attribution and block balance."""
from collections import Counter
import gzip
from itertools import permutations
import json
import runpy
import tempfile
import unittest
from unittest.mock import patch

from progressive import HERE, LEAD, MIB, SECOND, STEPS, patience, plan
from replay_progressive import crossing, deficit, measure, ready_groups, trial, verify_step
from run_progressive import step_if_ready

resize = runpy.run_path(str(HERE/"worker.py"))["resize"]
END = 4*SECOND
DUE = END-LEAD
DROP = ["ram", "release", END, END+100000, 0]


class DesignTests(unittest.TestCase):
    def test_orders(self):
        for store in (1, 2):
            rows = plan(store)
            orders = []
            for i in range(0, len(rows), 3):
                group = [c for _, c in rows[i:i+3]]
                self.assertEqual(len(set((s, b) for s, b, _ in group)), 1)
                orders.append(tuple(m for _, _, m in group))
            self.assertCountEqual(orders, permutations(STEPS))
        for target in patience.LEVELS:
            orders = []
            for store in (1, 2):
                modes = [m for _, (_, b, m) in plan(store) if b == target]
                orders.extend(tuple(modes[i:i+3]) for i in range(0, len(modes), 3))
            self.assertCountEqual(orders, permutations(STEPS))
        for mode in STEPS:
            rows = [(s, b) for i in (1, 2) for _, (s, b, m) in plan(i) if m == mode]
            for i in range(4):
                self.assertEqual(Counter(s[i] for s, _ in rows), {s: 3 for s in patience.SIZES})


class SuffixTests(unittest.TestCase):
    def test_retained_prefix(self):
        for amount in STEPS:
            with tempfile.TemporaryFile() as ram:
                keep = (384-amount)*MIB
                ram.truncate(384*MIB)
                block = b"q"*4096
                ram.seek(keep-4096)
                ram.write(block)
                ram.flush()
                resize(ram, 384*MIB, amount, block)
                self.assertEqual(ram.seek(0, 2), keep)
                ram.seek(keep-4096)
                self.assertEqual(ram.read(), block)

    def test_refuse_wrong_suffix_or_file(self):
        with tempfile.TemporaryFile() as ram:
            ram.truncate(384*MIB)
            for size, step in ((384, 192), (512, 64), (128, 128)):
                with self.assertRaises(ValueError):
                    resize(ram, size*MIB, step, b"")
                self.assertEqual(ram.seek(0, 2), 384*MIB)

    def test_only_confirmed_files(self):
        for opened in (None, DUE+1):
            fill = dict(opened=opened, deadline=END, step=None)
            self.assertIsNone(step_if_ready(fill, None, 128))
            verify_step(fill, DROP, 128)
            fill["step"] = ["ram", "step128", DUE, DUE+1, 256*MIB]
            with self.assertRaisesRegex(ValueError, "timely confirmation"):
                verify_step(fill, DROP, 128)

    def test_exact_cutoff(self):
        fill = dict(opened=DUE, deadline=END, target=384*MIB)
        with patch("run_progressive.now", return_value=DUE), patch("run_progressive.file_command") as send:
            step_if_ready(fill, None, 64)
            send.assert_called_once_with(None, "step64", 320*MIB)
        fill["step"] = ["ram", "step64", DUE, DUE+1, 320*MIB]
        verify_step(fill, DROP, 64)
        fill["step"][2] -= 1
        with self.assertRaisesRegex(ValueError, "timing"):
            verify_step(fill, DROP, 64)


class TimingTests(unittest.TestCase):
    def test_scratch_contribution_requires_pre_request_sample(self):
        fill = dict(target=384*MIB, baseline=[0, 0, 0, 0, 64*MIB],
                    step=["ram", "step64", DUE, DUE+10, 320*MIB])
        row = dict(events=[[DUE-2, DUE-1, 224*MIB, ["wait", 0, 0, 180*MIB]],
                           [DUE+20, DUE+21, 224*MIB, ["admit", 0, 224*MIB]]],
                   trace=[[DUE-5, 780*MIB, 300*MIB, 448*MIB, 448*MIB],
                          [DUE+15, 716*MIB, 300*MIB, 384*MIB, 384*MIB]])
        self.assertTrue(crossing(row, fill, 1)["needs_drop"])
        row["trace"][1][1] = 650*MIB
        self.assertFalse(crossing(row, fill, 1)["needs_drop"])
        row["trace"][1][0] = DUE+20
        self.assertIsNone(crossing(row, fill, 1))

    def test_require_the_whole_position(self):
        def pulse(s, i):
            return dict(release=dict(issued=(s, i) != (64, 1),
                                     deficit_mib=None if (s, i) == (128, 2) else 42,
                                     early=i == 1, answered=False, delay_ms=0))
        group = {s: dict(pulses=[pulse(s, i) for i in range(4)]) for s in STEPS}
        result = ready_groups([(1, 128, group)])
        for s in STEPS:
            self.assertEqual(result["ready"][s]["n"], 3)
            self.assertEqual(result["ready"][s]["early"], 0)
            self.assertEqual(result["stalled"][s]["n"], 2)

    def test_uncontested_refusal_only(self):
        wait = [DUE-2, DUE-1, 224*MIB, ["wait", 0, 0, 128*MIB]]
        self.assertEqual(deficit([wait], DUE), 96)
        self.assertIsNone(deficit([wait], DUE+patience.FRESH))
        self.assertIsNone(deficit([wait, [DUE-1, DUE-1, 64*MIB, ["admit", 1, 64*MIB]]], DUE))
        wait[3][2] = MIB
        self.assertIsNone(deficit([wait], DUE))

    def test_new_call_and_return_must_fit(self):
        fill = dict(opened=None, deadline=END, step=None)
        events = [[DUE-1, DUE+1, 224*MIB, ["admit", 0, 224*MIB]],
                  [DUE+20, DUE+21, 0, ["released", 0, 0]],
                  [END-10, END, 224*MIB, ["admit", 0, 224*MIB]]]
        r = measure(dict(events=events), fill, DROP, 0)
        self.assertFalse(r["early"])
        self.assertEqual(r["delay_ms"], 1000)
        self.assertFalse(r["answered"])


class ArchiveTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        archive = HERE.parents[1] / "docs/evidence/ahti-progressive/store1/trials.jsonl.gz"
        with gzip.open(archive, "rt") as f:
            next(f)
            cls.rows = [json.loads(next(f)) for _ in range(3)]

    def test_edited_assignment(self):
        with self.assertRaisesRegex(ValueError, "step assignment"):
            trial(dict(self.rows[1], step_mib=128), *plan(1)[1])

    def test_edited_command(self):
        row = self.rows[1]
        fill = dict(row["moves"][0])
        fill["step"] = [*fill["step"][:-1], fill["target"]]
        with self.assertRaisesRegex(ValueError, "wrong suffix"):
            trial(dict(row, moves=[fill, *row["moves"][1:]]), *plan(1)[1])

    def test_real_lengths_and_late_files(self):
        t = trial(self.rows[2], *plan(1)[2])
        for p in t["pulses"]:
            r = p["release"]
            if p["size_mib"] in (384, 512):
                self.assertFalse(r["issued"])
            else:
                self.assertTrue(r["issued"] and r["kept_seen"])
                self.assertEqual(r["retained_mib"], p["size_mib"]-128)

    def test_sql_completion_requires_the_new_grant(self):
        t = trial(self.rows[0], *plan(1)[0])
        self.assertEqual([(p["release"]["early"], p["release"]["answered"]) for p in t["pulses"]],
                         [(True, True), (True, False), (False, False), (False, False)])


if __name__ == "__main__":
    unittest.main()
