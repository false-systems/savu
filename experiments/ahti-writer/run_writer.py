"""Share one guard and one command lock between SQL, mappings and file growth."""
import json
import os
from pathlib import Path
import tempfile
import time
from unittest.mock import patch

from writer_plan import CHUNK, FIRST_ID, HERE, LOAD, MIB, ORDER, SECOND, moves
import run_refill as driver
from run_refill import Dispatcher, guard, now

run_trial = driver.trial


def file_command(control,action,expected=0):
    control.write(f"ram {action}\n".encode())
    reply = json.loads(control.readline())
    if reply[:2]!=["ram",action] or reply[-1]!=expected:
        raise RuntimeError("unexpected scratch reply")
    return reply


class Writer:
    def __init__(self):
        self.live = []
        self.index = 0

    def bind(self,channel,policy,start):
        self.dispatcher = Dispatcher(channel,policy,start)
        self.start = start
        return self.dispatcher

    def call(self,ident,amount,deadline=None):
        d = self.dispatcher
        with d.lock:
            at = now()
            if deadline is not None and at>=deadline:
                return None
            cmd = f"reserve {ident} {amount}" if amount else f"release {ident}"
            reply = guard(d.channel,cmd)
            d.events.append([at,now(),amount,reply])
            if reply[1]!=ident or reply[0] not in (("admit","wait") if amount else ("released",)):
                raise RuntimeError("unexpected writer permit reply")
            return reply[0]

    def fill(self,control,size):
        if self.live:
            raise RuntimeError("unreleased file")
        at = now()
        deadline = self.start+(7+7*self.index)*SECOND
        writes = []
        while len(writes)*CHUNK<size:
            ident = FIRST_ID+len(writes)
            result = self.call(ident,CHUNK,deadline)
            if result is None:
                break
            if result=="wait":
                time.sleep(min(.025,max(0,deadline-now())/SECOND))
                continue
            self.live.append(ident)
            if now()>=deadline:
                break
            writes.append(file_command(control,"append",(len(writes)+1)*CHUNK))
        return dict(at=at,deadline=deadline,target=size,writes=writes,done=now())

    def command(self,control,kind,action):
        if action in ("prime","drop"):
            return file_command(control,"empty")
        if action=="release":
            reply = file_command(control,"release")
            for ident in self.live:
                self.call(ident,0)
            self.live.clear()
            self.index += 1
            return reply
        return self.fill(control,int(action)*MIB)


def trial(group,pool,channel,worker,control,policy,sizes):
    writer = Writer()
    with patch.object(driver,"Dispatcher",writer.bind), patch.object(driver,"MOVES",moves(sizes)), \
            patch.object(driver,"command",writer.command):
        return run_trial(group,pool,channel,worker,control,policy,"writer")


if __name__=="__main__":
    os.umask(0o077)
    os.sched_setaffinity(0,driver.DRIVER)
    target = HERE/"target"
    target.mkdir(exist_ok=True)
    out = Path(tempfile.mkdtemp(prefix="run-",dir=target))
    print(out,flush=True)
    print(driver.preflight(),flush=True)
    with tempfile.TemporaryDirectory(dir=target) as tmp, patch.object(driver.host,"HERE",HERE), \
            patch.object(driver.run_cache,"HERE",HERE), patch.object(driver.host,"measure",driver.measure), \
            patch.object(driver.sustained,"DURATION",LOAD), patch.object(driver,"ORDER",ORDER), \
            patch.object(driver.host,"GUARD",target/"guard"), patch.object(driver,"trial",trial):
        driver.host.run(Path(tmp),out)
    print("completed",out,flush=True)
