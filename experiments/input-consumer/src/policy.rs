use datafusion::common::{DataFusionError, Result};
use datafusion_execution::memory_pool::{
    GreedyMemoryPool, MemoryConsumer, MemoryLimit, MemoryPool, MemoryReservation,
};
use std::{
    fmt,
    io::{Read, Write},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Instant,
};

pub const SLACK: usize = 2 << 20;
/// Measured startup candidate; not a source-derived metadata bound.
pub const INPUT_SLACK: usize = 196_608;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Unified,
    Split,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Role {
    Input,
    Query,
}
impl Role {
    fn index(self) -> usize {
        match self {
            Self::Input => 0,
            Self::Query => 1,
        }
    }
    fn name(self) -> &'static str {
        match self {
            Self::Input => "input",
            Self::Query => "query",
        }
    }
}
#[derive(Debug)]
pub struct Rejected(pub(crate) String);
impl fmt::Display for Rejected {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for Rejected {}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Account {
    pub live: bool,
    pub current: usize,
    pub peak: usize,
    pub charge: usize,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Status {
    pub live: bool,
    pub current: usize,
    pub peak: usize,
    pub charge: usize,
    pub retirements: usize,
    pub accounts: [Account; 2],
}
pub(crate) fn rounded(p: usize, n: usize, d: usize, s: usize) -> Option<usize> {
    if d == 0 || n < d {
        return None;
    }
    usize::try_from((p as u128 * n as u128).div_ceil(d as u128))
        .ok()?
        .checked_add(s)
}
pub struct Governor {
    state: Mutex<Status>,
    mode: Mode,
    limit: usize,
    margin: usize,
    measured: bool,
    started: Instant,
    sequence: Mutex<usize>,
    failed: AtomicBool,
    kernel: Option<std::path::PathBuf>,
    #[cfg(test)]
    pub(crate) retirement_check: Mutex<Option<Box<dyn FnOnce() + Send>>>,
    #[cfg(test)]
    events: Mutex<Vec<(String, String, Option<usize>)>>,
}
impl fmt::Debug for Governor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("input/query governor")
    }
}
impl Governor {
    pub fn new(
        limit: usize,
        margin: usize,
        measured: bool,
    ) -> std::result::Result<Arc<Self>, Rejected> {
        Self::with_mode(Mode::Split, limit, margin, measured)
    }
    pub fn with_mode(
        mode: Mode,
        limit: usize,
        margin: usize,
        measured: bool,
    ) -> std::result::Result<Arc<Self>, Rejected> {
        if margin > limit {
            return Err(Rejected("margin exceeds limit".into()));
        }
        let kernel = if measured {
            Some(
                savu::cgroup::read()
                    .map_err(|e| Rejected(e.to_string()))?
                    .cgroup
                    .join("memory.current"),
            )
        } else {
            None
        };
        Ok(Arc::new(Self {
            state: Mutex::new(Status::default()),
            mode,
            limit,
            margin,
            measured,
            started: Instant::now(),
            sequence: Mutex::new(0),
            failed: AtomicBool::new(false),
            kernel,
            #[cfg(test)]
            retirement_check: Mutex::new(None),
            #[cfg(test)]
            events: Mutex::new(Vec::new()),
        }))
    }
    pub fn status(&self) -> Status {
        *self.state.lock().expect("ledger poisoned")
    }
    pub fn mode(&self) -> Mode {
        self.mode
    }
    pub fn limit(&self) -> usize {
        self.limit
    }
    pub fn telemetry_failed(&self) -> bool {
        self.failed.load(Ordering::Acquire)
    }
    pub(crate) fn profile_limits(&self) -> bool {
        [crate::LIMIT, 3 << 30].contains(&self.limit) && self.margin == crate::MARGIN
    }
    fn fits(&self, charge: usize) -> bool {
        charge
            .checked_add(self.margin)
            .is_some_and(|q| q <= self.limit)
    }
    pub(crate) fn register(self: &Arc<Self>, factor: (usize, usize)) -> Result<Arc<Lease>> {
        if rounded(0, factor.0, factor.1, 0).is_none() {
            return Err(error("invalid factor"));
        }
        let mut s = self.state.lock().expect("ledger poisoned");
        if s.live {
            return Err(error("another query or retained owner is live"));
        }
        let first = if self.mode == Mode::Split {
            INPUT_SLACK
        } else {
            SLACK
        };
        if !self.fits(first) {
            self.record("RegistrationRefused", "input", None, 0, &s);
            return Err(error("registration refusal"));
        }
        let i = if self.mode == Mode::Split { 0 } else { 1 };
        let retired = s.retirements;
        *s = Status {
            live: true,
            charge: first,
            retirements: retired,
            ..Status::default()
        };
        s.accounts[i] = Account {
            live: true,
            charge: first,
            ..Account::default()
        };
        self.record(
            if self.mode == Mode::Split {
                "InputRegister"
            } else {
                "QueryRegister"
            },
            if i == 0 { "input" } else { "query" },
            None,
            0,
            &s,
        );
        Ok(Arc::new(Lease {
            governor: self.clone(),
            factor,
            watched: Mutex::new(Vec::new()),
            inner: GreedyMemoryPool::new(crate::POOL),
        }))
    }
    pub fn mark(&self, name: &'static str) {
        let s = self.state.lock().expect("ledger poisoned");
        self.record(name, "session", None, 0, &s);
    }
    pub fn sample(&self) {
        self.mark("Sample");
    }
    pub(crate) fn result_metadata(&self, rows: usize, bytes: usize) {
        if self.measured
            && writeln!(
                std::io::stdout().lock(),
                "{{\"kind\":\"opaque_result\",\"rows\":{rows},\"buffer_bytes\":{bytes}}}"
            )
            .is_err()
        {
            self.failed.store(true, Ordering::Release);
        }
    }
    fn record(
        &self,
        operation: &str,
        role: &str,
        consumer: Option<&MemoryConsumer>,
        bytes: usize,
        s: &Status,
    ) {
        #[cfg(test)]
        self.events.lock().unwrap().push((
            operation.into(),
            role.into(),
            consumer.map(MemoryConsumer::id),
        ));
        if !self.measured {
            return;
        }
        let Some(a) = savu::allocator_view() else {
            self.failed.store(true, Ordering::Release);
            return;
        };
        let mut seq = self.sequence.lock().expect("reading order poisoned");
        // No owned string, Vec or JSON value is allocated before the counter read.
        // All identities are numeric or closed ASCII labels; consumer names are omitted.
        let id = consumer.map(MemoryConsumer::id);
        let kernel = self.kernel.as_ref().and_then(|path| {
            let mut bytes = [0u8; 64];
            let n = std::fs::File::open(path).ok()?.read(&mut bytes).ok()?;
            std::str::from_utf8(&bytes[..n])
                .ok()?
                .trim()
                .parse::<usize>()
                .ok()
        });
        if kernel.is_none() {
            self.failed.store(true, Ordering::Release);
        }
        let [i, q] = s.accounts;
        let result = writeln!(
            std::io::stdout().lock(),
            "{{\"kind\":\"input_pool_effect\",\"sequence\":{},\"operation\":\"{}\",\"role\":\"{}\",\"consumer_id\":{},\"bytes\":{},\"pool_reserved\":{},\"peak\":{},\"charge\":{},\"live\":{},\"input_live\":{},\"input_current\":{},\"input_peak\":{},\"input_charge\":{},\"query_live\":{},\"query_current\":{},\"query_peak\":{},\"query_charge\":{},\"allocator_bytes\":{},\"allocator_error_bound\":{},\"memory_current\":{},\"elapsed_us\":{}}}",
            *seq,
            operation,
            role,
            OptionalId(id),
            bytes,
            s.current,
            s.peak,
            s.charge,
            s.live,
            i.live,
            i.current,
            i.peak,
            i.charge,
            q.live,
            q.current,
            q.peak,
            q.charge,
            a.in_use,
            a.unsettled_bound(),
            OptionalId(kernel),
            self.started.elapsed().as_micros()
        );
        *seq += 1;
        if result.is_err() {
            self.failed.store(true, Ordering::Release);
        }
    }
}
struct OptionalId(Option<usize>);
impl fmt::Display for OptionalId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            Some(id) => write!(f, "{id}"),
            None => f.write_str("null"),
        }
    }
}
#[derive(Debug)]
pub(crate) struct Lease {
    pub(crate) governor: Arc<Governor>,
    factor: (usize, usize),
    watched: Mutex<Vec<std::sync::Weak<dyn datafusion::arrow::array::Array>>>,
    inner: GreedyMemoryPool,
}
impl Lease {
    pub(crate) fn watch(&self, batches: &[datafusion::arrow::record_batch::RecordBatch]) {
        self.watched.lock().unwrap().extend(
            batches
                .iter()
                .flat_map(|b| b.columns().iter().map(Arc::downgrade)),
        );
    }
    pub(crate) fn register_query(&self) -> Result<()> {
        let g = &self.governor;
        let mut s = g.state.lock().expect("ledger poisoned");
        if g.mode == Mode::Unified {
            return Ok(());
        }
        if s.accounts[1].live {
            return Err(error("duplicate query registration"));
        }
        let charge = s
            .charge
            .checked_add(SLACK)
            .ok_or_else(|| error("charge overflow"))?;
        if !g.fits(charge) {
            g.record("RegistrationRefused", "query", None, 0, &s);
            return Err(error("registration refusal"));
        }
        s.accounts[1] = Account {
            live: true,
            charge: SLACK,
            ..Account::default()
        };
        s.charge = charge;
        g.record("QueryRegister", "query", None, 0, &s);
        Ok(())
    }
}
impl Drop for Lease {
    fn drop(&mut self) {
        let g = &self.governor;
        let mut s = g.state.lock().expect("ledger poisoned");
        if s.current != 0
            || self
                .watched
                .lock()
                .unwrap()
                .iter()
                .any(|w| w.strong_count() != 0)
        {
            g.record("RetirementBlocked", "session", None, 0, &s);
            return;
        }
        // Weak watchers keep Arc allocation headers alive after their values drop.
        // Release those headers and the watcher vector before either retirement read.
        *self.watched.lock().unwrap() = Vec::new();
        #[cfg(test)]
        if let Some(check) = g.retirement_check.lock().unwrap().take() {
            check();
        }
        for (index, role) in [(0, "input"), (1, "query")] {
            if s.accounts[index].live {
                g.record("Retirement", role, None, 0, &s);
                s.charge -= s.accounts[index].charge;
                s.accounts[index].charge = 0;
                s.accounts[index].live = false;
                s.retirements += 1;
            }
        }
        s.live = false;
    }
}
#[derive(Debug)]
pub(crate) struct QueryPool {
    role: Role,
    pub(crate) cancel_at: Option<usize>,
    pub(crate) cancel: Arc<AtomicBool>,
    lease: Arc<Lease>,
}
impl QueryPool {
    pub(crate) fn new(lease: Arc<Lease>, role: Role, cancel_at: Option<usize>) -> Self {
        Self {
            role,
            lease,
            cancel_at,
            cancel: Arc::new(AtomicBool::new(false)),
        }
    }
}
impl fmt::Display for QueryPool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("experimental input/query pool")
    }
}
impl MemoryPool for QueryPool {
    fn name(&self) -> &str {
        "experimental-input-consumer"
    }
    fn register(&self, c: &MemoryConsumer) {
        let s = self.lease.governor.state.lock().expect("ledger poisoned");
        self.lease.inner.register(c);
        self.lease
            .governor
            .record("Register", self.role.name(), Some(c), 0, &s);
    }
    fn unregister(&self, c: &MemoryConsumer) {
        let s = self.lease.governor.state.lock().expect("ledger poisoned");
        self.lease.inner.unregister(c);
        self.lease
            .governor
            .record("Unregister", self.role.name(), Some(c), 0, &s);
    }
    fn grow(&self, r: &MemoryReservation, n: usize) {
        {
            let s = self.lease.governor.state.lock().expect("ledger poisoned");
            self.lease.governor.record(
                "UnsupportedGrow",
                self.role.name(),
                Some(r.consumer()),
                n,
                &s,
            );
        }
        panic!("unsupported infallible growth in experimental profile");
    }
    fn try_grow(&self, r: &MemoryReservation, n: usize) -> Result<()> {
        let g = &self.lease.governor;
        let mut s = g.state.lock().expect("ledger poisoned");
        let i = if g.mode == Mode::Unified {
            1
        } else {
            self.role.index()
        };
        let before = s.accounts[i];
        let current = before
            .current
            .checked_add(n)
            .ok_or_else(|| error("reservation overflow"))?;
        let peak = before.peak.max(current);
        let (num, den, fixed) = if i == 0 {
            (1, 1, INPUT_SLACK)
        } else {
            (self.lease.factor.0, self.lease.factor.1, SLACK)
        };
        let charge = rounded(peak, num, den, fixed).ok_or_else(|| error("charge overflow"))?;
        let total = s
            .charge
            .checked_sub(before.charge)
            .and_then(|q| q.checked_add(charge))
            .ok_or_else(|| error("ledger overflow"))?;
        if !before.live || !g.fits(total) {
            g.record("Refused", self.role.name(), Some(r.consumer()), n, &s);
            return Err(error("experimental ledger refusal"));
        }
        if let Err(e) = self.lease.inner.try_grow(r, n) {
            g.record("InnerRefused", self.role.name(), Some(r.consumer()), n, &s);
            return Err(e);
        }
        s.accounts[i] = Account {
            live: true,
            current,
            peak,
            charge,
        };
        s.current = s.accounts.iter().map(|a| a.current).sum();
        s.peak = s.peak.max(s.current);
        s.charge = total;
        g.record("TryGrow", self.role.name(), Some(r.consumer()), n, &s);
        if self.role == Role::Query
            && r.consumer().name() == "SingleHashAggregateStream[0]"
            && self.cancel_at == r.size().checked_add(n)
        {
            self.cancel.store(true, Ordering::Release);
        }
        Ok(())
    }
    fn shrink(&self, r: &MemoryReservation, n: usize) {
        let g = &self.lease.governor;
        let mut s = g.state.lock().expect("ledger poisoned");
        let i = if g.mode == Mode::Unified {
            1
        } else {
            self.role.index()
        };
        s.accounts[i].current = s.accounts[i]
            .current
            .checked_sub(n)
            .expect("reservation underflow");
        s.current = s.current.checked_sub(n).expect("total underflow");
        self.lease.inner.shrink(r, n);
        g.record("Shrink", self.role.name(), Some(r.consumer()), n, &s);
    }
    fn reserved(&self) -> usize {
        self.lease.governor.status().current
    }
    fn memory_limit(&self) -> MemoryLimit {
        self.lease.inner.memory_limit()
    }
}
pub(crate) fn error(s: &str) -> DataFusionError {
    DataFusionError::ResourcesExhausted(s.into())
}

