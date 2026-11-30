use datafusion::common::{DataFusionError, Result};
use datafusion_execution::memory_pool::{
    GreedyMemoryPool, MemoryConsumer, MemoryLimit, MemoryPool, MemoryReservation,
};
use std::{
    fmt,
    io::Write,
    sync::{Arc, Mutex},
    time::Instant,
};

pub const SLACK: usize = 2 << 20;

#[derive(Debug)]
pub struct Rejected(pub(crate) String);
impl fmt::Display for Rejected {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for Rejected {}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Status {
    pub live: bool,
    pub current: usize,
    pub peak: usize,
    pub charge: usize,
    pub retirements: usize,
}

pub(crate) fn rounded(peak: usize, n: usize, d: usize) -> Option<usize> {
    if d == 0 {
        return None;
    }
    usize::try_from((peak as u128 * n as u128).div_ceil(d as u128))
        .ok()?
        .checked_add(SLACK)
}

pub struct Governor {
    state: Mutex<Status>,
    limit: usize,
    margin: usize,
    measured: bool,
    started: Instant,
    sequence: Mutex<usize>,
    failed: std::sync::atomic::AtomicBool,
    #[cfg(test)]
    pub(crate) retirement_check: Mutex<Option<Box<dyn FnOnce() + Send>>>,
}
impl fmt::Debug for Governor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("query governor")
    }
}

impl Governor {
    pub fn new(
        limit: usize,
        margin: usize,
        measured: bool,
    ) -> std::result::Result<Arc<Self>, Rejected> {
        if margin.checked_add(SLACK).is_none_or(|v| v > limit) {
            return Err(Rejected(
                "initial allowance plus margin exceeds limit".into(),
            ));
        }
        Ok(Arc::new(Self {
            state: Mutex::new(Status::default()),
            limit,
            margin,
            measured,
            started: Instant::now(),
            sequence: Mutex::new(0),
            failed: std::sync::atomic::AtomicBool::new(false),
            #[cfg(test)]
            retirement_check: Mutex::new(None),
        }))
    }
    pub fn status(&self) -> Status {
        *self.state.lock().expect("query ledger poisoned")
    }
    pub(crate) fn profile_limits(&self) -> bool {
        self.limit == crate::LIMIT && self.margin == crate::MARGIN
    }
    pub fn telemetry_failed(&self) -> bool {
        self.failed.load(std::sync::atomic::Ordering::Acquire)
    }
    pub(crate) fn result_metadata(&self, rows: usize, bytes: usize) {
        if self.measured
            && writeln!(
                std::io::stdout().lock(),
                "{{\"kind\":\"opaque_result\",\"rows\":{rows},\"buffer_bytes\":{bytes}}}"
            )
            .is_err()
        {
            self.failed
                .store(true, std::sync::atomic::Ordering::Release);
        }
    }
    pub(crate) fn register(self: &Arc<Self>, factor: (usize, usize)) -> Result<Arc<Lease>> {
        let mut state = self.state.lock().expect("query ledger poisoned");
        if state.live {
            return Err(error("another query or retained handle is live"));
        }
        let retirements = state.retirements;
        *state = Status {
            live: true,
            charge: SLACK,
            retirements,
            ..Status::default()
        };
        self.record("QueryRegister", 0, &state);
        Ok(Arc::new(Lease {
            governor: self.clone(),
            factor,
            watched: Mutex::new(Vec::new()),
        }))
    }
    pub fn mark(&self, name: &'static str) {
        let s = self.state.lock().expect("query ledger poisoned");
        self.record(name, 0, &s);
    }
    fn record(&self, operation: &str, bytes: usize, s: &Status) {
        if !self.measured {
            return;
        }
        let Some(a) = savu::allocator_view() else {
            self.failed
                .store(true, std::sync::atomic::Ordering::Release);
            return;
        };
        let mut seq = self.sequence.lock().expect("reading order poisoned");
        let written = writeln!(
            std::io::stdout().lock(),
            "{{\"kind\":\"experimental_pool_effect\",\"sequence\":{},\"operation\":\"{}\",\"bytes\":{},\"pool_reserved\":{},\"peak\":{},\"charge\":{},\"live\":{},\"allocator_bytes\":{},\"allocator_error_bound\":{},\"elapsed_us\":{}}}",
            *seq,
            operation,
            bytes,
            s.current,
            s.peak,
            s.charge,
            s.live,
            a.in_use,
            a.unsettled_bound(),
            self.started.elapsed().as_micros()
        );
        *seq += 1;
        if written.is_err() {
            self.failed
                .store(true, std::sync::atomic::Ordering::Release);
        }
    }
}

