"""Check that the kernel can isolate a short peak on one memory.peak handle."""
import json
import mmap
import os
from pathlib import Path


def reset(fd):
    if os.pwrite(fd, b"1", 0) != 1:
        raise OSError("peak reset failed")
    return read(fd)


def read(fd):
    return int(os.pread(fd, 64, 0))


def check(v):
    size = 32 << 20
    if (v["faulted"] - v["start"] < size//2 or v["faulted"] > v["released"]
            or v["released"] - v["reset"] < size//2 or v["lifetime"] < v["released"]):
        raise ValueError(f"window peak calibration failed: {v}")


if __name__ == "__main__":
    path, = [line[3:] for line in Path("/proc/self/cgroup").read_text().splitlines() if line.startswith("0::")]
    if not path.endswith("/savu-interval-calibration.service"):
        raise SystemExit("use the dedicated calibration service")
    peak = Path("/sys/fs/cgroup")/path.lstrip("/")/"memory.peak"
    with peak.open("r+b", buffering=0) as f:
        fd = f.fileno()
        data = {"start":reset(fd)}
        with mmap.mmap(-1, 32 << 20) as pages:
            for index in range(0, len(pages), 4096):
                pages[index] = 1
            data["faulted"] = read(fd)
        data["released"] = read(fd)
        data["reset"] = reset(fd)
        data["lifetime"] = int(peak.read_text())
    check(data)
    print(json.dumps(data, indent=2))
