"""Check counterbalancing, contrast arithmetic and cache treatment integrity."""
import gzip
import json
import unittest

from cache_plan import ARMS, HERE, MIB, SIZE, TOLERANCE, schedule
from replay_cache import controlled_blocks, effects, intervention, summarize, trial

ARCHIVE = HERE.parents[1]/"docs/evidence/ahti-cache/1-trials.jsonl.gz"


class DesignTests(unittest.TestCase):
    def test_positions_and_predecessors(self):
        plan = [schedule(i) for i in range(1,5)]
        for order in plan:
            self.assertCountEqual(order,ARMS)
        for column in zip(*plan):
            self.assertCountEqual(column,ARMS)
        transitions = [(a,b) for order in plan for a,b in zip(order,order[1:])]
        self.assertCountEqual(transitions,[(a,b) for a in ARMS for b in ARMS if a!=b])

    def test_interaction(self):
        rows = [dict(policy=p,action=a,sql=n) for (p,a),n in zip(ARMS,(10,30,50,60))]
        e = effects(rows,"sql")
        self.assertEqual(e["schedule_before"],20)
        self.assertEqual(e["schedule_after"],10)
        self.assertEqual(e["release_retry"],40)
        self.assertEqual(e["release_alternate"],30)
        self.assertEqual(e["interaction"],-10)
        self.assertEqual(e["schedule_average"]+e["release_average"],e["diagonal"])

    def test_one_deviation_excludes_whole_store_from_sensitivity(self):
        blocks = [dict(trials=[dict(block=b,policy=p,action=a,sql=1,controlled=True)
                               for p,a in ARMS]) for b in (1,2)]
        blocks[0]["trials"][2]["controlled"] = False
        self.assertEqual(controlled_blocks(blocks),blocks[1]["trials"])
        self.assertEqual(len(blocks[0]["trials"]),4)

    def test_no_partial_contrasts(self):
        rows = [dict(policy=p,action=a,sql=1) for p,a in ARMS[:-1]]
        with self.assertRaisesRegex(ValueError,"incomplete block"):
            effects(rows,"sql")
        self.assertIsNone(summarize([]))


class EvidenceTests(unittest.TestCase):
    def row(self, action):
        with gzip.open(ARCHIVE,"rt") as f:
            next(f)
            row = next(r for r in map(json.loads,f) if r["cache"]["action"]==action)
        trial(row,1,row["policy"],action)
        return row

    def test_late_intervention(self):
        row = self.row("after")
        row["cache"]["drop"][2] = row["start"]
        with self.assertRaisesRegex(ValueError,"intervention timing"):
            intervention(row,"after")

    def test_unprimed(self):
        row = self.row("before")
        c = row["cache"]
        c["primed"][3] = c["before"][3]
        self.assertFalse(intervention(row,"before")["controlled"])

    def test_control_eviction(self):
        row = self.row("before")
        sample = next(s for s in row["trace"] if s[0]>=row["start"])
        sample[3] = row["trace"][0][3]-TOLERANCE-1
        self.assertFalse(intervention(row,"before")["controlled"])

    def test_ineffective_release(self):
        row = self.row("after")
        row["cache"]["loaded"][3] = row["trace"][0][3]
        t = intervention(row,"after")
        self.assertEqual(t["file_errors_mib"]["loaded"],SIZE/MIB)
        self.assertFalse(t["controlled"])

    def test_action_swapped(self):
        with self.assertRaisesRegex(ValueError,"cache command"):
            intervention(self.row("before"),"after")

    def test_missing_grant(self):
        row = self.row("after")
        i = next(i for i,e in enumerate(row["events"]) if e[-1][0]=="admit")
        row["events"].pop(i)
        with self.assertRaises(ValueError):
            trial(row,1,row["policy"],"after")

    def test_wrong_side_of_baseline(self):
        for action in ("before","after"):
            row = self.row(action)
            at = row["trace"][0][0] if action=="before" else row["before"]["at"]
            row["cache"]["drop"][1:3] = [at,at]
            with self.assertRaisesRegex(ValueError,"baseline timing"):
                intervention(row,action)

    def test_truncate_size(self):
        row = self.row("after")
        row["cache"]["drop"][3] = SIZE
        with self.assertRaisesRegex(ValueError,"cache command"):
            intervention(row,"after")


if __name__=="__main__":
    unittest.main()
