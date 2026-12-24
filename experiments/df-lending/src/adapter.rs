// Tests in this module can exercise the original private callbacks without
// touching /sys/fs/cgroup or running the archived sampler.
#![allow(dead_code, clippy::all)]
include!(concat!(env!("OUT_DIR"), "/adapter.rs"));
use datafusion::execution::memory_pool::MemoryConsumer;

fn shared() -> Arc<Shared> {
    let limit = 14 * MIB;
    let claims = [DUP, NEW];
    let ledger = Ledger::fresh(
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
    .unwrap();
    Arc::new(Shared {
        inner: GreedyMemoryPool::new(limit),
        mode: Mode::Savu,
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
            ledger: Some(ledger),
        }),
        changed: Condvar::new(),
    })
}
#[test]
fn unsafe_growth_waits_then_wakes() {
    let s = shared();
    let owner = |i| {
        let p: Arc<dyn MemoryPool> = Arc::new(Pool {
            shared: s.clone(),
            owner: i,
        });
        MemoryConsumer::new("probe").register(&p)
    };
    let a = owner(0);
    let b = owner(1);
    a.try_grow(7 * MIB).unwrap();
    thread::scope(|scope| {
        let next = scope.spawn(|| b.try_grow(4 * MIB));
        let end = Instant::now() + Duration::from_secs(5);
        // Observe entry to the condition wait under the callback's own lock.
        while s.trace.lock().unwrap().safety_waits == 0
            && Instant::now() < end
            && !next.is_finished()
        {
            thread::yield_now();
        }
        let blocked = s.trace.lock().unwrap().live;
        drop(a);
        next.join().unwrap().unwrap();
        assert_eq!(blocked, [7 * MIB, 0]);
    });
    let t = s.trace.lock().unwrap();
    assert!(t.safety_waits > 0);
    assert_eq!(t.live, [0, 4 * MIB]);
    drop(t);
    drop(b);
    assert_eq!(s.inner.reserved(), 0);
    assert_eq!(s.trace.lock().unwrap().ledger.as_ref().unwrap().total(), 0);
}
#[test]
fn paired_sql_returns_both_grants() {
    let s = shared();
    thread::scope(|scope| {
        let a = scope.spawn(|| query(&s, 0, true));
        assert_eq!(query(&s, 1, false), "ok");
        assert_eq!(a.join().unwrap(), "ok");
    });
    let t = s.trace.lock().unwrap();
    assert_eq!(t.peak, s.claims);
    assert_eq!(t.refused, [0, 0]);
    assert_eq!(t.live, [0, 0]);
    assert_eq!(t.ledger.as_ref().unwrap().total(), 0);
    assert_eq!(s.inner.reserved(), 0);
}
