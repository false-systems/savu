// SPDX-License-Identifier: Apache-2.0
//! Two independent DataFusion sessions with one shared logical pool.
use datafusion::{
    arrow::{
        array::{Array, Int64Array},
        datatypes::{DataType, Field, Schema},
        record_batch::RecordBatch,
    },
    common::{DataFusionError, Result},
    datasource::MemTable,
    execution::{
        disk_manager::{DiskManagerBuilder, DiskManagerMode},
        memory_pool::{GreedyMemoryPool, MemoryLimit, MemoryPool, MemoryReservation},
        runtime_env::RuntimeEnvBuilder,
    },
    physical_plan::{self, displayable},
    prelude::{SessionConfig, SessionContext},
};

use std::{
    sync::{Arc, Condvar, Mutex},
    thread,
    time::Duration,
};

const GROUPS: usize = 229_376;
const ROWS: usize = GROUPS * 8;
const BATCH: usize = 4096;
const MIB: usize = 1 << 20;
const WAIT: Duration = Duration::from_secs(120);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Solo,
    Serial,
    Held,
    Race,
}

#[derive(Default, Debug)]
struct Trace {
    live: [usize; 2],
    peak: [usize; 2],
    refused: [usize; 2],
    combined: usize,
    overlap: usize,
    held: usize,
    ready: usize,
    done: bool,
}
#[derive(Debug)]
struct Shared {
    inner: Arc<dyn MemoryPool>,
    slots:[Arc<dyn MemoryPool>;2],
    floor:usize,
    mode: Mode,
    trace: Mutex<Trace>,
    changed: Condvar,
}
impl Shared {
    fn check(&self,t:&Trace)->usize{
        let mut central=0;
        for (i,&live) in t.live.iter().enumerate(){
            if self.floor>0{assert_eq!(self.slots[i].reserved(),live);}
            central+=live.saturating_sub(self.floor);
        }
        assert_eq!(self.inner.reserved(),central);
        t.live.iter().sum()
    }
    // Advance only after both physical plans exist. This is separate from
    // the pool lock that protects successful growth and release callbacks.
    fn ready(&self) {
        if self.mode != Mode::Race {
            return;
        }
        let mut t = self.trace.lock().unwrap();
        t.ready += 1;
        self.changed.notify_all();
        let (t, _) = self
            .changed
            .wait_timeout_while(t, WAIT, |v| v.ready < 2)
            .unwrap();
        assert_eq!(t.ready, 2, "plan preparation timeout");
    }
}
#[derive(Debug)]
struct Pool {
    shared: Arc<Shared>,
    owner: usize,
}
impl Pool {
    fn account(&self, r: &MemoryReservation, n: usize, fallible: bool) -> Result<()> {
        let s = &self.shared;
        let mut t = s.trace.lock().unwrap();
        if fallible {
            if let Err(e) = s.slots[self.owner].try_grow(r,n) {
                s.check(&t); t.refused[self.owner] += 1;
                return Err(e);
            }
        } else {
            s.slots[self.owner].grow(r,n);
        }
        let i = self.owner;
        t.live[i] += n;
        t.peak[i] = t.peak[i].max(t.live[i]);
        let total=s.check(&t);
        assert_eq!(total, t.live[0] + t.live[1]);
        t.combined = t.combined.max(total);
        if t.live[0] > 0 && t.live[1] > 0 {
            t.overlap = t.overlap.max(total);
        }
        if s.mode == Mode::Held && i == 0 && t.held == 0 && t.live[0] >= 7 * MIB {
            t.held = t.live[0];
            s.changed.notify_all();
            // The grant is already charged. Waiting releases the mutex so the
            // other session can use the same pool on its own OS thread.
            let (t, _) = s.changed.wait_timeout_while(t, WAIT, |v| !v.done).unwrap();
            assert!(t.done, "target timeout");
        }
        Ok(())
    }
}
impl MemoryPool for Pool {
    fn memory_limit(&self) -> MemoryLimit {
        self.shared.slots[self.owner].memory_limit()
    }
    fn reserved(&self) -> usize {
        self.shared.slots[self.owner].reserved()
    }
    fn shrink(&self, r: &MemoryReservation, n: usize) {
        let mut t = self.shared.trace.lock().unwrap();
        self.shared.slots[self.owner].shrink(r, n);
        t.live[self.owner] -= n;
        self.shared.check(&t);
    }
    fn grow(&self, r: &MemoryReservation, n: usize) {
        self.account(r, n, false).unwrap();
    }
    fn try_grow(&self, r: &MemoryReservation, n: usize) -> Result<()> {
        self.account(r, n, true)
    }
}
async fn execute(pool: Arc<Pool>, duplicate_last: bool) -> Result<Vec<RecordBatch>> {
    let runtime = RuntimeEnvBuilder::new()
        .with_memory_pool(pool.clone())
        .with_disk_manager_builder(
            DiskManagerBuilder::default().with_mode(DiskManagerMode::Disabled),
        )
        .build_arc()?;
    let ctx = SessionContext::new_with_config_rt(
        SessionConfig::new()
            .with_target_partitions(1)
            .with_batch_size(ROWS),
        runtime,
    );
    let schema = Arc::new(Schema::new(vec![Field::new("key", DataType::Int64, false)]));
    let mut batches = Vec::new();
    for start in (0..ROWS).step_by(BATCH) {
        let mut keys: Vec<i64> = (start..start + BATCH).map(|i| (i / 8) as i64).collect();
        if start + BATCH == ROWS {
            keys[BATCH - 8..].fill(0);
            keys[BATCH - 1 - usize::from(duplicate_last)] = (GROUPS - 1) as i64;
        }
        batches.push(RecordBatch::try_new(
            schema.clone(),
            vec![Arc::new(Int64Array::from(keys))],
        )?);
    }
    ctx.register_table("t", Arc::new(MemTable::try_new(schema, vec![batches])?))?;
    let plan = ctx
        .sql("SELECT key, COUNT(*) AS n FROM t GROUP BY key")
        .await?
        .create_physical_plan()
        .await?;
    let tree = displayable(plan.as_ref()).indent(false).to_string();
    assert_eq!(
        tree.matches("AggregateExec: mode=Single,").count(),
        1,
        "{tree}"
    );
    pool.shared.ready();
    physical_plan::collect(plan, ctx.task_ctx()).await
}
fn query(s: &Arc<Shared>, owner: usize, duplicate: bool) -> &'static str {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let pool = Arc::new(Pool {
        shared: s.clone(),
        owner,
    });
    let result = rt.block_on(execute(pool, duplicate));
    let refused = {
        let t = s.trace.lock().unwrap();
        assert_eq!(t.live[owner], 0, "outstanding query grant");
        t.refused[owner]
    };
    let output = match result {
        Ok(batches) => batches,
        Err(e) => {
            assert!(
                refused > 0 && matches!(e.find_root(), DataFusionError::ResourcesExhausted(_)),
                "{e}"
            );
            return "refused";
        }
    };
    assert_eq!(refused, 0);
    let mut seen = vec![false; GROUPS];
    for batch in &output {
        let column = |i| {
            batch
                .column(i)
                .as_any()
                .downcast_ref::<Int64Array>()
                .unwrap()
        };
        assert_eq!(column(0).null_count(), 0);
        assert_eq!(column(1).null_count(), 0);
        for (&key, &count) in column(0).values().iter().zip(column(1).values()) {
            let k = key as usize;
            assert!(!std::mem::replace(&mut seen[k], true));
            assert_eq!(
                count,
                if k == 0 {
                    15
                } else if k == GROUPS - 1 {
                    1
                } else {
                    8
                }
            );
        }
    }
    assert!(seen.into_iter().all(|v| v));
    let first = output[0]
        .column(0)
        .as_any()
        .downcast_ref::<Int64Array>()
        .unwrap();
    assert!(first.len() > 1);
    let capacity = first.values().inner().capacity();
    let slice = first.slice(0, 1);
    let value = slice.value(0);
    assert_eq!(
        first.values().inner().as_ptr(),
        slice.values().inner().as_ptr()
    );
    drop(output);
    assert_eq!(slice.value(0), value);
    assert_eq!(slice.values().inner().capacity(), capacity);
    "ok"
}
fn trial(mode: Mode, limit: usize, floor:usize, peer_dup: bool, target_dup: bool) {
    let inner:Arc<dyn MemoryPool>=Arc::new(GreedyMemoryPool::new(limit*MIB - 2*floor));
    let slots:[Arc<dyn MemoryPool>;2]=std::array::from_fn(|i|->Arc<dyn MemoryPool>{
        if let Some(size)=NonZeroUsize::new(floor){
            let claim=MemoryConsumer::new(format!("slot_{i}")).register(&inner);
            Arc::new(PerQueryMemoryPool::new(claim,size))
        }else{inner.clone()}
    });
    let s = Arc::new(Shared { inner,slots,floor,
        mode,
        trace: Mutex::default(),
        changed: Condvar::new(),
    });
    let (a, b) = match mode {
        Mode::Solo => ("none", query(&s, 1, target_dup)),
        Mode::Serial => {
            let first = query(&s, 0, peer_dup);
            (first, query(&s, 1, target_dup))
        }
        Mode::Held | Mode::Race => thread::scope(|scope| {
            let peer = scope.spawn(|| query(&s, 0, peer_dup));
            if mode == Mode::Held {
                let (t, _) = s
                    .changed
                    .wait_timeout_while(s.trace.lock().unwrap(), WAIT, |v| v.held == 0)
                    .unwrap();
                assert!(t.held >= 7 * MIB, "peer failed to reach threshold");
            }
            let target = query(&s, 1, target_dup);
            {
                let mut t = s.trace.lock().unwrap();
                if mode == Mode::Held {
                    assert_eq!(t.live, [t.held, 0]);
                }
                t.done = true;
                s.changed.notify_all();
            }
            (peer.join().unwrap(), target)
        }),
    };
    let t = s.trace.lock().unwrap();
    assert_eq!(t.live, [0, 0]);
    assert_eq!(s.inner.reserved(), 0);
    assert!(t.combined <= limit * MIB);
    let order = |dup| if dup { "D" } else { "N" };
    let peer = if mode == Mode::Solo {
        "-"
    } else {
        order(peer_dup)
    };
    println!(
        "{mode:?},{limit},{floor},{peer},{},{a},{b},{},{},{},{},{},{},{},{}",
        order(target_dup),
        t.held,
        t.peak[0],
        t.peak[1],
        t.combined,
        t.overlap,
        t.refused[0],
        t.refused[1],
        s.inner.reserved()
    );
}


