"""Check the plan and reject ambiguous or inconsistent evidence."""
from collections import Counter
import gzip
import json
from pathlib import Path
import unittest

from chunks import ARMS, portions, schedule
from cooperation import HOLD, MAPPING, MIB, WORKER
from replay_chunks import overlap, trial

ARCHIVE = Path(__file__).resolve().parents[2]/"docs/evidence/ahti-chunks/trials.jsonl.gz"


class PlanTests(unittest.TestCase):
    def test_equal_totals(self):
        for arm, (_, n) in ARMS.items():
            amounts, holds = zip(*portions(arm))
            self.assertEqual(list(amounts), [MAPPING//n]*n)
            self.assertEqual(sum(amounts), 384*MIB)
            self.assertEqual(sum(holds), HOLD)

    def test_balanced_order(self):
        order = [a for _,a in schedule()]
        for i in range(4):
            self.assertEqual(Counter(order[i::4]), Counter(ARMS.keys()))
        transitions = [(a,b) for i,(a,b) in enumerate(zip(order,order[1:])) if i%4 != 3]
        self.assertCountEqual(transitions, [(a,b) for a in ARMS for b in ARMS if a!=b])


class EvidenceTests(unittest.TestCase):
    def row(self, arm="late_chunks"):
        with gzip.open(ARCHIVE,"rt") as f:
            r = next(r for r in map(json.loads,f) if r["arm"] == arm)
        trial(r)
        return r

    def test_missing_chunk(self):
        r = self.row()
        del r["moves"][2:4]
        with self.assertRaisesRegex(ValueError, "missing mapping"):
            trial(r)

    def test_untouched_pages(self):
        r = self.row()
        r["moves"][2][4] = r["moves"][2][3]
        with self.assertRaisesRegex(ValueError, "worker charge"):
            trial(r)

    def test_early_unmap(self):
        r = self.row()
        r["moves"][1][1] = r["moves"][0][2]
        with self.assertRaisesRegex(ValueError, "worker order or hold"):
            trial(r)

    def test_missing_middle_release(self):
        r = self.row()
        releases = [e for e in r["events"] if e[-1][:2] == ["released",WORKER]]
        r["events"].remove(releases[1])
        with self.assertRaisesRegex(ValueError, "duplicate or late"):
            trial(r)

    def test_unmap_after_release(self):
        r = self.row()
        release = next(e for e in r["events"] if e[-1][:2] == ["released",WORKER])
        r["moves"][1][2] = release[0]+1
        with self.assertRaisesRegex(ValueError, "release before unmap"):
            trial(r)

    def test_wrong_grant_size(self):
        r = self.row()
        grant = next(e for e in r["events"] if e[-1][:2] == ["admit",WORKER])
        grant[2] = MAPPING
        with self.assertRaisesRegex(ValueError, "wrong estimate"):
            trial(r)

    def test_ignored_sql_permit(self):
        r = self.row("start_chunks")
        grant = next(e for e in r["events"] if e[-1][0]=="admit" and e[-1][2]>e[2])
        grant[-1][2] = grant[2]
        with self.assertRaisesRegex(ValueError, "bad grant"):
            trial(r)

    def test_clock_jump(self):
        r = self.row()
        r["clocks"][0][1] -= 2_000_000
        with self.assertRaisesRegex(ValueError, "clock uncertainty"):
            trial(r)

    def test_http_alone_is_insufficient(self):
        r = self.row("start_chunks")
        verified = trial(r)
        self.assertGreater(verified["mapping_collect_samples"],0)
        for probe in r["probes"]:
            probe[3] = 0
        out = trial(r)
        self.assertGreater(out["mapping_http_ms"],0)
        self.assertEqual(out["mapping_collect_samples"],0)

    def test_exclude_probe_straddling_map_boundary(self):
        r = self.row("start_chunks")
        a, b = r["jobs"][0]["reply"][:2]
        wall = r["clocks"][0][1]-r["clocks"][0][0]
        # Isolate a single collecting sample well inside a query.
        middle = (a+b)//2
        for p in r["probes"]:
            p[3] = 0
        probe = min(r["probes"], key=lambda p:abs(p[0]-wall-middle*1000))
        probe[3] = 1
        begin = (probe[0]-wall)//1000
        end = (probe[1]-wall)//1000
        pairs = [([128,begin,end+10_000],[0,end+20_000])]
        self.assertEqual(overlap(r,pairs)["mapping_collect_samples"],0)
        pairs[0][0][1] -= 10_000
        self.assertEqual(overlap(r,pairs)["mapping_collect_samples"],1)

    def test_wrong_window(self):
        r = self.row()
        r["window"][2] -= 1
        with self.assertRaisesRegex(ValueError, "growth window"):
            trial(r)

    def test_probe_only_crossing(self):
        r = self.row("late_whole")
        p = r["probes"][len(r["probes"])//2]
        p[12] = r["window"][1]+512*MIB+1
        p[13] = max(p[12],p[13])
        self.assertTrue(trial(r)["crossed"])


if __name__ == "__main__":
    unittest.main()
