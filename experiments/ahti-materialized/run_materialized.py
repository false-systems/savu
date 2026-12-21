"""Return a writer grant after synchronous append and two matching charge readings."""
import os
from pathlib import Path
import tempfile
import time
from unittest.mock import patch

from materialized import CHUNK, FIRST_ID, HERE, INTERVAL, LOAD, ORDER, SECOND, WRITER, matches, moves
from run_writer import Writer, driver, file_command, now, run_trial


class ObservedWriter(Writer):
    def __init__(self,group):
        super().__init__()
        self.group = group

    def observe(self,length,deadline,points):
        while now()<deadline:
            point = driver.reading(self.group)
            points.append(point)
            if (point[0]<deadline and len(points)>=2 and point[0]-points[-2][0]>=INTERVAL
                    and matches(points[-2],length) and matches(point,length)):
                return True
            time.sleep(max(0,min(INTERVAL,deadline-now()))/SECOND)
        return False

    def fill(self,control,size):
        if self.live:
            raise RuntimeError("unreleased file")
        at = now()
        deadline = self.start+(7+7*self.index)*SECOND
        baseline = driver.reading(self.group)
        if baseline[4]!=0:
            raise RuntimeError("unexpected shared memory before write")
        writes,observations = [],[]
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
            length = (len(writes)+1)*CHUNK
            writes.append(file_command(control,"append",length))
            observations.append([])
            if not self.observe(length,deadline,observations[-1]):
                # The inherited cleanup truncates before dropping any unconfirmed grant.
                break
            self.call(ident,0)
            self.live.remove(ident)
        return dict(at=at,deadline=deadline,target=size,writes=writes,done=now(),
                    baseline=baseline,observations=observations)


def trial(group,pool,channel,worker,control,policy,sizes):
    writer = ObservedWriter(group)
    with patch.object(driver,"Dispatcher",writer.bind), patch.object(driver,"MOVES",moves(sizes)), \
            patch.object(driver,"command",writer.command):
        return run_trial(group,pool,channel,worker,control,policy,"materialized")


if __name__=="__main__":
    os.umask(0o077)
    os.sched_setaffinity(0,driver.DRIVER)
    target = HERE/"target"
    target.mkdir(exist_ok=True)
    out = Path(tempfile.mkdtemp(prefix="run-",dir=target))
    print(out,flush=True)
    print(driver.preflight(),flush=True)
    with tempfile.TemporaryDirectory(dir=target) as tmp, patch.object(driver.host,"HERE",WRITER), \
            patch.object(driver.run_cache,"HERE",HERE), patch.object(driver.host,"measure",driver.measure), \
            patch.object(driver.sustained,"DURATION",LOAD), patch.object(driver,"ORDER",ORDER), \
            patch.object(driver.host,"GUARD",WRITER/"target/guard"), patch.object(driver,"trial",trial):
        driver.host.run(Path(tmp),out)
    print("completed",out,flush=True)
