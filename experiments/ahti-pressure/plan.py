"""The fixed growth window starts before any background pages are touched."""
MIB = 1 << 20
ROWS = 131072
JOBS = 16
CLIENTS = 4
HORIZON = 5_000_000
SWITCH = 1_000_000
ARMS = ("size", "physical", "reuse")
# (Initial MiB, new MiB at one second, if any)
SCENARIOS = {"baseline": (0, None), "light": (128, None), "moderate": (256, None),
             "heavy": (384, None), "sudden": (0, 384), "recovery": (384, 0)}


def schedule():
    names = list(SCENARIOS)
    for block in range(3):
        for j in range(len(names)):
            case = names[(j+2*block) % len(names)]
            start = (block+names.index(case)) % 3
            for i in range(3):
                yield block+1, case, ARMS[(start+i) % 3]