// Upstream PerQueryMemoryPool, lines 118-247 of memory_pool.rs,
// unmodified, see LICENSE-IOX.
use datafusion::execution::memory_pool::MemoryConsumer;
use std::{num::NonZeroUsize, sync::atomic::AtomicUsize};
mod exec {pub mod context { pub use datafusion::common::Result; }}
#[derive(Debug)]
pub struct PerQueryMemoryPool {
    /// The [`MemoryReservation`] for the central memory pool.
    /// This is used when the allocated memory exceeds the pre-reserved limit.
    central_reservation: Arc<std::sync::Mutex<MemoryReservation>>,

    /// The current allocated size for this query. If this value exceeds
    /// the `pre_reserved` value, the excess amount is allocated from the
    /// central memory pool.
    allocated: AtomicUsize,

    /// The pre-reserved size for this query in the [`PerQueryMemoryPool`].
    /// This is a fixed value and represents the initial memory allocation
    /// for each query.
    pre_reserved: NonZeroUsize,
}

impl PerQueryMemoryPool {
    pub fn new(reservation: MemoryReservation, pre_reserved: NonZeroUsize) -> Self {
        Self {
            central_reservation: Arc::new(std::sync::Mutex::new(reservation)),
            allocated: AtomicUsize::new(0),
            pre_reserved,
        }
    }

