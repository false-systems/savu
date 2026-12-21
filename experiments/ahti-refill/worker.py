"""Run scratch commands independently of the anonymous mapping worker."""
import json
import os
import runpy
import socket
import tempfile
import threading

from refill import HERE

cache = runpy.run_path(str(HERE.parent/"ahti-cache/worker.py"))


def scratch(listener):
    conn,_ = listener.accept()
    with conn, conn.makefile("rwb",buffering=0) as channel, \
            tempfile.TemporaryFile(dir=".",buffering=0) as disk, \
            os.fdopen(os.memfd_create("refill"),"w+b",buffering=0) as ram:
        files = {k:cache["CacheChannel"](channel,f) for k,f in (("ram",ram),("disk",disk))}
        for line in channel:
            kind,action = line.decode().split()
            reply = files[kind].control(action)
            channel.write((json.dumps([kind,*reply])+"\n").encode())


if __name__=="__main__":
    with socket.socket(socket.AF_UNIX) as control, socket.socket(socket.AF_UNIX) as listener:
        control.bind("scratch.sock")
        control.listen(1)
        thread = threading.Thread(target=scratch,args=(control,),daemon=True)
        thread.start()
        listener.bind("pressure.sock")
        listener.listen(1)
        conn,_ = listener.accept()
        with conn, conn.makefile("rwb",buffering=0) as channel:
            cache["serve"](channel)
