"""Establish and record a cold state for the one validated file, then exec q0."""

import json
import os
import pathlib
import subprocess
import sys


def main():
    path, expected, binary, oracle = sys.argv[1:]
    identity = json.loads(pathlib.Path(expected).read_text())
    with open(path, "rb", buffering=0) as file:
        stat = os.fstat(file.fileno())
        observed = {
            "device": stat.st_dev,
            "inode": stat.st_ino,
            "bytes": stat.st_size,
            "mtime_ns": stat.st_mtime_ns,
        }
        if any(identity[key] != value for key, value in observed.items()):
            raise ValueError("workload file differs from the validated inode")
        os.posix_fadvise(file.fileno(), 0, 0, os.POSIX_FADV_DONTNEED)
    usage = subprocess.check_output(
        ["fincore", "--raw", "--noheadings", "--output", "PAGES", path], text=True
    )
    resident = int(usage.strip())
    print(json.dumps({
        "kind": "file_cache",
        "method": "posix_fadvise DONTNEED and fincore PAGES",
        "resident_pages": resident,
        **observed,
    }), flush=True)
    if resident != 0:
        raise ValueError("could not verify zero resident pages before opening q0")
    os.execv(binary, [binary, "measure", path, oracle])


if __name__ == "__main__":
    main()
