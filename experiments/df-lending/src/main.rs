// SPDX-License-Identifier: Apache-2.0
//! Bounded host experiment. Budgets are in bytes.
#[cfg(test)]
mod adapter;
#[rustfmt::skip]
#[allow(dead_code,unused_mut,unused_imports,clippy::all)]
#[path="../../../docs/evidence/iox-pool/src/main.rs"]
mod iox;
// IOx names this result type via the crate root.
mod exec {
    pub mod context {
        pub use datafusion::common::Result;
    }
}
mod recall;
use datafusion::{
    arrow::{
        array::{Array, Int64Array},
        record_batch::RecordBatch,
    },
    common::DataFusionError,
    execution::{
        disk_manager::{DiskManagerBuilder, DiskManagerMode},
        memory_pool::{GreedyMemoryPool, MemoryConsumer, MemoryPool, MemoryReservation},
        runtime_env::RuntimeEnvBuilder,
    },
    prelude::{SessionConfig, SessionContext},
};
use savu::ledger::{Class, Consumer, Ledger, Op};
use std::{
    num::NonZeroUsize,
    sync::{Arc, mpsc},
    thread,
    time::{Duration, Instant},
};

const M: usize = 1 << 20;
const CAP: usize = 128 * M;
const FLOOR: usize = 32 * M;
const START: usize = 4 * M;
const LARGE: usize = 110 * M;
const DEADLINE: Duration = Duration::from_millis(250);
type Pool = Arc<dyn MemoryPool>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Policy {
    Direct,
    Iox,
    Queue,
    Savu,
}
const POLICIES: [Policy; 4] = [Policy::Direct, Policy::Iox, Policy::Queue, Policy::Savu];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Case {
    Fits,
    Exact,
    Nonreturnable,
    Partial,
    Late,
    Cancel,
    Extra,
    Under10,
    Under25,
    Under50,
    Under100,
    UnderWeak,
    Pressure,
    PressurePaid,
}
const CASES: [Case; 14] = [
    Case::Fits,
    Case::Exact,
    Case::Nonreturnable,
    Case::Partial,
    Case::Late,
    Case::Cancel,
    Case::Extra,
    Case::Under10,
    Case::Under25,
    Case::Under50,
    Case::Under100,
    Case::UnderWeak,
    Case::Pressure,
    Case::PressurePaid,
];
impl Case {
    fn other(self) -> usize {
        if matches!(self, Self::Pressure | Self::PressurePaid) {
            8 * M
        } else {
            0
        }
    }
    fn demand(self) -> usize {
        if self == Self::Fits { 88 * M } else { LARGE }
    }
    fn promised(self) -> usize {
        match self {
            Self::Nonreturnable | Self::UnderWeak => 0,
            Self::PressurePaid => 22 * M,
            _ => 14 * M,
        }
    }
    fn forecast(self) -> usize {
        let percent = match self {
            Self::Under10 => 90,
            Self::Under25 | Self::UnderWeak => 75,
            Self::Under50 => 50,
            Self::Under100 => 0,
            _ => 100,
        };
        self.demand() * percent / 100
    }
}
fn pools(policy: Policy, budget: usize) -> (Pool, Pool, Pool) {
    let central: Pool = Arc::new(GreedyMemoryPool::new(if policy == Policy::Iox {
        budget - 2 * FLOOR
    } else {
        budget
    }));
    let slot = |name| -> Pool {
        if policy == Policy::Iox {
            Arc::new(iox::PerQueryMemoryPool::new(
                MemoryConsumer::new(name).register(&central),
                NonZeroUsize::new(FLOOR).unwrap(),
            ))
        } else {
            central.clone()
        }
    };
    (slot("a"), slot("b"), central)
}
fn grow(r: &MemoryReservation, n: usize) -> bool {
    match r.try_grow(n) {
        Ok(()) => true,
        Err(DataFusionError::ResourcesExhausted(_)) => false,
        Err(e) => panic!("unexpected reservation error: {e}"),
    }
}
fn ledger(budget: usize) -> Ledger {
    Ledger::fresh(
        budget as u64,
        vec![
            Consumer {
                id: 1,
                kind: Class::Protected,
                reservation: 0,
                priority: 1,
                floor: FLOOR as u64,
            },
            Consumer {
                id: 2,
                kind: Class::Elastic,
                reservation: 0,
                priority: 0,
                floor: 0,
            },
        ],
    )
    .unwrap()
}
fn reserve(l: &mut Ledger, consumer: u64, bytes: usize) {
    l.step(&Op::Reserve {
        consumer,
        bytes: bytes as u64,
    })
    .unwrap();
}
fn release(l: &mut Ledger, consumer: u64, bytes: usize) {
    l.step(&Op::Release {
        consumer,
        bytes: bytes as u64,
    })
    .unwrap();
}
// Parent grants are host envelopes. SQL runs in a bounded child pool.
// The host sizes are experimental inputs, not measured query requirements.
fn sql(large: bool, budget: usize) {
    let rows = if large { 262_144 } else { 8_192 };
    let groups = if large { 32_768 } else { 256 };
    let cap = Arc::new(GreedyMemoryPool::new(budget));
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    rt.block_on(async {
        let env = RuntimeEnvBuilder::new()
            .with_memory_pool(cap.clone())
            .with_disk_manager_builder(
                DiskManagerBuilder::default().with_mode(DiskManagerMode::Disabled),
            )
            .build_arc()
            .unwrap();
        let ctx =
            SessionContext::new_with_config_rt(SessionConfig::new().with_target_partitions(1), env);
        let keys = Int64Array::from_iter_values((0..rows).map(|i| (i % groups) as i64));
        let input = RecordBatch::try_from_iter([("k", Arc::new(keys) as Arc<dyn Array>)]).unwrap();
        ctx.register_batch("data", input).unwrap();
        let output = ctx
            .sql("SELECT k, count(*) FROM data GROUP BY k")
            .await
            .unwrap()
            .collect()
            .await
            .unwrap();
        let mut seen = vec![false; groups];
        for batch in output {
            let col = |n| {
                batch
                    .column(n)
                    .as_any()
                    .downcast_ref::<Int64Array>()
                    .unwrap()
            };
            assert_eq!(col(0).null_count() + col(1).null_count(), 0);
            for (&key, &count) in col(0).values().iter().zip(col(1).values()) {
                assert!(!std::mem::replace(&mut seen[key as usize], true));
                assert_eq!(count, (rows / groups) as i64);
            }
        }
        assert!(seen.into_iter().all(|x| x));
    });
    assert_eq!(cap.reserved(), 0);
}