#[derive(Debug)]
pub(crate) struct Lease {
    pub(crate) governor: Arc<Governor>,
    factor: (usize, usize),
    watched: Mutex<Vec<std::sync::Weak<dyn datafusion::arrow::array::Array>>>,
}
impl Lease {
    pub(crate) fn watch(&self, batches: &[datafusion::arrow::record_batch::RecordBatch]) {
        self.watched.lock().unwrap().extend(
            batches
                .iter()
                .flat_map(|b| b.columns().iter().map(Arc::downgrade)),
        );
    }
}
impl Drop for Lease {
    fn drop(&mut self) {
        let mut s = self.governor.state.lock().expect("query ledger poisoned");
        // Never discharge a query whose reservations have escaped destruction.
        let live_arrays = self
            .watched
            .lock()
            .unwrap()
            .iter()
            .filter(|w| w.strong_count() != 0)
            .count();
        if self.governor.measured
            && writeln!(
                std::io::stdout().lock(),
                "{{\"kind\":\"retirement_ownership\",\"live_arrays\":{live_arrays}}}"
            )
            .is_err()
        {
            self.governor
                .failed
                .store(true, std::sync::atomic::Ordering::Release);
        }
        if s.current != 0 || live_arrays != 0 {
            self.governor.record("RetirementBlocked", 0, &s);
            return;
        }
        // Read while the old kept charge is still present, after all owners' data.
        #[cfg(test)]
        if let Some(check) = self.governor.retirement_check.lock().unwrap().take() {
            check();
        }
        self.governor.record("Retirement", 0, &s);
        s.live = false;
        s.charge = 0;
        s.retirements += 1;
    }
}

