"""Keep a measured file in the page cache alongside the original worker."""
import ctypes
import json
import mmap
import os
from pathlib import Path
import runpy
import socket
import sys
import tempfile
import threading
import time

WRITER = Path(__file__).resolve().parent.parent / "ahti-writer"
sys.path.insert(0, str(WRITER))
worker = runpy.run_path(str(WRITER / "worker.py"))
MIB = 1 << 20
mincore = ctypes.CDLL(None, use_errno=True).mincore
mincore.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.c_void_p]


def resident(mapping):
    if mapping is None:
        return 0
    pages = len(mapping) // mmap.PAGESIZE
    vec = (ctypes.c_ubyte * pages)()
    address = ctypes.addressof(ctypes.c_char.from_buffer(mapping))
    if mincore(address, len(mapping), vec):
        raise OSError(ctypes.get_errno(), "mincore")
    return sum(v & 1 for v in vec) * mmap.PAGESIZE


class Commands:
    def __init__(self, stream):
        self.stream = stream
        self.write = stream.write

    def __iter__(self):
        mapping = None
        with tempfile.TemporaryFile(dir=".", buffering=0) as backing:
            block = os.urandom(MIB)
            for line in self.stream:
                if not line.startswith(b"cache "):
                    yield line
                    continue
                amount = int(line.split()[1])
                start = time.monotonic_ns()//1000
                if amount == -1:
                    present = resident(mapping)
                    if mapping is not None:
                        mapping.close()
                        mapping = None
                    backing.truncate(0)
                    backing.seek(0)
                elif 0 <= amount <= 256 and mapping is None:
                    for _ in range(amount):
                        if backing.write(block) != MIB:
                            raise RuntimeError("short cache write")
                    os.fsync(backing.fileno())
                    if amount:
                        mapping = mmap.mmap(backing.fileno(), amount*MIB)
                    present = resident(mapping)
                else:
                    raise RuntimeError("bad cache command")
                reply = [amount, start, time.monotonic_ns()//1000, present]
                self.write((json.dumps(reply)+"\n").encode())


if __name__ == "__main__":
    with socket.socket(socket.AF_UNIX) as control, socket.socket(socket.AF_UNIX) as listener:
        control.bind("scratch.sock")
        control.listen(1)
        threading.Thread(target=worker["scratch"], args=(control,), daemon=True).start()
        listener.bind("pressure.sock")
        listener.listen(1)
        conn, _ = listener.accept()
        with conn, conn.makefile("rwb", buffering=0) as channel:
            worker["serve"](Commands(channel))