struct Reply {
    returned: usize,
    remaining: usize,
}
struct Outcome {
    a: &'static str,
    b: &'static str,
    deferred: bool,
    rollback: usize,
    cut: usize,
    returned: usize,
    admission_us: u128,
    elapsed_us: u128,
    peak: usize,
    ack_us: u128,
    released: usize,
    wait_b_us: u128,
}
fn trial(p: Policy, c: Case) -> Outcome {
    let budget = CAP - c.other();
    let (a_pool, b_pool, central) = pools(p, budget);
    let begun = Instant::now();
    let a = MemoryConsumer::new("protected").register(&a_pool);
    let b = MemoryConsumer::new("borrower").register(&b_pool);
    let extra = MemoryConsumer::new("competing").register(&central);
    assert!(grow(&a, START));
    let mut book = ledger(budget);
    reserve(&mut book, 1, START);
    let demand = c.demand();
    let mut deferred = p == Policy::Queue && c.forecast() + FLOOR > budget;
    let mut denied = false;
    let mut rollback = 0;
    let mut peak = c.other() + START;
    // Even a zero estimate must pass the second check before real growth.
    if !deferred {
        for target in [c.forecast(), demand] {
            let delta = target - b.size();
            if delta == 0 {
                continue;
            }
            if p == Policy::Savu
                && !recall::lend(CAP, c.other(), FLOOR, target, c.promised().min(target))
            {
                deferred = true;
            } else if !grow(&b, delta) {
                denied = true;
            } else {
                if p == Policy::Savu {
                    reserve(&mut book, 2, delta);
                }
                peak = peak.max(c.other() + START + b.size());
                continue;
            }
            rollback = b.size();
            b.free();
            if p == Policy::Savu {
                release(&mut book, 2, rollback);
            }
            break;
        }
    }
    let initial = b.size();
    let mut cut = 0;
    if p == Policy::Savu {
        // Compute the proposed ledger cut on a copy. Nothing has been
        // returned yet. Do not spend a tentative cut on the live account.
        let mut preview = book.clone();
        reserve(&mut preview, 1, FLOOR - START);
        cut = initial - preview.reservation_of(2) as usize;
        assert_eq!(
            cut as u128,
            recall::required(CAP, c.other(), FLOOR, initial)
        );
    }
    let cancel = c == Case::Cancel && !denied;
    let (ready_tx, ready_rx) = mpsc::sync_channel(0);
    let (ask_tx, ask_rx) = mpsc::channel();
    let (ack_tx, ack_rx) = mpsc::channel();
    let (go_tx, go_rx) = mpsc::channel();
    let (a_result, b_result, returned, admission_us, ack_us, released, wait_b_us) =
        thread::scope(|scope| {
            let worker = scope.spawn(move || {
                // Materialise real disposable host scratch and retain the rest of
                // the grant for SQL. The worker alone owns and returns these bytes.
                let mut scratch: Vec<_> = (0..initial.min(32 * M) / M)
                    .map(|i| vec![i as u8 + 1; M])
                    .collect();
                std::hint::black_box(&scratch);
                ready_tx.send(()).unwrap();
                let requested: usize = ask_rx.recv_timeout(Duration::from_secs(30)).unwrap();
                let returned = if cancel {
                    initial
                } else if requested > 0 {
                    match c {
                        Case::Partial => requested - M,
                        Case::Late => {
                            thread::sleep(DEADLINE + Duration::from_millis(50));
                            requested
                        }
                        _ => requested,
                    }
                } else {
                    0
                };
                if cancel {
                    scratch.clear();
                } else {
                    scratch.truncate(scratch.len() - returned / M);
                }
                b.shrink(returned);
                ack_tx
                    .send(Reply {
                        returned,
                        remaining: b.size(),
                    })
                    .unwrap();
                go_rx.recv_timeout(Duration::from_secs(30)).unwrap();
                if denied {
                    return ("refused", 0);
                }
                if cancel {
                    return ("cancelled", 0);
                }
                let wait_b_us = if deferred {
                    begun.elapsed().as_micros()
                } else {
                    0
                };
                if deferred {
                    assert!(grow(&b, demand));
                    scratch = (0..32).map(|i| vec![i + 1; M]).collect();
                }
                sql(true, b.size() - scratch.len() * M);
                std::hint::black_box(&scratch);
                drop(scratch);
                drop(b);
                ("ok", wait_b_us)
            });
            ready_rx.recv().unwrap();
            let start = Instant::now();
            ask_tx.send(cut).unwrap();
            let reply = ack_rx.recv_timeout(Duration::from_secs(5)).unwrap();
            let ack_time = start.elapsed();
            let ack_us = ack_time.as_micros();
            let mut status = "timeout";
            let returned = reply.returned;
            {
                assert_eq!(reply.remaining + returned, initial);
                if p == Policy::Savu {
                    release(&mut book, 2, returned);
                    assert_eq!(book.reserved() as usize, central.reserved());
                }
                if c == Case::Extra {
                    assert!(grow(&extra, M));
                }
                peak = peak.max(c.other() + START + reply.remaining + extra.size());
                let room = recall::fits(CAP, c.other() + extra.size(), FLOOR, initial, returned);
                if start.elapsed() <= DEADLINE {
                    status = if p == Policy::Savu && !room {
                        "short"
                    } else if grow(&a, FLOOR - START) {
                        assert!(room);
                        if p == Policy::Savu {
                            reserve(&mut book, 1, FLOOR - START);
                            assert_eq!(book.reservation_of(2) as usize, reply.remaining);
                            assert_eq!(book.reserved() as usize + extra.size(), central.reserved());
                        }
                        peak = peak.max(c.other() + FLOOR + reply.remaining + extra.size());
                        "ok"
                    } else {
                        "refused"
                    };
                }
            }
            let decision = start.elapsed();
            let admission_us = decision.as_micros();
            if decision > DEADLINE {
                status = "timeout";
            }
            // A late return goes through normal cleanup but cannot pay the promise.
            let credited = if ack_time <= DEADLINE { returned } else { 0 };
            if !deferred {
                go_tx.send(()).unwrap();
            }
            if status == "ok" {
                sql(false, FLOOR);
            }
            let live_a = a.size();
            drop(a);
            drop(extra);
            if p == Policy::Savu {
                release(&mut book, 1, live_a);
            }
            if deferred {
                if !cancel {
                    peak = peak.max(c.other() + demand);
                }
                if p == Policy::Savu && !cancel {
                    reserve(&mut book, 2, demand);
                }
                go_tx.send(()).unwrap();
            }
            let (result, wait) = worker.join().unwrap();
            (
                status,
                result,
                credited,
                admission_us,
                ack_us,
                returned,
                wait,
            )
        });
    assert_eq!(
        central.reserved() + a_pool.reserved() + b_pool.reserved(),
        0
    );
    if p == Policy::Savu {
        let held = book.reservation_of(2);
        release(&mut book, 2, held as usize);
        assert_eq!(book.total(), 0);
    }
    assert!(peak <= CAP);
    Outcome {
        a: a_result,
        b: b_result,
        deferred,
        rollback,
        cut,
        returned,
        admission_us,
        elapsed_us: begun.elapsed().as_micros(),
        peak,
        ack_us,
        released,
        wait_b_us,
    }
}