#[derive(Debug)]
pub(crate) struct QueryPool {
    inner: GreedyMemoryPool,
    pub(crate) cancel_at: Option<usize>,
    pub(crate) cancel: Arc<std::sync::atomic::AtomicBool>,
    lease: Arc<Lease>,
}
impl QueryPool {
    pub(crate) fn new(lease: Arc<Lease>, limit: usize, cancel_at: Option<usize>) -> Self {
        Self {
            inner: GreedyMemoryPool::new(limit),
            lease,
            cancel_at,
            cancel: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        }
    }
}
impl fmt::Display for QueryPool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("experimental retained query")
    }
}
impl MemoryPool for QueryPool {
    fn name(&self) -> &str {
        "experimental-retained-query"
    }
    fn register(&self, c: &MemoryConsumer) {
        let s = self
            .lease
            .governor
            .state
            .lock()
            .expect("query ledger poisoned");
        self.inner.register(c);
        self.lease.governor.record("Register", 0, &s);
    }
    fn unregister(&self, c: &MemoryConsumer) {
        let s = self
            .lease
            .governor
            .state
            .lock()
            .expect("query ledger poisoned");
        self.inner.unregister(c);
        self.lease.governor.record("Unregister", 0, &s);
    }
    fn grow(&self, _: &MemoryReservation, _: usize) {
        // Private adapter: no supported pinned path calls infallible growth.
        // Do not silently grant an unsupported path. Execution catches this panic
        // and retains its lease until its owned error state is destroyed.
        panic!("unsupported infallible growth in experimental profile");
    }
    fn try_grow(&self, r: &MemoryReservation, n: usize) -> Result<()> {
        let g = &self.lease.governor;
        let mut s = g.state.lock().expect("query ledger poisoned");
        let proposed = s
            .current
            .checked_add(n)
            .ok_or_else(|| error("reservation overflow"))?;
        let peak = s.peak.max(proposed);
        let q = rounded(peak, self.lease.factor.0, self.lease.factor.1)
            .ok_or_else(|| error("charge overflow"))?;
        if !s.live || q.checked_add(g.margin).is_none_or(|v| v > g.limit) {
            g.record("Refused", n, &s);
            return Err(error("experimental ledger refusal"));
        }
        if let Err(e) = self.inner.try_grow(r, n) {
            g.record("InnerRefused", n, &s);
            return Err(e);
        }
        s.current = proposed;
        s.peak = peak;
        s.charge = q;
        g.record("TryGrow", n, &s);
        if r.consumer().name() == "SingleHashAggregateStream[0]"
            && self.cancel_at == r.size().checked_add(n)
        {
            self.cancel
                .store(true, std::sync::atomic::Ordering::Release);
        }
        Ok(())
    }
    fn shrink(&self, r: &MemoryReservation, n: usize) {
        let g = &self.lease.governor;
        let mut s = g.state.lock().expect("query ledger poisoned");
        s.current = s.current.checked_sub(n).expect("reservation underflow");
        self.inner.shrink(r, n);
        g.record("Shrink", n, &s);
    }
    fn reserved(&self) -> usize {
        self.lease.governor.status().current
    }
    fn memory_limit(&self) -> MemoryLimit {
        self.inner.memory_limit()
    }
}
pub(crate) fn error(s: &str) -> DataFusionError {
    DataFusionError::ResourcesExhausted(s.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rounding_and_overflow() {
        assert_eq!(rounded(0, 67, 30), Some(SLACK));
        assert_eq!(rounded(1, 67, 30), Some(SLACK + 3));
        assert_eq!(rounded(30, 67, 30), Some(SLACK + 67));
        assert_eq!(rounded(usize::MAX, 67, 30), None);
        assert_eq!(rounded(1, 1, 0), None);
        assert!(Governor::new(SLACK, 1, false).is_err());
    }
    #[test]
    fn racing_grants_and_lifetime() {
        let g = Governor::new(SLACK + 10, 0, false).unwrap();
        let lease = g.register((1, 1)).unwrap();
        let pool: Arc<dyn MemoryPool> = Arc::new(QueryPool::new(lease.clone(), 100, None));
        let probe = MemoryConsumer::new("refusal").register(&pool);
        let before = g.status();
        assert!(probe.try_grow(11).is_err());
        assert_eq!(g.status(), before);
        drop(probe);
        let barrier = Arc::new(std::sync::Barrier::new(3));
        let threads: Vec<_> = (0..2)
            .map(|_| {
                let p = pool.clone();
                let b = barrier.clone();
                std::thread::spawn(move || {
                    let r = MemoryConsumer::new("race").register(&p);
                    b.wait();
                    let accepted = r.try_grow(10).is_ok();
                    b.wait();
                    (accepted, r)
                })
            })
            .collect();
        barrier.wait();
        barrier.wait();
        let owners: Vec<_> = threads.into_iter().map(|t| t.join().unwrap()).collect();
        assert_eq!(owners.iter().filter(|(a, _)| *a).count(), 1);
        assert_eq!(g.status().charge, SLACK + 10);
        drop(owners);
        assert_eq!(g.status().current, 0);
        assert_eq!(g.status().peak, 10);
        assert!(g.register((1, 1)).is_err());
        drop(pool);
        assert!(g.status().live);
        drop(lease);
        assert!(!g.status().live);
        assert_eq!(g.status().retirements, 1);
    }
    #[test]
    fn inner_refusal_preserves_peak() {
        let g = Governor::new(SLACK + 100, 0, false).unwrap();
        let lease = g.register((1, 1)).unwrap();
        let p: Arc<dyn MemoryPool> = Arc::new(QueryPool::new(lease, 1, None));
        let r = MemoryConsumer::new("inner").register(&p);
        let before = g.status();
        assert!(r.try_grow(2).is_err());
        assert_eq!(g.status(), before);
    }
    #[test]
    fn racing_registration() {
        let g = Governor::new(SLACK + 100, 0, false).unwrap();
        let b = Arc::new(std::sync::Barrier::new(3));
        let threads: Vec<_> = (0..2)
            .map(|_| {
                let g = g.clone();
                let b = b.clone();
                std::thread::spawn(move || {
                    b.wait();
                    let lease = g.register((1, 1));
                    b.wait();
                    lease
                })
            })
            .collect();
        b.wait();
        b.wait();
        let results: Vec<_> = threads.into_iter().map(|t| t.join().unwrap()).collect();
        assert_eq!(results.iter().filter(|r| r.is_ok()).count(), 1);
    }
}
