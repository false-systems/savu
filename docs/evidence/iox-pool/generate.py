"""Generate a temporary Rust comparison using two exact source inputs."""
import hashlib
from pathlib import Path
import sys

def read(path, digest):
    data = Path(path).read_bytes()
    if hashlib.sha256(data).hexdigest() != digest:
        raise ValueError(f"Unexpected revision of {path}")
    return data.decode()

iox = read(Path(sys.argv[1]) / 'core/iox_query/src/memory_pool.rs',
           '9249f3360af874e13dd95cc67ce763474da49ba0f0702249f05f4a4cb8ba05aa')
s = read(Path(sys.argv[2]) / 'experiments/df-reservations/examples/paired.rs',
         '97e7ab21253d6fd0a68f5518f80eb008b977ca97fcf8d683aca7653a450a99cc')
part = ''.join(iox.splitlines(keepends=True)[117:247])
part = part.replace('impl MemoryPool for PerQueryMemoryPool {','''impl MemoryPool for PerQueryMemoryPool {
    fn name(&self) -> &str { "iox_slot" }''')
header = '''
// Extracted from influxdata/influxdb core/iox_query/src/memory_pool.rs,
// lines 118-247, dual MIT/Apache-2.0. Only the name method is inserted.
// DataFusion 55 also requires Display. Keep the upstream Result path.
use datafusion::execution::memory_pool::MemoryConsumer;
use std::{num::NonZeroUsize, sync::atomic::AtomicUsize};
mod exec {pub mod context { pub use datafusion::common::Result; }}
impl fmt::Display for PerQueryMemoryPool {
    fn fmt(&self, f:&mut fmt::Formatter<'_>)->fmt::Result {f.write_str("iox_slot")}
}
'''
s=s.replace("    inner: GreedyMemoryPool,", """    inner: Arc<dyn MemoryPool>,
    slots:[Arc<dyn MemoryPool>;2],
    floor:usize,""")
s=s.replace("impl Shared {","""impl Shared {
    fn check(&self,t:&Trace)->usize{
        let mut central=0;
        for (i,&live) in t.live.iter().enumerate(){
            if self.floor>0{assert_eq!(self.slots[i].reserved(),live);}
            central+=live.saturating_sub(self.floor);
        }
        assert_eq!(self.inner.reserved(),central);
        t.live.iter().sum()
    }""")
s=s.replace("s.inner.try_grow(r, n)", "s.slots[self.owner].try_grow(r,n)").replace("t.refused[self.owner] += 1;", "s.check(&t); t.refused[self.owner] += 1;")
s=s.replace("s.inner.grow(r, n);", "s.slots[self.owner].grow(r,n);")
s=s.replace("let total = self.reserved();","let total=s.check(&t);")
s=s.replace("self.shared.inner.", "self.shared.slots[self.owner].")
s=s.replace("assert_eq!(self.reserved(), t.live[0] + t.live[1]);", "self.shared.check(&t);")
s=s.replace("fn trial(mode: Mode, limit: usize,", "fn trial(mode: Mode, limit: usize, floor:usize,")
s=s.replace("""    let s = Arc::new(Shared {
        inner: GreedyMemoryPool::new(limit * MIB),""","""    let inner:Arc<dyn MemoryPool>=Arc::new(GreedyMemoryPool::new(limit*MIB - 2*floor));
    let slots:[Arc<dyn MemoryPool>;2]=std::array::from_fn(|i|->Arc<dyn MemoryPool>{
        if let Some(size)=NonZeroUsize::new(floor){
            let claim=MemoryConsumer::new(format!("slot_{i}")).register(&inner);
            Arc::new(PerQueryMemoryPool::new(claim,size))
        }else{inner.clone()}
    });
    let s = Arc::new(Shared { inner,slots,floor,""")
s=s.replace('"{mode:?},{limit},{peer}', '"{mode:?},{limit},{floor},{peer}')
s=s[:s.index('fn main()')] + header + part + '''
fn main(){
 println!("mode,mib,slot_bytes,peer,target,peer_result,target_result,held,peer_peak,target_peak,peak,overlap_peak,peer_refusals,target_refusals,final");
 for limit in [14,18,22] {
    let sizes:&[usize]=if limit==14{&[0,2,4,6]}else{&[0,4,7]};
    for &mib in sizes {
        for mode in [Mode::Serial,Mode::Held,Mode::Race] {
            trial(mode,limit,mib*MIB,false,true);
            if mode==Mode::Race {trial(mode,limit,mib*MIB,true,false);}
        }
    }
 }
 for slot in [7_307_263,7_307_264,7_307_265]{trial(Mode::Serial,18,slot,false,true);}
}
'''
Path('comparison.rs').write_text(s)