fn current() -> u64 {
    std::fs::read_to_string("/sys/fs/cgroup/memory.current")
        .unwrap()
        .trim()
        .parse()
        .unwrap()
}

fn main() {
    let cycle: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    assert!((1..=3).contains(&cycle));
    println!(
        "cycle,case,round,policy,other,estimate,demand,promised,cut,credited,rolled_back,deferred,a,b,released,ack_us,admission_us,queue_b_us,pair_us,peak,final,before,after,background_writes"
    );
    for (i, c) in CASES.into_iter().enumerate() {
        use std::sync::atomic::{AtomicBool, Ordering};
        let done = Arc::new(AtomicBool::new(false));
        // A bounded producer rewrites an eight-MiB ring across the four
        // policies. The host deducts the ring once from the pair's budget.
        let (ready, rx) = mpsc::channel();
        let stop = done.clone();
        let background = thread::spawn(move || {
            let mut ring = vec![1u8; c.other()];
            std::hint::black_box(&ring);
            ready.send(()).unwrap();
            let mut count = 0u64;
            while !ring.is_empty() && !stop.load(Ordering::Acquire) {
                let j = (count as usize % 8) * M;
                ring[j..j + M].fill(count as u8);
                std::hint::black_box(&ring);
                count += 1;
                thread::sleep(Duration::from_millis(2));
            }
            count
        });
        rx.recv().unwrap();
        let mut rows = Vec::new();
        let rounds = if c.other() > 0 { 4 } else { 1 };
        for round in 1..=rounds {
            for j in 0..4 {
                let p = POLICIES[(j + i + cycle + round - 2) % 4];
                let before = current();
                let o = trial(p, c);
                let after = current();
                rows.push(format!(
                "{cycle},{c:?},{round},{p:?},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},0,{before},{after}",
                c.other(),
                c.forecast(),
                c.demand(),
                c.promised(),
                o.cut,
                o.returned,
                o.rollback,
                o.deferred,
                o.a,
                o.b,
                o.released,
                o.ack_us,
                o.admission_us,
                o.wait_b_us,
                o.elapsed_us,
                o.peak
            ));
            }
        }
        done.store(true, Ordering::Release);
        let writes = background.join().unwrap();
        for row in rows {
            println!("{row},{writes}");
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn repayment_and_failure_controls() {
        for (c, a, b, defer) in [
            (Case::Exact, "ok", "ok", false),
            (Case::Nonreturnable, "ok", "ok", true),
            (Case::Partial, "short", "ok", false),
            (Case::Extra, "short", "ok", false),
            (Case::UnderWeak, "ok", "ok", true),
            (Case::Cancel, "ok", "cancelled", false),
        ] {
            let out = trial(Policy::Savu, c);
            assert_eq!((out.a, out.b, out.deferred), (a, b, defer), "{c:?}");
            if c == Case::UnderWeak {
                assert_eq!(out.rollback, LARGE * 75 / 100);
            }
        }
    }
    #[test]
    fn no_credit_after_deadline() {
        let out = trial(Policy::Savu, Case::Late);
        assert_eq!((out.a, out.returned), ("timeout", 0));
    }
}
