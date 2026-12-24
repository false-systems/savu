// SPDX-License-Identifier: Apache-2.0
//! Experimental two-query host. The waiting policy lives here, outside Savu.
//! Workload and result checks adapted from df-reservations/examples/paired.rs.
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
use savu::ledger::{Class, Consumer, Ledger, Op, Refusal};
use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::{
    sync::{Arc, Condvar, Mutex},
    thread,
    time::{Duration, Instant},
};

const GROUPS: usize = 229_376;
const ROWS: usize = GROUPS * 8;
const BATCH: usize = 4096;
const MIB: usize = 1 << 20;
const WAIT: Duration = Duration::from_secs(120);

// Previous single-query peaks. These are fixture-specific estimates.
const NEW: usize = 7_897_088;
const DUP: usize = 11_567_104;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Direct,
    Peak,
    Savu,
}
#[derive(Debug)]
struct Trace {
    live: [usize; 2],
    peak: [usize; 2],
    refused: [usize; 2],
    combined: usize,
    overlap: usize,
    ready: usize,
    released: bool,
    waits: [usize; 2],
    wait_us: [u128; 2],
    safety_waits: usize,
    ledger: Option<Ledger>,
}
#[derive(Debug)]
struct Shared {
    inner: GreedyMemoryPool,
    mode: Mode,
    claims: [usize; 2],
    limit: usize,
    trace: Mutex<Trace>,
    changed: Condvar,
}
impl Shared {
    fn ready(&self, i: usize) {
        let mut t = self.trace.lock().unwrap();
        t.ready += 1;
        self.changed.notify_all();
        let (mut t, _) = self
            .changed
            .wait_timeout_while(t, WAIT, |v| v.ready < 2)
            .unwrap();
        assert_eq!(t.ready, 2);
        if self.mode == Mode::Peak && i == 1 && NEW + DUP > self.limit && !t.released {
            let start = Instant::now();
            let (v, _) = self
                .changed
                .wait_timeout_while(t, WAIT, |v| !v.released)
                .unwrap();
            t = v;
            assert!(t.released);
            t.waits[i] += 1;
            t.wait_us[i] += start.elapsed().as_micros();
        }
    }
}
// A feasible completion order for this two-consumer fixture requires
// enough room for at least one consumer to reach its isolated peak.
// Each individual peak fits alone. Recheck on every growth and release.
fn can_finish(book: &Ledger, claims: [usize; 2]) -> bool {
    claims
        .into_iter()
        .enumerate()
        .any(|(i, peak)| peak as u64 - book.reservation_of(i as u64) <= book.room())
}
#[derive(Debug)]
struct Pool {
    shared: Arc<Shared>,
    owner: usize,
}
impl fmt::Display for Pool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.shared.inner.fmt(f)
    }
}
impl Pool {
    fn account(&self, r: &MemoryReservation, n: usize, fallible: bool) -> Result<()> {
        let s = &self.shared;
        let i = self.owner;
        let mut t = s.trace.lock().unwrap();
        assert!(t.live[i] + n <= s.claims[i], "isolated estimate exceeded");
        if s.mode == Mode::Savu {
            let started = Instant::now();
            let mut slept = false;
            loop {
                let mut next = t.ledger.as_ref().unwrap().clone();
                match next.step(&Op::Reserve {
                    consumer: i as u64,
                    bytes: n as u64,
                }) {
                    Ok(()) if can_finish(&next, s.claims) => {
                        t.ledger = Some(next);
                        break;
                    }
                    Ok(()) => {
                        t.safety_waits += 1;
                    }
                    Err(Refusal::OverCapacity) => {}
                    Err(e) => panic!("{e}"),
                }
                let remaining = WAIT.checked_sub(started.elapsed()).expect("wait deadline");
                t.waits[i] += 1;
                slept = true;
                let (v, status) = s.changed.wait_timeout(t, remaining).unwrap();
                assert!(!status.timed_out(), "wait deadline");
                t = v;
            }
            if slept {
                t.wait_us[i] += started.elapsed().as_micros();
            }
        }
        if fallible {
            if let Err(e) = s.inner.try_grow(r, n) {
                assert_eq!(s.mode, Mode::Direct, "unexpected post-admission refusal");
                t.refused[i] += 1;
                return Err(e);
            }
        } else {
            s.inner.grow(r, n);
        }
        t.live[i] += n;
        t.peak[i] = t.peak[i].max(t.live[i]);
        let total = self.reserved();
        assert_eq!(total, t.live[0] + t.live[1]);
        if let Some(book) = &t.ledger {
            assert_eq!(book.reserved() as usize, total);
        }
        t.combined = t.combined.max(total);
        if t.live[0] > 0 && t.live[1] > 0 {
            t.overlap = t.overlap.max(total);
        }
        Ok(())
    }
}
impl MemoryPool for Pool {
    fn name(&self) -> &str {
        "paired"
    }
    fn memory_limit(&self) -> MemoryLimit {
        self.shared.inner.memory_limit()
    }
    fn reserved(&self) -> usize {
        self.shared.inner.reserved()
    }
    fn shrink(&self, r: &MemoryReservation, n: usize) {
        let mut t = self.shared.trace.lock().unwrap();
        self.shared.inner.shrink(r, n);
        t.live[self.owner] -= n;
        if let Some(book) = &mut t.ledger {
            book.step(&Op::Release {
                consumer: self.owner as u64,
                bytes: n as u64,
            })
            .unwrap();
            assert_eq!(book.reserved() as usize, self.reserved());
            self.shared.changed.notify_all();
        }
        assert_eq!(self.reserved(), t.live[0] + t.live[1]);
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
    pool.shared.ready(pool.owner);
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

fn current() -> u64 {
    std::fs::read_to_string("/sys/fs/cgroup/memory.current")
        .unwrap()
        .trim()
        .parse()
        .unwrap()
}
fn trial(mode: Mode, mib: usize, rep: usize) {
    let limit = mib * MIB;
    let reversed = rep.is_multiple_of(2);
    let claims = if reversed { [DUP, NEW] } else { [NEW, DUP] };
    assert!(limit >= DUP);
    let ledger = (mode == Mode::Savu).then(|| {
        Ledger::fresh(
            limit as u64,
            (0..2)
                .map(|id| Consumer {
                    id,
                    kind: Class::Elastic,
                    reservation: 0,
                    priority: 0,
                    floor: 0,
                })
                .collect(),
        )
        .unwrap()
    });
    let s = Arc::new(Shared {
        inner: GreedyMemoryPool::new(limit),
        mode,
        limit,
        claims,
        trace: Mutex::new(Trace {
            live: [0; 2],
            peak: [0; 2],
            refused: [0; 2],
            combined: 0,
            overlap: 0,
            ready: 0,
            released: false,
            waits: [0; 2],
            wait_us: [0; 2],
            safety_waits: 0,
            ledger,
        }),
        changed: Condvar::new(),
    });
    let before = current();
    let done = AtomicBool::new(false);
    let (a, b, us, sample, samples) = thread::scope(|scope| {
        let sampler = scope.spawn(|| {
            let mut high = before;
            let sampling = Instant::now();
            let mut count = 0;
            while !done.load(Ordering::Acquire) && sampling.elapsed() < WAIT * 3 {
                high = high.max(current());
                count += 1;
                thread::sleep(Duration::from_millis(10));
            }
            (high, count)
        });
        let started = Instant::now();
        let peer = scope.spawn(|| {
            let out = query(&s, 0, reversed);
            s.trace.lock().unwrap().released = true;
            s.changed.notify_all();
            out
        });
        let b = query(&s, 1, !reversed);
        let a = peer.join().unwrap();
        let us = started.elapsed().as_micros();
        done.store(true, Ordering::Release);
        let (high, count) = sampler.join().unwrap();
        (a, b, us, high, count)
    });
    let t = s.trace.lock().unwrap();
    assert_eq!(t.live, [0, 0]);
    assert_eq!(s.inner.reserved(), 0);
    assert!(t.combined <= limit);
    if let Some(book) = &t.ledger {
        assert_eq!(book.total(), 0);
    }
    for (i, result) in [a, b].iter().enumerate() {
        if *result == "ok" {
            assert_eq!(t.peak[i], claims[i]);
        }
    }
    let order = if reversed { "DN" } else { "ND" };
    println!(
        "{mode:?},{mib},{rep},{order},{a},{b},{},{},{},{},{},{},{},{},{},{},{},{us},{before},{sample},{samples},{},{}",
        t.peak[0],
        t.peak[1],
        t.combined,
        t.overlap,
        t.refused[0],
        t.refused[1],
        t.waits[0],
        t.waits[1],
        t.wait_us[0],
        t.wait_us[1],
        t.safety_waits,
        current(),
        s.inner.reserved()
    );
}
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args == ["probe"] {
        let guard = savu::PressureGuard::new(MIB as u64, Duration::from_secs(2)).unwrap();
        match guard.try_reserve(1) {
            Ok(permit) => {
                drop(permit);
                assert_eq!(guard.pending().unwrap(), 0);
                println!("granted");
            }
            Err(savu::PressureError::Unavailable(
                savu::cgroup::KernelUnavailable::IncompleteHierarchy { reason },
            )) => println!("incomplete hierarchy: {reason}"),
            Err(e) => panic!("{e}"),
        }
        return;
    }
    assert_eq!(args.len(), 3);
    let mode = match args[0].as_str() {
        "direct" => Mode::Direct,
        "peak" => Mode::Peak,
        "savu" => Mode::Savu,
        _ => panic!(),
    };
    let mib = args[1].parse().unwrap();
    let rep = args[2].parse().unwrap();
    assert!([14, 18, 22].contains(&mib) && (1..=6).contains(&rep));
    println!(
        "mode,mib,rep,order,a,b,peak_a,peak_b,combined,overlap,refused_a,refused_b,waits_a,waits_b,wait_us_a,wait_us_b,safety_waits,elapsed_us,before,sampled_peak,samples,after,final"
    );
    trial(mode, mib, rep);
}
