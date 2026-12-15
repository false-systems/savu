from unittest import TestCase, main

from arenas import MIB, THREADS, arm, check, compare, heaps
from test_retention import trace


def sample(c):
    out = trace(c)
    out["allocator"] = dict(setting=c["additional"],
                            xml='<malloc version="1"><heap nr="0"/></malloc>')
    return out


class ArenaTests(TestCase):
    def test_require_the_selected_setting_and_one_heap(self):
        c = arm(229376, 1, "mixed", "one")
        out = sample(c)
        self.assertEqual(check(c, out)["arenas"], 1)
        out["allocator"]["setting"] = "default"
        with self.assertRaises(ValueError):
            check(c, out)
        out = sample(c)
        out["allocator"]["xml"] = '<malloc version="1"><heap nr="0"/><heap nr="1"/></malloc>'
        with self.assertRaises(ValueError):
            check(c, out)

    def test_reject_invalid_telemetry(self):
        for xml in ["", '<malloc version="1"/>', '<malloc version="2"><heap nr="0"/></malloc>',
                    '<malloc version="1"><heap nr="1"/></malloc>']:
            with self.assertRaises(ValueError):
                heaps(xml)

    def test_gap_could_close_by_making_the_control_worse(self):
        rows = []
        for g in (229376, 458752):
            for n in (1, 2):
                for mode in THREADS:
                    for setting in ("default", "one"):
                        c = arm(g, n, mode, setting)
                        out = sample(c)
                        if mode == "mixed" or (mode == "fresh" and setting == "one"):
                            out["isolation"]["peak"] += 4*MIB
                        rows.append(check(c, out))
        for b in compare(rows)["blocks"]:
            self.assertTrue(b["small_gap"] and b["reproduced"])
            self.assertEqual(b["gap_reduction"], 4*MIB)
            self.assertFalse(b["mixed_improved"])
        with self.assertRaises(ValueError):
            compare(rows[:-1] + [rows[0]])
        rows[0]["budget"] += 1
        with self.assertRaises(ValueError):
            compare(rows)


if __name__ == "__main__":
    main()
