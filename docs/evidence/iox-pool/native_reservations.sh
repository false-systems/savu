#!/bin/sh
set -eu
d=$1/debug/deps
cat > reserve.rs <<'RS'
use std::{sync::{Arc,atomic::AtomicUsize},num::NonZeroUsize};
use datafusion_common::DataFusionError;
use datafusion_execution::memory_pool::{MemoryPool,MemoryReservation,MemoryConsumer,GreedyMemoryPool};
mod datafusion{pub mod error{pub use datafusion_common::DataFusionError;}}
mod exec{pub mod context{pub use datafusion_common::Result;}}
const MIB:usize=1<<20;
RS
sed -n '118,247p' "$2/core/iox_query/src/memory_pool.rs" >> reserve.rs
cat >> reserve.rs <<'RS'
fn main(){
    println!("slot,request,available,granted,central");
    let request=11_567_104;
    for slot in [7_307_263usize,7_307_264,7_307_265,7*MIB]{
        let central:Arc<dyn MemoryPool>=Arc::new(GreedyMemoryPool::new(18*MIB-2*slot));
        let pool=|id| -> Arc<dyn MemoryPool>{Arc::new(PerQueryMemoryPool::new(
             MemoryConsumer::new(format!("q{id}")).register(&central), NonZeroUsize::new(slot).unwrap()
        ))};
        let _idle=pool(0);
        let q=pool(1);
        let mut r= MemoryConsumer::new("active").register(&q);
        r.try_grow(7_897_088).unwrap();
        let success=match r.try_grow(request-r.size()) {
            Ok(())=>true,Err(DataFusionError::ResourcesExhausted(_))=>false,Err(e)=>panic!("{e}"),
        };
        println!("{slot},{request},{},{success},{}",18*MIB-slot,central.reserved());
        assert_eq!(success,request<=18*MIB-slot);
        assert_eq!(q.reserved(),if success{request}else{7_897_088});
        assert_eq!(central.reserved(),q.reserved()-slot);
        drop(r);
        assert_eq!(central.reserved(),0);
    }
}
RS
set -- "$d"/libdatafusion_common-*.rlib "$d"/libdatafusion_execution-*.rlib
test "$#" = 2
rustc +1.98.1 --edition 2024 --cfg tokio_unstable -L dependency="$d" --extern datafusion_common="$1" --extern datafusion_execution="$2" -Cstrip=symbols -o reserve reserve.rs
./reserve
