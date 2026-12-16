"""Read completed server samples. Timestamps within a probe are wall-clock ns."""
import time


def read_probe(path, after=0):
    """Return a fresh sample, its read time and the byte after its newline."""
    deadline = time.monotonic() + 1
    while time.monotonic() < deadline:
        with path.open("rb") as f:
            f.seek(max(0, f.seek(0, 2)-2048))
            lines = f.read().split(b"\n")
            # Start archiving at this sample's end, even if a partial record
            # follows or another sample arrives before the dispatcher starts.
            offset = f.tell() - len(lines[-1])
        if len(lines) >= 2:
            probe = list(map(int, lines[-2].split(b",")))
            wall = time.time_ns()
            if len(probe) == 16 and after <= probe[0] <= probe[1] <= wall <= probe[0]+100_000_000:
                return probe, wall, offset
        time.sleep(.001)
    raise RuntimeError("no fresh memory telemetry")
