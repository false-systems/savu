"""Boundary, timing and accounting checks for the refill experiment."""
import gzip
import json
import unittest

from refill import HERE, MIB, ORDER, SECOND, SIZE
from replay_refill import attempts, calibration, delay, permits, phase, summarize, trial

ARCHIVE = HERE.parents[1]/"docs/evidence/ahti-refill/trials.jsonl.gz"


class TimingTests(unittest.TestCase):
    def test_schedule(self):
        self.assertEqual(ORDER,ORDER[::-1])
        self.assertCountEqual(ORDER[:4],[(p,k) for p in ("retry","alternate") for k in ("ram","disk")])

    def test_half_open(self):
        self.assertIsNone(delay(100,[99,200],200))
        self.assertEqual(delay(100,[100,101],200),0)
        self.assertEqual(delay(100,[103,102],200),.002)

    def test_no_response_is_missing(self):
        p = phase(100,200,[[],[]],[],[])
        self.assertIsNone(p["first_shared_ms"])
        self.assertIsNone(p["first_wait_ms"])
        self.assertIsNone(p["worker"]["first_grant_ms"])

    def test_distinct_requests_and_yields(self):
        history = permits([(91,93,0,["yield",0]),(94,95,1,["wait",0]),
                           (96,97,1,["wait",0]),(98,99,1,["admit",0]),
                           (100,101,1,["admit",1]),(110,111,0,["released",0]),
                           (112,113,1,["wait",0]),(114,115,0,["released",1])])
        p = phase(90,120,*history)
        self.assertEqual((p["refusals"],p["deferred"]),(3,2))
        self.assertEqual(p["sql"]["deferred"],2)
        self.assertEqual(p["shared_pct"],30)
        live = phase(105,115,*history)
        self.assertEqual(live["first_shared_ms"],0)
        self.assertTrue(live["sql"]["live"])
        self.assertIsNone(live["sql"]["first_grant_ms"])
        self.assertIsNone(phase(110,115,*history)["first_shared_ms"])

    def test_guard_roundtrip_excludes_time_before_attempt(self):
        calls = [(90,105,1,["wait",1]),(106,110,1,["yield",0]),
                 (120,130,1,["admit",0]),(160,166,1,["wait",1])]
        result = attempts(calls,100,200)
        self.assertEqual(result["first_call_ms"],.020)
        self.assertEqual(result["first_result"],"admit")
        self.assertEqual(result["first_refused_call_ms"],.060)
        self.assertEqual(result["first_refused_roundtrip_ms"],.006)

    def test_empty_subset(self):
        s = summarize([])
        self.assertEqual(s["n"],0)
        self.assertEqual(s["first_wait_ms"],dict(n=0))


class EvidenceTests(unittest.TestCase):
    def setUp(self):
        with gzip.open(ARCHIVE,"rt") as f:
            self.setup = json.loads(next(f))
            self.row = json.loads(next(f))
        self.ceiling = calibration(self.setup)

    def replay(self):
        return trial(self.row,*ORDER[0],self.ceiling)

    def test_calibration(self):
        self.setup["window"][2] += MIB
        with self.assertRaisesRegex(ValueError,"fixed ceiling"):
            calibration(self.setup)

    def test_wrong_command(self):
        self.row["moves"][0][4] = SIZE
        with self.assertRaisesRegex(ValueError,"scratch command"):
            self.replay()

    def test_wrong_time(self):
        self.row["moves"][1][2] -= SECOND
        with self.assertRaisesRegex(ValueError,"transition timing"):
            self.replay()

    def test_eviction_kept(self):
        for s in self.row["trace"]:
            s[4] = 0
        self.assertFalse(any(m["on_target"] for m in self.replay()["moves"]))

    def test_missing_grant(self):
        events = self.row["events"]
        del events[next(i for i,e in enumerate(events) if e[-1][0]=="admit")]
        with self.assertRaises(ValueError):
            self.replay()

    def test_fixed_peak(self):
        self.row["trace"][4][1] = self.ceiling+1
        self.assertTrue(self.replay()["crossed"])


if __name__=="__main__":
    unittest.main()
