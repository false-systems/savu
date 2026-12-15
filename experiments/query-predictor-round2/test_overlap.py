from unittest import TestCase, main

from overlap import history_model, inspect, table


class Witness(TestCase):
    def test_threshold_alignment(self):
        for seed, batch in [(1791, 448), (1792, 449), (1795, 449), (1796, 450)]:
            v2 = dict(stable=1, overlap=1, work=1, response_bound=1)
            _, w, _ = history_model(800001, 8192, seed, v2)
            self.assertEqual((w["batch"], w["count_batch"]), (449, batch))

    def test_live_ids_and_order(self):
        size = 1 << 19
        old, new = table(65536), table(131072)
        raw = [(1, 0, old), (2, 0, size), (3, 0, size), (4, 0, new),
               (1, old, 0), (3, size, size*2), (4, new, 0),
               (2, size, 0), (3, size*2, 0)]
        events = [dict(seq=n, id=i, before=b, after=a, live=0)
                  for n, (i, b, a) in enumerate(raw, 1)]
        trace = dict(log=dict(events=events, key_id=2, count_id=3), mark=7,
                     ticks=[3, 6], reservations=[1, 2], key_bytes=size, count_bytes=2*size)
        w = dict(old_bytes=old, new_bytes=new, key_bytes=size, prior_bytes=size,
                 next_bytes=2*size, table_callback=1, count_callback=1,
                 batch=2, count_batch=2)
        self.assertEqual(inspect(trace, w)[0], [])
        self.assertIn("prior_count", inspect(trace, dict(w, prior_bytes=2*size))[0])
        self.assertIn("count_timing", inspect(trace, dict(w, count_callback=0))[0])
        events[4], events[5] = events[5], events[4]
        events[4]["seq"], events[5]["seq"] = 5, 6
        self.assertIn("allocation_order", inspect(trace, w)[0])
        events.pop()
        with self.assertRaises(ValueError):
            inspect(trace, w)


if __name__ == "__main__":
    main()