    /// Resize the central memory reservation to the currently allocated amount.
    ///
    /// It does not matter whether a thread attempts to grow or shrink the allocation;
    /// as long as the central memory reservation reflects the current memory requirement
    /// at a given point in time, the behavior is correct. This function can be a no-op
    /// if another thread has already updated the central memory reservation.
    fn sync_central_reservation(&self) {
        let mut reservation = self
            .central_reservation
            .lock()
            .expect("Acquired central reservation");

        // Load the allocated value again to avoid race condition
        let allocated_load = self.allocated.load(std::sync::atomic::Ordering::SeqCst);

        // Use `saturating_sub` to avoid underflow
        reservation.resize(allocated_load.saturating_sub(self.pre_reserved.into()));
    }

    /// Try to resize the central memory reservation to the currently allocated amount.
    ///
    /// It does not matter whether a thread attempts to grow or shrink the allocation;
    /// as long as the central memory reservation reflects the current memory requirement
    /// at a given point in time, the behavior is correct. This function can be a no-op
    /// if another thread has already updated the central memory reservation.
    ///
    /// # Errors
    /// An error may occur if the lock fails to be acquired, or if resizing the central memory pool
    /// fails. In either case, the central memory reservation is not updated. The caller of this
    /// function may need to revert the allocation in the per-query memory pool.
    fn try_sync_central_reservation(&self) -> crate::exec::context::Result<()> {
        if let Ok(mut reservation) = self.central_reservation.lock() {
            // Successfully acquire the lock for the "central memory pool"

            // Load the allocated value again to avoid race condition.
            let allocated_load = self.allocated.load(std::sync::atomic::Ordering::SeqCst);

            // Use `saturating_sub` to prevent underflow
            reservation.try_resize(allocated_load.saturating_sub(self.pre_reserved.into()))
        } else {
            // Lock acquisition may fail if another thread panicked while holding the mutex.
            // Since we are unable to allocate additional memory for this query, return an error.
            Err(datafusion::error::DataFusionError::ResourcesExhausted(
                String::from("Cannot allocate more memory for this query in PerQueryMemoryPool"),
            ))
        }
    }
}

