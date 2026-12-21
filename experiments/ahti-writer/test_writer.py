"""Mutation tests for the shared guard and file lifetime."""
from copy import deepcopy
import gzip
import json
import unittest

from writer_plan import CHUNK, FIRST_ID, HERE, ORDER
from replay_writer import audit, file_history, fixed_ceiling, permits_to_fit, split_events, trial

ARCHIVE = HERE.parents[1]/"docs/evidence/ahti-writer/trials.jsonl.gz"


class ProtocolTests(unittest.TestCase):
    def setUp(self):
        self.fill = dict(at=100,deadline=200,target=2*CHUNK,done=200,
                         writes=[["ram","append",120,130,CHUNK]])
        self.drop = ["ram","release",201,205,0]
        self.events = [(110,115,"admit",FIRST_ID),(140,145,"wait",FIRST_ID+1),
                       (210,215,"released",FIRST_ID)]

    def replay(self):
        return file_history(self.fill,self.drop,self.events)

    def test_partial_timeout(self):
        p = self.replay()
        self.assertFalse(p["complete"])
        self.assertEqual(p["written_mib"],64)
        self.assertEqual(p["writer_waits"],1)

    def test_release_before_truncation(self):
        self.events[-1] = (203,205,"released",FIRST_ID)
        with self.assertRaisesRegex(ValueError,"early or wrong release"):
            self.replay()

    def test_write_before_admission(self):
        self.fill["writes"][0][2] = 114
        with self.assertRaisesRegex(ValueError,"append without coverage"):
            self.replay()

    def test_deadline_is_exclusive(self):
        self.events[1] = (200,200,"wait",FIRST_ID+1)
        with self.assertRaisesRegex(ValueError,"deadline"):
            self.replay()

    def test_late_reply_is_returned_unused(self):
        self.events[1] = (199,200,"admit",FIRST_ID+1)
        self.events.append((216,220,"released",FIRST_ID+1))
        self.assertEqual(self.replay()["granted"],2)
        self.events.pop()
        with self.assertRaisesRegex(ValueError,"writer coverage"):
            self.replay()

    def test_project_only_verified_balances(self):
        row = dict(start=10,drained=25,events=[
            [10,11,CHUNK,["admit",FIRST_ID,CHUNK]],
            [12,13,2*CHUNK,["admit",1,3*CHUNK]],
            [14,15,0,["released",FIRST_ID,2*CHUNK]],
            [16,17,0,["released",1,0]]])
        original = deepcopy(row)
        regular,writer = split_events(row)
        self.assertEqual(row,original)
        self.assertEqual(regular[0][3][-1],2*CHUNK)
        self.assertEqual(len(writer),2)
        row["events"][1][-1][-1] -= CHUNK
        with self.assertRaisesRegex(ValueError,"shared balance"):
            split_events(row)


class AccountingTests(unittest.TestCase):
    def test_saturated_reply_is_ambiguous(self):
        self.assertIsNone(permits_to_fit(0,CHUNK,6*CHUNK))

    def test_smallest_whole_permit_credit(self):
        self.assertEqual(permits_to_fit(1,CHUNK,CHUNK),1)
        self.assertEqual(permits_to_fit(CHUNK,2*CHUNK,CHUNK),1)
        self.assertIsNone(permits_to_fit(CHUNK-1,2*CHUNK,CHUNK))
        self.assertEqual(permits_to_fit(CHUNK-1,2*CHUNK,2*CHUNK),2)

    def test_require_charge_on_both_sides_of_call(self):
        times = [1,5,7,9]
        row = dict(start=0,trace=[[t,3*CHUNK,0,0,CHUNK] for t in times],
                   events=[[6,8,CHUNK,["wait",3,CHUNK,1]]])
        fill = dict(writes=[["ram","append",2,4,CHUNK]])
        def verified():
            return audit(row,times,fill,10)["decisions"]["writer"]["verified"]
        self.assertEqual(verified(),1)
        for i in (1,2,3):
            row["trace"][i][-1] = 0
            self.assertEqual(verified(),0)
            row["trace"][i][-1] = CHUNK

    def test_file_can_grow_while_total_falls(self):
        row = dict(start=0,trace=[[1,3*CHUNK,2*CHUNK,0,0],[5,2*CHUNK,0,CHUNK,CHUNK]],
                   events=[])
        fill = dict(writes=[["ram","append",2,4,CHUNK]])
        result = audit(row,[1,5],fill,10)
        self.assertEqual(result["losses"][0]["current_delta_mib"],-64)
        self.assertEqual(result["matched"],1)


class ArchiveTests(unittest.TestCase):
    def setUp(self):
        with gzip.open(ARCHIVE,"rt") as f:
            self.setup = json.loads(next(f))
            self.row = json.loads(next(f))

    def test_wrong_ceiling(self):
        self.setup["window"][2] += 1
        with self.assertRaisesRegex(ValueError,"fixed ceiling"):
            fixed_ceiling(self.setup)

    def test_changed_target(self):
        self.row["moves"][0]["target"] += CHUNK
        with self.assertRaisesRegex(ValueError,"target"):
            trial(self.row,*ORDER[0])

    def test_uncovered_append(self):
        self.row["moves"][0]["writes"][0][-1] += 1
        with self.assertRaisesRegex(ValueError,"append without coverage"):
            trial(self.row,*ORDER[0])

    def test_missing_grant(self):
        events = self.row["events"]
        del events[next(i for i,e in enumerate(events) if e[-1][:2]==["admit",FIRST_ID])]
        with self.assertRaises(ValueError):
            trial(self.row,*ORDER[0])


if __name__=="__main__":
    unittest.main()
