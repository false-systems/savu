"""Cache one private scratch file in the same process as the mapping worker."""
import json
import os
from pathlib import Path
import runpy
import socket
import tempfile
import time

from cache_plan import HERE, MIB, SIZE

# Keep the measured mapping and unmapping code identical to the last run.
serve = runpy.run_path(str(HERE.parent/"ahti-fairness/worker.py"))["serve"]


class CacheChannel:
    def __init__(self, channel, scratch):
        self.channel = channel
        self.scratch = scratch
        self.buffer = bytearray(os.urandom(MIB))
        self.primed = False

    def write(self, data):
        return self.channel.write(data)

    def control(self, action):
        f = self.scratch
        begin = time.monotonic_ns()//1000
        if action == "prime" and not self.primed:
            f.seek(0)
            for _ in range(SIZE//MIB):
                if f.write(self.buffer) != MIB:
                    raise RuntimeError("short scratch write")
            os.fsync(f.fileno())
            self.primed = True
        elif action == "drop" and self.primed:
            f.truncate(0)
            self.primed = False
        else:
            raise ValueError("cache order")
        return [action,begin,time.monotonic_ns()//1000,os.fstat(f.fileno()).st_size]

    def __iter__(self):
        for line in self.channel:
            if line in (b"prime\n",b"drop\n"):
                reply = self.control(line.decode().strip())
                self.write((json.dumps(reply)+"\n").encode())
            else:
                yield line


if __name__ == "__main__":
    with socket.socket(socket.AF_UNIX) as listener, tempfile.TemporaryFile(dir=".",buffering=0) as scratch:
        listener.bind("pressure.sock")
        listener.listen(1)
        conn,_ = listener.accept()
        with conn,conn.makefile("rwb",buffering=0) as channel:
            serve(CacheChannel(channel,scratch))
