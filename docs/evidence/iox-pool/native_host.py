"""Generate a host for the exact fork compiled by the IOx workspace."""
from pathlib import Path
import hashlib
import sys
iox = (Path(sys.argv[1]) / 'core/iox_query/src/memory_pool.rs').read_bytes()
assert hashlib.sha256(iox).hexdigest() == "9249f3360af874e13dd95cc67ce763474da49ba0f0702249f05f4a4cb8ba05aa"
s = Path("comparison.rs").read_text()
s = s[:s.index("impl fmt::Display for Pool")] + s[s.index("impl Pool {"):]
s = s.replace("use std::fmt;", "")
s = s.replace('    fn name(&self) -> &str {\n        "paired"\n    }\n','')
impl = "".join(iox.decode().splitlines(keepends=True)[117:247])
s = s[:s.index("// Extracted from")] + """
// Upstream PerQueryMemoryPool, lines 118-247 of memory_pool.rs,
// unmodified, see LICENSE-IOX.
use datafusion::execution::memory_pool::MemoryConsumer;
use std::{num::NonZeroUsize, sync::atomic::AtomicUsize};
mod exec {pub mod context { pub use datafusion::common::Result; }}
""" + impl + s[s.index("fn main(){"):]
s=s.replace(" for limit in [14,18,22]", """ if std::env::args().nth(1).as_deref()==Some("calibrate"){
    for dup in [false,true] {trial(Mode::Solo,64,0,false,dup);}
    return;
 }
 for limit in [14,18,22]""")
Path("fork.rs").write_text(s)
# Recenter after measuring the pinned fork's isolated D peak.
s = s.replace("[7_307_263,7_307_264,7_307_265]", "[7_307_199,7_307_200,7_307_201,7_307_264]")
Path("fork.rs").write_text(s)
