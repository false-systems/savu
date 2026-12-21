"""Reject early returns, mismatched charges and incomplete accounting."""
import gzip
import json
import unittest

from materialized import CEILING, CHUNK, FIRST_ID, HERE, INTERVAL, ORDER
from replay_materialized import confirmation, crossing_detail, file_history, trial

ARCHIVE = HERE.parents[1]/"docs/evidence/ahti-materialized/trials.jsonl.gz"


def sample(t,charge=CHUNK):
    return [t,charge+CHUNK,CHUNK,charge,charge]


class ReleaseTests(unittest.TestCase):
    def setUp(self):
        self.points = [sample(100),sample(100+INTERVAL)]
        self.fill = dict(at=0,deadline=20000,target=CHUNK,done=6000,baseline=sample(1,0),
                         writes=[["ram","append",50,90,CHUNK]],observations=[self.points])
        self.drop = ["ram","release",20010,20100,0]
        self.events = [(20,40,"admit",FIRST_ID),(5200,5300,"released",FIRST_ID)]

    def replay(self):
        return file_history(self.fill,self.drop,self.events)

    def test_confirmed_while_resident(self):
        result = self.replay()
        self.assertEqual(result["confirmed_ms"],[5.01])
        self.assertTrue(result["by_deadline"])

    def test_stale_first_reading(self):
        self.points[0][-1] = 0
        with self.assertRaisesRegex(ValueError,"missing confirmation"):
            self.replay()

    def test_no_single_or_rushed_sample(self):
        self.assertFalse(confirmation(self.points[:1],CHUNK,90,20000,6000))
        self.points[1][0] -= 1
        self.assertFalse(confirmation(self.points,CHUNK,90,20000,6000))

    def test_file_and_total_must_cover_length(self):
        for index in (1,3):
            points = [sample(100),sample(100+INTERVAL)]
            points[-1][index] = CHUNK-1
            self.assertFalse(confirmation(points,CHUNK,90,20000,6000))

    def test_deadline_is_exclusive(self):
        self.assertFalse(confirmation(self.points,CHUNK,90,self.points[1][0],6000))

    def test_clock_before_sync(self):
        self.points[0][0] = 89
        with self.assertRaisesRegex(ValueError,"observation clock"):
            self.replay()

    def test_early_return(self):
        self.events[1] = (5099,5200,"released",FIRST_ID)
        with self.assertRaisesRegex(ValueError,"writer clock"):
            self.replay()

    def test_keep_unconfirmed_until_truncated(self):
        self.points[1][-1] = 0
        self.fill["done"] = 20000
        with self.assertRaisesRegex(ValueError,"without confirmation"):
            self.replay()
        self.events[1] = (20101,20110,"released",FIRST_ID)
        self.assertEqual(self.replay()["missing_confirmation"],1)

    def test_late_unused_grant(self):
        self.fill.update(done=20001,writes=[],observations=[])
        self.events = [(19999,20001,"admit",FIRST_ID),(20101,20110,"released",FIRST_ID)]
        self.assertEqual(self.replay()["unused"],1)

    def test_crossing_must_precede_release_to_identify_live_permit(self):
        row = dict(trace=[sample(30,0)],events=[])
        readings = [(150,150,CEILING+1,"driver"),(5200,5200,CEILING+2,"server")]
        result = crossing_detail(row,self.fill,20010,self.events,readings)
        self.assertEqual(result["chunk"],1)
        self.assertEqual(result["driver"],1)
        self.assertEqual(result["server"],1)
        result = crossing_detail(row,self.fill,20010,self.events,readings[1:])
        self.assertNotIn("chunk",result)

    def test_missing_return(self):
        self.events.pop()
        with self.assertRaisesRegex(ValueError,"writer coverage"):
            self.replay()


class ArchiveTests(unittest.TestCase):
    def setUp(self):
        with gzip.open(ARCHIVE,"rt") as f:
            next(f)
            self.row = json.loads(next(f))

    def test_wrong_target(self):
        self.row["moves"][0]["target"] += CHUNK
        with self.assertRaisesRegex(ValueError,"target"):
            trial(self.row,*ORDER[0])

    def test_missing_grant(self):
        events = self.row["events"]
        del events[next(i for i,e in enumerate(events) if e[-1][:2]==["admit",FIRST_ID])]
        with self.assertRaises(ValueError):
            trial(self.row,*ORDER[0])

    def test_wrong_length(self):
        self.row["moves"][0]["writes"][0][-1] -= 1
        with self.assertRaisesRegex(ValueError,"uncovered append"):
            trial(self.row,*ORDER[0])


if __name__=="__main__":
    unittest.main()
