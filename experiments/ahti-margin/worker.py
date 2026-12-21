"""Independently write bounded sizes to one private memory-backed file."""
import json
import os
import runpy
import socket
import threading
import time

from margin import HERE, MIB, SIZE, SIZES

serve = runpy.run_path(str(HERE.parent/"ahti-fairness/worker.py"))["serve"]


def scratch(listener):
    conn,_ = listener.accept()
    with conn, conn.makefile("rwb",buffering=0) as channel, \
            os.fdopen(os.memfd_create("savu-margin"),"w+b",buffering=0) as ram:
        buffer = os.urandom(MIB)
        for line in channel:
            kind,action = line.decode().split()
            size = os.fstat(ram.fileno()).st_size
            start = time.monotonic_ns()//1000
            amount = SIZE//MIB if action=="prime" else int(action) if action.isdecimal() else 0
            if action in ("drop","release") and size:
                ram.truncate(0)
            elif action=="empty" and not size:
                pass
            elif not size and amount in SIZES:
                ram.seek(0)
                for _ in range(amount):
                    if ram.write(buffer)!=MIB:
                        raise RuntimeError("short scratch write")
                os.fsync(ram.fileno())
            else:
                raise ValueError("unexpected file transition")
            reply = [kind,action,start,time.monotonic_ns()//1000,os.fstat(ram.fileno()).st_size]
            channel.write((json.dumps(reply)+"\n").encode())


if __name__=="__main__":
    with socket.socket(socket.AF_UNIX) as control, socket.socket(socket.AF_UNIX) as listener:
        control.bind("scratch.sock")
        control.listen(1)
        threading.Thread(target=scratch,args=(control,),daemon=True).start()
        listener.bind("pressure.sock")
        listener.listen(1)
        conn,_ = listener.accept()
        with conn, conn.makefile("rwb",buffering=0) as channel:
            serve(channel)
