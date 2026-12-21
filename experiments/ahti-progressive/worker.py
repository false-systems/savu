"""Only the private synthetic scratch file can lose a disposable suffix."""
import json
import os
from pathlib import Path
import runpy
import socket
import threading
import time
from unittest.mock import patch

from progressive import MIB, STEPS, patience
from writer_plan import CHUNK, SIZE

sizing = Path(__file__).resolve().parent.parent/"ahti-sizing"
common = runpy.run_path(str(sizing/"worker.py"))
backing = runpy.run_path(str(sizing/"stable/worker.py"))["backing"]


def resize(ram, size, step, block):
    if (step not in STEPS or size//MIB not in patience.SIZES or
            size != os.fstat(ram.fileno()).st_size or size % MIB):
        raise ValueError("unexpected scratch step")
    keep = size-step*MIB
    if step:
        ram.truncate(keep)
    # Check the retained boundary in the control too.
    if os.pread(ram.fileno(), 4096, keep-4096) != block[-4096:]:
        raise RuntimeError("retained scratch page changed")


def scratch(listener):
    conn, _ = listener.accept()
    with conn, conn.makefile("rwb", buffering=0) as channel, \
            os.fdopen(os.memfd_create("progressive-scratch"), "w+b", buffering=0) as ram:
        block = os.urandom(MIB)
        stepped = False
        for line in channel:
            kind, action = line.decode().split()
            if kind != "ram":
                raise ValueError("unexpected scratch kind")
            size = os.fstat(ram.fileno()).st_size
            start = time.monotonic_ns()//1000
            if action in ("drop", "release"):
                ram.truncate(0)
                stepped = False
            elif action == "empty" and not size:
                pass
            elif action in ("step0", "step64", "step128") and not stepped:
                resize(ram, size, int(action[4:]), block)
                stepped = True
            elif not stepped and ((action == "prime" and not size) or
                                  (action == "append" and size+CHUNK <= max(patience.SIZES)*MIB)):
                ram.seek(size)
                for _ in range((SIZE if action == "prime" else CHUNK)//MIB):
                    if ram.write(block) != MIB:
                        raise RuntimeError("short scratch write")
                os.fsync(ram.fileno())
            else:
                raise ValueError("unexpected file transition")
            reply = [kind, action, start, time.monotonic_ns()//1000, os.fstat(ram.fileno()).st_size]
            channel.write((json.dumps(reply)+"\n").encode())


if __name__ == "__main__":
    with socket.socket(socket.AF_UNIX) as control, socket.socket(socket.AF_UNIX) as listener:
        control.bind("scratch.sock")
        control.listen(1)
        threading.Thread(target=scratch, args=(control,), daemon=True).start()
        listener.bind("pressure.sock")
        listener.listen(1)
        conn, _ = listener.accept()
        with conn, conn.makefile("rwb", buffering=0) as channel, patch("tempfile.TemporaryFile", backing):
            common["worker"]["serve"](common["Commands"](channel))