#[cfg(test)]
#[path = "../../retained-query/src/policy.rs"]
mod original;

#[cfg(test)]
mod tests {
    use super::*;
    fn pool(lease: &Arc<Lease>, role: Role) -> Arc<dyn MemoryPool> {
        Arc::new(QueryPool::new(lease.clone(), role, None))
    }
    #[test]
    fn inner_refusal_and_unsupported_growth_preserve_state() {
        let g = Governor::new(crate::LIMIT, 0, false).unwrap();
        let l = g.register((1, 1)).unwrap();
        let p = pool(&l, Role::Input);
        let r = MemoryConsumer::new("inner").register(&p);
        let before = g.status();
        assert!(r.try_grow(crate::POOL + 1).is_err());
        assert_eq!(g.status(), before);
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| r.grow(1))).is_err());
        assert_eq!(g.status(), before);
        let events = g.events.lock().unwrap();
        assert_eq!(events.last().unwrap().0, "UnsupportedGrow");
        assert_eq!(events.last().unwrap().2, Some(r.consumer().id()));
    }
    #[test]
    fn watched_owner_blocks_retirement_even_without_reservation() {
        use datafusion::arrow::{
            array::Int64Array,
            datatypes::{DataType, Field, Schema},
            record_batch::RecordBatch,
        };
        let g = Governor::new(crate::LIMIT, 0, false).unwrap();
        let l = g.register((1, 1)).unwrap();
        let b = RecordBatch::try_new(
            Arc::new(Schema::new(vec![Field::new("key", DataType::Int64, false)])),
            vec![Arc::new(Int64Array::from(vec![1]))],
        )
        .unwrap();
        l.watch(std::slice::from_ref(&b));
        drop(l);
        assert!(g.status().live);
        assert_eq!(g.status().retirements, 0);
        assert_eq!(
            g.events.lock().unwrap().last().unwrap().0,
            "RetirementBlocked"
        );
        drop(b);
    }
    #[test]
    fn exact_ceiling_vectors_and_overflow() {
        for (p, n, d, s, want) in [
            (0, 67, 30, SLACK, SLACK),
            (1, 67, 30, SLACK, SLACK + 3),
            (30, 67, 30, SLACK, SLACK + 67),
            (1, 143, 72, SLACK, SLACK + 2),
            (123, 1, 1, INPUT_SLACK, INPUT_SLACK + 123),
        ] {
            assert_eq!(rounded(p, n, d, s), Some(want));
        }
        assert_eq!(rounded(usize::MAX, 67, 30, SLACK), None);
        assert_eq!(rounded(1, 1, 0, 0), None);
        assert_eq!(rounded(1, 1, 2, 0), None);
    }
    #[test]
    fn two_registrations_check_sum_and_refusal_changes_nothing() {
        let g = Governor::new(INPUT_SLACK + SLACK - 1, 0, false).unwrap();
        let lease = g.register((67, 30)).unwrap();
        let before = g.status();
        assert!(lease.register_query().is_err());
        assert_eq!(g.status(), before);
        assert!(g.register((67, 30)).is_err());
        drop(lease);
        assert!(!g.status().live);
        assert_eq!(g.status().retirements, 1);
        let g = Governor::new(INPUT_SLACK - 1, 0, false).unwrap();
        assert!(g.register((1, 1)).is_err());
        assert_eq!(g.status(), Status::default());
    }
    #[test]
    fn separate_peaks_shrink_does_not_create_room_and_unregister_does_not_retire() {
        let g = Governor::new(INPUT_SLACK + SLACK + 50, 0, false).unwrap();
        let lease = g.register((2, 1)).unwrap();
        lease.register_query().unwrap();
        let ip = pool(&lease, Role::Input);
        let qp = pool(&lease, Role::Query);
        let i = MemoryConsumer::new("input").register(&ip);
        let q = MemoryConsumer::new("query").register(&qp);
        i.try_grow(30).unwrap();
        q.try_grow(10).unwrap();
        assert_eq!(g.status().charge, INPUT_SLACK + SLACK + 50);
        i.shrink(30);
        q.shrink(10);
        let before = g.status();
        assert!(q.try_grow(11).is_err());
        assert_eq!(g.status(), before);
        assert_eq!(before.accounts[0].peak, 30);
        assert_eq!(before.accounts[1].peak, 10);
        drop(i);
        drop(q);
        drop(ip);
        drop(qp);
        assert!(g.status().live);
        assert_eq!(g.status().retirements, 0);
        drop(lease);
        assert_eq!(g.status().retirements, 2);
        assert_eq!(g.status().charge, 0);
        let events = g.events.lock().unwrap();
        let retired: Vec<_> = events
            .iter()
            .filter(|e| e.0 == "Retirement")
            .map(|e| e.1.as_str())
            .collect();
        assert_eq!(retired, ["input", "query"]);
    }
    #[test]
    fn two_consumers_race_for_one_remaining_grant() {
        let g = Governor::new(INPUT_SLACK + SLACK + 10, 0, false).unwrap();
        let lease = g.register((1, 1)).unwrap();
        lease.register_query().unwrap();
        let b = Arc::new(std::sync::Barrier::new(3));
        let threads: Vec<_> = [Role::Input, Role::Query]
            .into_iter()
            .map(|role| {
                let p = pool(&lease, role);
                let b = b.clone();
                std::thread::spawn(move || {
                    let r = MemoryConsumer::new("race").register(&p);
                    b.wait();
                    let granted = r.try_grow(10).is_ok();
                    b.wait();
                    (granted, r)
                })
            })
            .collect();
        b.wait();
        b.wait();
        let owners: Vec<_> = threads.into_iter().map(|t| t.join().unwrap()).collect();
        assert_eq!(owners.iter().filter(|(yes, _)| *yes).count(), 1);
        assert_eq!(g.status().charge, INPUT_SLACK + SLACK + 10);
        drop(owners);
        drop(lease);
        assert!(!g.status().live);
    }
    #[test]
    fn pool_effect_identity_survives_all_callbacks() {
        let g = Governor::new(INPUT_SLACK + SLACK + 8, 0, false).unwrap();
        let l = g.register((1, 1)).unwrap();
        l.register_query().unwrap();
        for role in [Role::Input, Role::Query] {
            let p = pool(&l, role);
            let c = MemoryConsumer::new("same name deliberately");
            let id = c.id();
            let r = c.register(&p);
            r.try_grow(4).unwrap();
            assert!(r.try_grow(9).is_err());
            r.shrink(4);
            drop(r);
            let events = g.events.lock().unwrap();
            let actual: Vec<_> = events
                .iter()
                .filter(|e| e.2 == Some(id))
                .map(|e| (e.0.clone(), e.1.clone()))
                .collect();
            drop(events);
            assert_eq!(
                actual,
                ["Register", "TryGrow", "Refused", "Shrink", "Unregister"]
                    .map(|op| (op.to_string(), role.name().to_string()))
            );
        }
        drop(l);
    }
    #[test]
    fn unified_decisions_match_original_source() {
        for factor in [(67, 30), (75, 38), (127, 56), (143, 72)] {
            for limit in [SLACK + 32, 3 << 30, crate::LIMIT] {
                let old = original::Governor::new(limit, 0, false).unwrap();
                let ol = old.register(factor).unwrap();
                ol.watch(&[]);
                let op: Arc<dyn MemoryPool> =
                    Arc::new(original::QueryPool::new(ol.clone(), crate::POOL, None));
                let new = Governor::with_mode(Mode::Unified, limit, 0, false).unwrap();
                let nl = new.register(factor).unwrap();
                let np = pool(&nl, Role::Input);
                let or = MemoryConsumer::new("old").register(&op);
                let nr = MemoryConsumer::new("new").register(&np);
                for size in [1, 10, 30, 449_048_544, 449_056_356, 1_677_845_664] {
                    assert_eq!(or.try_grow(size).is_ok(), nr.try_grow(size).is_ok());
                    assert_eq!(
                        (old.status().current, old.status().peak, old.status().charge),
                        (new.status().current, new.status().peak, new.status().charge)
                    );
                    let n = or.size() / 2;
                    or.shrink(n);
                    nr.shrink(n);
                    assert_eq!(old.status().charge, new.status().charge);
                }
                old.mark("Parity");
                old.result_metadata(0, 0);
                assert!(!old.telemetry_failed());
                assert!(!old.profile_limits());
                drop(or);
                drop(nr);
                drop(op);
                drop(np);
                drop(ol);
                drop(nl);
                assert_eq!(old.status().live, new.status().live);
            }
        }
    }
}
