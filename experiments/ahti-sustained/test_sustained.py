"""Pin who may try next, clock edges and accounting across the cutoff."""
import gzip
import json
import unittest

from sustained import (CHUNK, CLIENTS, DURATION, HERE, MIB, Queues,
                       SECOND, SQL, WORKER)
from replay_sustained import at_boundary, progress, replay, samples

ARCHIVE = HERE.parents[1]/"docs/evidence/ahti-sustained/trials.jsonl.gz"


class QueueTests(unittest.TestCase):
    def test_refill_stops_at_cutoff(self):
        q = Queues("retry",0)
        q.grant(SQL)
        q.finish(SQL,DURATION-1)
        self.assertEqual(len(q.waiting[SQL]),CLIENTS)
        q.grant(SQL)
        q.finish(SQL,DURATION)
        self.assertEqual(len(q.waiting[SQL]),CLIENTS-1)
        q.grant(WORKER)
        q.finish(WORKER,DURATION+1)
        self.assertFalse(q.waiting[WORKER])

    def test_alternate_allows_overlap(self):
        q = Queues("alternate",0)
        self.assertTrue(q.defer(WORKER))
        q.grant(SQL)
        self.assertFalse(q.defer(WORKER))
        q.finish(SQL,1)
        self.assertTrue(q.defer(SQL))
        q.grant(WORKER)
        self.assertFalse(q.defer(SQL))
        q.finish(WORKER,2)
        self.assertTrue(q.defer(WORKER))

    def test_oldest_keeps_fifo_age(self):
        q = Queues("oldest",0)
        for i in range(CLIENTS):
            self.assertTrue(q.defer(WORKER))
            q.grant(SQL)
            q.finish(SQL,i+1)
        self.assertTrue(q.defer(SQL))
        q.grant(WORKER)
        q.finish(WORKER,CLIENTS+1)
        self.assertTrue(q.defer(WORKER))

    def test_single_queue_progress(self):
        for policy in ("alternate","oldest","retry"):
            q = Queues(policy,0)
            q.grant(SQL)
            q.grant(WORKER)
            q.finish(WORKER,DURATION)
            q.finish(SQL,DURATION+1)
            self.assertFalse(q.defer(SQL))

    def test_no_completion_is_a_full_gap(self):
        t = progress([], [0], 0, 1)
        self.assertEqual(t["gap_s"],300)
        self.assertEqual(t["observed_wait_s"],300)
        self.assertIsNone(t["wait_p95_ms"])
        self.assertEqual(t["left"],1)

    def test_release_at_cutoff_counts_in_drain(self):
        jobs = [[0,5,None,SECOND],[SECOND,DURATION-1,None,DURATION]]
        t = progress(jobs,[],0,1)
        self.assertEqual((t["completed"],t["drain_completions"]),(1,1))
        self.assertEqual(t["gap_s"],299)
        self.assertEqual(t["cutoff"]["live"],1)

    def test_drain_cannot_extend_load_wait(self):
        jobs = [[0,DURATION+SECOND,None,DURATION+2*SECOND]]
        t = progress(jobs,[],0,1)
        self.assertEqual(t["cutoff"]["oldest_ms"],300000)
        self.assertEqual(t["observed_wait_s"],300)
        self.assertEqual(t["bins"][-1]["waiting"],1)
        self.assertEqual(at_boundary(jobs,[],DURATION+SECOND)["waiting"],1)


class EvidenceTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        with gzip.open(ARCHIVE,"rt") as f:
            cls.row = json.loads(next(f))
        replay(cls.row)
        samples(cls.row)

    def test_phantom_arrival(self):
        row = self.row
        sql,worker = row["jobs"]
        job = list(sql[0])
        job[0] += 1
        with self.assertRaisesRegex(ValueError,"FIFO"):
            replay(dict(row,jobs=[[job,*sql[1:]],worker]))

    def test_lost_release(self):
        with self.assertRaisesRegex(ValueError,"unreleased"):
            replay(dict(self.row,events=self.row["events"][:-1]))

    def test_wrong_pending_bytes(self):
        events = list(self.row["events"])
        at,end,n,(kind,i,total) = events[0]
        events[0] = [at,end,n,[kind,i,total+CHUNK]]
        with self.assertRaisesRegex(ValueError,"bad grant"):
            replay(dict(self.row,events=events))

    def test_missing_recovery(self):
        row = self.row
        trace = [s for s in row["trace"] if s[0]<row["drained"]+SECOND]
        with self.assertRaisesRegex(ValueError,"sample boundaries"):
            samples(dict(row,trace=trace))

    def test_probe_spike(self):
        probes = list(self.row["probes"])
        i = len(probes)//2
        probes[i] = list(probes[i])
        probes[i][2] = self.row["window"][1]+513*MIB
        self.assertGreaterEqual(samples(dict(self.row,probes=probes))["peak_mib"],513)

    def test_policy_bypass(self):
        row = dict(self.row,policy="alternate")
        # From idle, SQL wins the simultaneous-start tie.
        event = [row["start"],row["start"]+1,CHUNK,["admit",WORKER,CHUNK]]
        with self.assertRaisesRegex(ValueError,"priority bypass"):
            replay(dict(row,events=[event]))

    def test_worker_must_touch_pages(self):
        sql,worker = self.row["jobs"]
        job = list(worker[0])
        load,free = job[2]
        job[2] = [[*load[:4], load[3]],free]
        with self.assertRaisesRegex(ValueError,"worker charge"):
            replay(dict(self.row,jobs=[sql,[job,*worker[1:]]]))

    def test_invalid_refusal(self):
        events = list(self.row["events"])
        i = next(i for i,e in enumerate(events) if e[-1][0]=="wait")
        at,end,n,(kind,side,pending,_) = events[i]
        events[i] = [at,end,n,[kind,side,pending,n]]
        with self.assertRaisesRegex(ValueError,"invalid refusal"):
            replay(dict(self.row,events=events))

    def test_both_permits_accounted_only_during_load(self):
        # Reconstruct the union for each side from its own job boundaries,
        # independently of the replayer's live set.
        r = self.row
        held = [[],[]]
        for at,end,_,(kind,i,*_) in r["events"]:
            if kind=="admit":
                held[i].append([end])
            if kind=="released":
                held[i][-1].append(at)
        until = r["start"]+DURATION
        duration = sum(max(0,min(until,b,d)-max(a,c))
                       for a,b in held[0] for c,d in held[1])
        _,result = replay(r)
        self.assertAlmostEqual(result["shared_pct"],100*duration/DURATION)
        self.assertAlmostEqual(result["shared_pct"],sum(result["shared_bins_pct"])/10)

    def test_false_policy_yield(self):
        events = list(self.row["events"])
        at,end,n,reply = events[0]
        events[0] = [at,end,n,["yield",reply[1]]]
        with self.assertRaisesRegex(ValueError,"spurious yield"):
            replay(dict(self.row,events=events))


if __name__ == "__main__":
    unittest.main()
