"""Audit all results, including the SQL outcomes at the predicted one-byte boundary."""
import csv
import json
from pathlib import Path
import sys

MIB = 1 << 20
matrix = {14:[0,2,4,6], 18:[0,4,7], 22:[0,4,7]}

def verify(path, fork=False):
    N, D = (7_897_152, 11_567_168) if fork else (7_897_088, 11_567_104)
    boundary = 18 * MIB - D
    claims = {"N":N, "D":D}
    with open(path) as src:
        rows = list(csv.DictReader(src))
    expected = [(m, slot * MIB, mode, order)
                for m, slots in matrix.items() for slot in slots
                for mode, order in [("Serial","ND"), ("Held","ND"), ("Race","ND"), ("Race","DN")]]
    expected.extend((18,slot,"Serial","ND") for slot in range(boundary-1,boundary+2))
    if fork:
        expected.append((18,7_307_264,"Serial","ND"))
    assert len(rows)==len(expected)
    results = {}
    cutoff = []
    for row,(m,slot,mode,order) in zip(rows,expected):
        assert (int(row["mib"]),int(row["slot_bytes"]),row["mode"],row["peer"]+row["target"]) == (m,slot,mode,order)
        assert int(row["final"]) == 0
        peak, overlap = int(row["peak"]), int(row["overlap_peak"])
        assert peak == max(int(row["peer_peak"]),int(row["target_peak"]),overlap) <= m*MIB
        assert int(row["held"]) == (N if mode=="Held" else 0)
        if mode=="Serial":
            assert overlap == 0
        if mode=="Held":
            assert overlap == N+int(row["target_peak"])
        for owner,key in zip(("peer","target"),order):
            outcome=row[owner+"_result"]
            high=int(row[owner+"_peak"])
            assert 0 < high <= min(claims[key],m*MIB-slot)
            if outcome=="ok":
                assert high==claims[key] and int(row[owner+"_refusals"])==0
            else:
                assert outcome=="refused" and int(row[owner+"_refusals"]) > 0
        both = row["peer_result"]==row["target_result"]=="ok"
        if mode!="Race":
            assert row["peer_result"]=="ok"
            expected_fit = D <= m*MIB - (N if mode=="Held" else slot)
            assert both == expected_fit, row
        if slot%MIB:
            cutoff.append({"slot":slot,"available":m*MIB-slot,"outcome":row["target_result"]})
        else:
            group=results.setdefault(f"{m}/{slot//MIB}",{"race_completed":0,"race_overlap":0})
            if mode=="Race":
                group["race_completed"] += int(both)
                group["race_overlap"] += int(overlap>0)
            else:
                group[mode] = row["target_result"]
    return {"pairs":len(rows),"by_total_and_slot_mib":results,"serial_cutoff":cutoff}

if __name__=="__main__":
    if not __debug__:
        raise SystemExit("Assertions required")
    print(json.dumps(verify(sys.argv[1], '--fork' in sys.argv[2:]), indent=2))
