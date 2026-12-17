"""One private mapping inside the disposable Ahti service, controlled over a local socket."""
import json
import mmap
from pathlib import Path
import socket
import time


def anonymous():
    for line in Path("/proc/self/smaps_rollup").read_text().splitlines():
        if line.startswith("Anonymous:"):
            return int(line.split()[1])*1024
    raise RuntimeError("anonymous charge unavailable")


def serve(channel):
    held = None
    for line in channel:
        amount = int(line)
        if amount not in (0, 128, 256, 384) or (held is not None and amount):
            raise ValueError("invalid background transition")
        before = anonymous()
        start = time.monotonic_ns()//1000
        if amount:
            size = amount << 20
            held = mmap.mmap(-1, size, flags=mmap.MAP_PRIVATE | mmap.MAP_ANONYMOUS)
            for offset in range(0, size, mmap.PAGESIZE):
                held[offset] = 1
        elif held is not None:
            held.close()
            held = None
        end = time.monotonic_ns()//1000
        channel.write((json.dumps([amount,start,end,before,anonymous()])+"\n").encode())


if __name__ == "__main__":
    with socket.socket(socket.AF_UNIX) as listener:
        listener.bind("pressure.sock")
        listener.listen(1)
        conn, _ = listener.accept()
        with conn, conn.makefile("rwb", buffering=0) as channel:
            serve(channel)