impl MemoryPool for PerQueryMemoryPool {
    fn grow(&self, _reservation: &MemoryReservation, additional: usize) {
        let old = self
            .allocated
            .fetch_add(additional, std::sync::atomic::Ordering::SeqCst);
        let allocated = old + additional;

        if allocated > self.pre_reserved.into() {
            self.sync_central_reservation();
        }
    }

    fn shrink(&self, _reservation: &MemoryReservation, shrink: usize) {
        if shrink > self.allocated.load(std::sync::atomic::Ordering::SeqCst) {
            // Do not shrink to avoid underflowing
            return;
        }

        let old = self
            .allocated
            .fetch_sub(shrink, std::sync::atomic::Ordering::SeqCst);

        if old > self.pre_reserved.into() {
            self.sync_central_reservation();
        }
    }

    fn try_grow(
        &self,
        _reservation: &MemoryReservation,
        additional: usize,
    ) -> crate::exec::context::Result<()> {
        let old = self
            .allocated
            .fetch_add(additional, std::sync::atomic::Ordering::SeqCst);
        let allocated = old + additional;

        let pre_reserved = self.pre_reserved.into();

        if allocated <= pre_reserved {
            return Ok(());
        }

        self.try_sync_central_reservation().inspect_err(|_| {
            // Failed to sync the central memory pool reservation, so revert the
            // allocation in the per-query memory pool
            self.allocated
                .fetch_sub(additional, std::sync::atomic::Ordering::SeqCst);
        })
    }

    fn reserved(&self) -> usize {
        self.allocated.load(std::sync::atomic::Ordering::Relaxed)
    }
}
fn main(){
 println!("mode,mib,slot_bytes,peer,target,peer_result,target_result,held,peer_peak,target_peak,peak,overlap_peak,peer_refusals,target_refusals,final");
 if std::env::args().nth(1).as_deref()==Some("calibrate"){
    for dup in [false,true] {trial(Mode::Solo,64,0,false,dup);}
    return;
 }
 for limit in [14,18,22] {
    let sizes:&[usize]=if limit==14{&[0,2,4,6]}else{&[0,4,7]};
    for &mib in sizes {
        for mode in [Mode::Serial,Mode::Held,Mode::Race] {
            trial(mode,limit,mib*MIB,false,true);
            if mode==Mode::Race {trial(mode,limit,mib*MIB,true,false);}
        }
    }
 }
 for slot in [7_307_199,7_307_200,7_307_201,7_307_264]{trial(Mode::Serial,18,slot,false,true);}
}
