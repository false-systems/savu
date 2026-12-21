"""Pin freshness, rounding, physical suffixes, replay and CPU selection."""
from itertools import permutations
import os
import runpy
import tempfile
from threading import Lock
from types import SimpleNamespace
import unittest
from unittest.mock import patch

from deficit import (AMOUNTS, ARMS, CAP, HERE, LEAD, MIB, PAGE, SECOND, SQL,
                     choose, patience, plan, shortage)
from replay_deficit import balanced, cpu_check, drift, replay_pairs, retry, verify_step
from run_deficit import step

resize = runpy.run_path(str(HERE/"worker.py"))["resize"]
AT = 3*SECOND
DROP = ["ram", "release", AT+LEAD, AT+LEAD+1, 0]


def wait(gap, age=10, pending=0):
    return [AT-age-1, AT-age, AMOUNTS[SQL], ["wait", SQL, pending, AMOUNTS[SQL]-gap]]


def fixture():
    fill = dict(opened=AT, deadline=AT+LEAD, target=384*MIB,
                decision=[AT, 1, PAGE+1, PAGE*2],
                step=["ram", "trim8192", AT+1, AT+2, 384*MIB-2*PAGE])
    return [wait(PAGE+1)], fill


class Decisions(unittest.TestCase):
    def test_orders(self):
        for store in (1, 2):
            rows = plan(store)
            orders = []
            for i in range(0, len(rows), 3):
                group = [c for _, c in rows[i:i+3]]
                self.assertEqual(len(set((s, b) for s, b, _ in group)), 1)
                orders.append(tuple(arm for _, _, arm in group))
            self.assertCountEqual(orders, permutations(ARMS))

    def test_minimum_unit(self):
        for unit, arm in [(64*MIB, "chunk"), (PAGE, "page")]:
            for gap in (1, PAGE, PAGE+1, 64*MIB, 64*MIB+1, CAP):
                n = choose(arm, gap)
                self.assertTrue(n % unit == 0 and n-unit < gap <= n <= CAP)
            for gap in (None, 0, -1, CAP+1):
                self.assertEqual(choose(arm, gap), 0)
                self.assertEqual(choose("fixed", gap), CAP)

    def test_freshness_and_invalidations(self):
        self.assertEqual(shortage([wait(10, patience.FRESH)], AT), 10)
        self.assertIsNone(shortage([wait(10, patience.FRESH+1)], AT))
        self.assertIsNone(shortage([wait(10), wait(20, 1, 8)], AT))
        self.assertEqual(shortage([wait(10), [AT-3, AT-1, 0, ["yield", 1]]], AT), 10)
        for side in (0, 1, 2):
            self.assertIsNone(shortage([wait(10), [AT-3, AT-1, 8, ["admit", side, 8]]], AT))

    def test_dispatcher_unlocks_before_command(self):
        events, f = fixture()
        del f["decision"]
        d = SimpleNamespace(events=events, lock=Lock())
        with patch("run_deficit.now", return_value=AT), patch("run_deficit.file_command") as send:
            send.side_effect = lambda *_: self.assertFalse(d.lock.locked())
            step(f, d, None, "page")
            send.assert_called_once_with(None, "trim8192", f["target"]-2*PAGE)
        self.assertEqual(f["decision"], [AT, 1, PAGE+1, 2*PAGE])

    def test_skip_missing_or_late(self):
        for opened in (None, AT+1):
            f = dict(opened=opened, deadline=AT+LEAD, step=None)
            self.assertIsNone(step(f, None, None, "fixed"))
            verify_step([], f, DROP, "fixed")
            f["decision"] = [AT, 0, None, CAP]
            with self.assertRaises(ValueError):
                verify_step([], f, DROP, "fixed")


class Scratch(unittest.TestCase):
    def test_non_megabyte_boundary(self):
        block = os.urandom(MIB)
        for amount in (0, PAGE, MIB-PAGE, 64*MIB+PAGE, CAP):
            with tempfile.TemporaryFile() as ram:
                size = 384*MIB
                keep = size-amount
                ram.truncate(size)
                ram.seek((keep-1)//MIB*MIB)
                ram.write(block)
                ram.flush()
                resize(ram, size, amount, block)
                self.assertEqual(ram.seek(0, 2), keep)

    def test_wrong_boundary_or_size(self):
        with tempfile.TemporaryFile() as ram:
            ram.truncate(384*MIB)
            for size, amount in ((384, 1), (384, CAP+PAGE), (384, -PAGE), (512, PAGE)):
                with self.assertRaises(ValueError):
                    resize(ram, size*MIB, amount, b"")
                self.assertEqual(ram.seek(0, 2), 384*MIB)
            with self.assertRaises(RuntimeError):
                resize(ram, 384*MIB, PAGE, b"x"*MIB)


class Replay(unittest.TestCase):
    def test_tampering(self):
        events, f = fixture()
        verify_step(events, f, DROP, "page")
        for key, index, value in (("decision", 1, 0), ("decision", 2, PAGE),
                                  ("decision", 3, 0), ("step", 1, "trim0"),
                                  ("step", 2, AT-1), ("step", 4, 0)):
            _, f = fixture()
            f[key][index] = value
            with self.assertRaises(ValueError):
                verify_step(events, f, DROP, "page")

    def test_retry_after_trim(self):
        events, f = fixture()
        events.append(wait(PAGE, -10))
        self.assertEqual(retry(events, f)["short_mib"], PAGE/MIB)
        events.insert(1, [AT+1, AT+2, 8, ["admit", 1, 8]])
        self.assertIsNone(retry(events, f))

    def test_identical_memory_readings(self):
        events, f = fixture()
        events.insert(0, wait(PAGE, 30000))
        f["opened"] = AT-50000
        f["decision"][1] = 2
        pair = drift(events, f)
        results = replay_pairs([dict(pulses=[dict(release=dict(drift=pair))])])["policies"]
        self.assertEqual(results["page"]["fit"], 0)
        self.assertEqual(results["page_plus_64_kib"]["fit"], 1)
        self.assertEqual(results["chunk"]["fit"], 1)
        self.assertEqual(results["fixed"]["trim_mib"], 128)
        events.insert(1, [AT-90, AT-89, 8, ["admit", 1, 8]])
        f["decision"][1] = 3
        self.assertIsNone(drift(events, f))

    def test_cpu_match(self):
        block = [dict(quiet_start=True, competing_pct=p) for p in (10, 12, 15)]
        self.assertTrue(balanced(block))
        block[0]["competing_pct"] = 9
        self.assertFalse(balanced(block))
        block[0]["competing_pct"] = 16
        self.assertFalse(balanced(block))
        block[0].update(competing_pct=12, quiet_start=False)
        self.assertFalse(balanced(block))

    def test_screen_integrity(self):
        def sample(i, busy=0):
            return dict(at=i*SECOND, ticks=[[100*i, busy]]*3, owned_us=[0, 0], throttled=0)
        row = dict(cpu_screen=[[sample(1), sample(2)]], calibration=[3*SECOND],
                   cpu=[sample(4), sample(34)])
        self.assertTrue(cpu_check(row)["quiet_start"])
        row["cpu_screen"][0][1] = sample(2, 50)
        with self.assertRaisesRegex(ValueError, "short CPU screen"):
            cpu_check(row)
        row["cpu_screen"][0][1] = sample(2)
        row["cpu"][1]["throttled"] = 1
        with self.assertRaisesRegex(ValueError, "throttling"):
            cpu_check(row)


if __name__ == "__main__":
    unittest.main()
