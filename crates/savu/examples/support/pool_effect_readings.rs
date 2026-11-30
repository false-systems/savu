//! Pool-effect readings. Zero-byte free is not observable at this boundary.
use datafusion_execution::memory_pool::{
    MemoryConsumer, MemoryLimit, MemoryPool, MemoryReservation,
};
use std::{
    fmt,
    io::Write,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Instant,
};

#[derive(Clone, Copy, Debug)]
pub enum Operation {
    Grow,
    TryGrow,
    Refused,
    Shrink,
    Register,
    Unregister,
}

#[derive(Clone, Copy, Debug)]
pub struct Event {
    pub sequence: usize,
    pub operation: Operation,
    pub consumer: usize,
    pub name: [u8; 64],
    pub name_len: usize,
    pub size: usize,
    pub before: usize,
    pub after: usize,
    pub visible_reservation: usize,
    pub allocated: Option<i64>,
    pub uncertainty: Option<u64>,
    pub elapsed_us: u128,
}

#[derive(Debug)]
pub struct PoolEffectReadings {
    pub events: Vec<Event>,
    pub error: Option<&'static str>,
    enabled: bool,
    started: Instant,
    read: fn() -> (Option<i64>, Option<u64>),
    stream: bool,
}

fn allocator() -> (Option<i64>, Option<u64>) {
    match savu::allocator_view() {
        Some(v) => (Some(v.in_use), Some(v.unsettled_bound())),
        None => (None, None),
    }
}

impl PoolEffectReadings {
    pub fn new(enabled: bool, capacity: usize) -> Self {
        Self {
            events: Vec::with_capacity(if enabled { capacity } else { 0 }),
            error: None,
            enabled,
            started: Instant::now(),
            read: allocator,
            stream: true,
        }
    }

    fn push(
        &mut self,
        operation: Operation,
        c: &MemoryConsumer,
        size: usize,
        before: usize,
        after: usize,
        visible_reservation: usize,
    ) {
        if !self.enabled {
            return;
        }
        // Read before copying the event. No formatting or dynamic allocation here.
        let (allocated, uncertainty) = (self.read)();
        let elapsed_us = self.started.elapsed().as_micros();
        if self.events.len() == self.events.capacity() {
            self.error = Some("pool-effect readings capacity exhausted");
            return;
        }
        if c.name().len() > 64 {
            self.error = Some("consumer name exceeds fixed trace field");
            return;
        }
        if allocated.is_none() || uncertainty.is_none() {
            self.error = Some("allocator reading unavailable");
        }
        let mut name = [0; 64];
        name[..c.name().len()].copy_from_slice(c.name().as_bytes());
        self.events.push(Event {
            sequence: self.events.len(),
            operation,
            consumer: c.id(),
            name,
            name_len: c.name().len(),
            size,
            before,
            after,
            visible_reservation,
            allocated,
            uncertainty,
            elapsed_us,
        });
        // Publish each complete record before returning from this callback.
        // Primitive formatting and serializing a borrowed string need no heap buffer.
        if self.stream && self.events.last().unwrap().write_json().is_err() {
            self.error = Some("pool-effect reading output failed");
        }
    }
}

impl Event {
    fn write_json(&self) -> std::io::Result<()> {
        let mut out = std::io::stdout().lock();
        write!(
            out,
            "{{\"kind\":\"pool_effect_reading\",\"sequence\":{},\"operation\":\"{:?}\",\"consumer_id\":{},\"consumer\":",
            self.sequence, self.operation, self.consumer
        )?;
        serde_json::to_writer(
            &mut out,
            std::str::from_utf8(&self.name[..self.name_len]).map_err(std::io::Error::other)?,
        )?;
        write!(
            out,
            ",\"bytes\":{},\"pool_before\":{},\"pool_after\":{},\"reservation_visible_at_callback\":{},\"allocator_bytes\":",
            self.size, self.before, self.after, self.visible_reservation
        )?;
        serde_json::to_writer(&mut out, &self.allocated)?;
        write!(out, ",\"allocator_error_bound\":")?;
        serde_json::to_writer(&mut out, &self.uncertainty)?;
        writeln!(out, ",\"elapsed_us\":{}}}", self.elapsed_us)?;
        out.flush()
    }
}

#[derive(Debug)]
pub struct PoolEffectPool {
    inner: Arc<dyn MemoryPool>,
    pub trace: Arc<Mutex<PoolEffectReadings>>,
    /// Used only by the diagnostic input gate; never changes a pool decision.
    pub cancellation_requested: Arc<AtomicBool>,
    pub cancel_at_reservation: Option<usize>,
}

impl PoolEffectPool {
    pub fn new(inner: Arc<dyn MemoryPool>, trace: Arc<Mutex<PoolEffectReadings>>) -> Self {
        Self {
            inner,
            trace,
            cancellation_requested: Arc::new(AtomicBool::new(false)),
            cancel_at_reservation: None,
        }
    }

    fn request_cancel(&self, r: &MemoryReservation, n: usize) {
        if self.cancel_at_reservation.is_some()
            && r.consumer().name() == "SingleHashAggregateStream[0]"
            && self.cancel_at_reservation == r.size().checked_add(n)
        {
            self.cancellation_requested.store(true, Ordering::Release);
        }
    }
}

impl fmt::Display for PoolEffectPool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.inner.fmt(f)
    }
}

impl MemoryPool for PoolEffectPool {
    fn name(&self) -> &str {
        self.inner.name()
    }
    fn register(&self, c: &MemoryConsumer) {
        let mut trace = self.trace.lock().unwrap_or_else(|e| e.into_inner());
        let before = self.inner.reserved();
        self.inner.register(c);
        trace.push(Operation::Register, c, 0, before, self.inner.reserved(), 0);
    }
    fn unregister(&self, c: &MemoryConsumer) {
        let mut trace = self.trace.lock().unwrap_or_else(|e| e.into_inner());
        let before = self.inner.reserved();
        self.inner.unregister(c);
        trace.push(
            Operation::Unregister,
            c,
            0,
            before,
            self.inner.reserved(),
            0,
        );
    }
    fn grow(&self, r: &MemoryReservation, n: usize) {
        let mut trace = self.trace.lock().unwrap_or_else(|e| e.into_inner());
        let before = self.inner.reserved();
        self.inner.grow(r, n);
        trace.push(
            Operation::Grow,
            r.consumer(),
            n,
            before,
            self.inner.reserved(),
            r.size(),
        );
        self.request_cancel(r, n);
    }
    fn try_grow(&self, r: &MemoryReservation, n: usize) -> datafusion_common::Result<()> {
        let mut trace = self.trace.lock().unwrap_or_else(|e| e.into_inner());
        let before = self.inner.reserved();
        let result = self.inner.try_grow(r, n);
        trace.push(
            if result.is_ok() {
                Operation::TryGrow
            } else {
                Operation::Refused
            },
            r.consumer(),
            n,
            before,
            self.inner.reserved(),
            r.size(),
        );
        if result.is_ok() {
            self.request_cancel(r, n);
        }
        result
    }
    fn shrink(&self, r: &MemoryReservation, n: usize) {
        let mut trace = self.trace.lock().unwrap_or_else(|e| e.into_inner());
        let before = self.inner.reserved();
        self.inner.shrink(r, n);
        trace.push(
            Operation::Shrink,
            r.consumer(),
            n,
            before,
            self.inner.reserved(),
            r.size(),
        );
    }
    fn reserved(&self) -> usize {
        self.inner.reserved()
    }
    fn memory_limit(&self) -> MemoryLimit {
        self.inner.memory_limit()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use datafusion_execution::memory_pool::GreedyMemoryPool;

    fn exercise(pool: Arc<dyn MemoryPool>) -> Vec<(bool, usize)> {
        let r = MemoryConsumer::new("parity").register(&pool);
        let mut results = vec![];
        results.push((r.try_grow(40).is_ok(), pool.reserved()));
        results.push((r.try_grow(30).is_ok(), pool.reserved()));
        r.shrink(10);
        results.push((true, pool.reserved()));
        r.grow(60); // Infallible over-limit growth must not become a refusal.
        results.push((true, pool.reserved()));
        r.resize(20);
        results.push((true, pool.reserved()));
        assert_eq!(r.free(), 20);
        results.push((true, pool.reserved()));
        assert_eq!(r.free(), 0); // The API emits no pool callback for this free.
        r.try_grow(8).unwrap();
        let sibling = r.split(3);
        drop(r);
        results.push((true, pool.reserved()));
        drop(sibling);
        results.push((true, pool.reserved()));
        results
    }

    #[test]
    fn delegated_outcomes_and_order_match_with_stable_event_storage() {
        let expected = exercise(Arc::new(GreedyMemoryPool::new(64)));
        assert_eq!(
            expected,
            vec![
                (true, 40),
                (false, 40),
                (true, 30),
                (true, 90),
                (true, 20),
                (true, 0),
                (true, 3),
                (true, 0)
            ]
        );
        let trace = Arc::new(Mutex::new(PoolEffectReadings::new(true, 32)));
        trace.lock().unwrap().read = || (Some(1234), Some(0));
        trace.lock().unwrap().stream = false;
        let pointer = trace.lock().unwrap().events.as_ptr();
        let pool = Arc::new(PoolEffectPool::new(
            Arc::new(GreedyMemoryPool::new(64)),
            trace.clone(),
        ));
        assert_eq!(exercise(pool), expected);
        let t = trace.lock().unwrap();
        assert_eq!(t.events.as_ptr(), pointer);
        assert!(t.error.is_none());
        assert_eq!(
            t.events
                .iter()
                .filter(|e| matches!(e.operation, Operation::Refused))
                .count(),
            1
        );
        assert_eq!(
            t.events
                .iter()
                .filter(|e| matches!(e.operation, Operation::Shrink))
                .count(),
            5
        );
        for (i, e) in t.events.iter().enumerate() {
            assert_eq!(e.sequence, i);
            assert_eq!(e.allocated, Some(1234));
            if matches!(e.operation, Operation::Refused) {
                assert_eq!(e.before, e.after);
            }
        }
    }

    #[test]
    fn lost_trace_is_visible_without_changing_delegated_outcome() {
        let t = Arc::new(Mutex::new(PoolEffectReadings::new(true, 0)));
        let pool = Arc::new(PoolEffectPool::new(
            Arc::new(GreedyMemoryPool::new(64)),
            t.clone(),
        ));
        assert_eq!(
            exercise(pool),
            exercise(Arc::new(GreedyMemoryPool::new(64)))
        );
        assert_eq!(
            t.lock().unwrap().error,
            Some("pool-effect readings capacity exhausted")
        );
    }

    #[test]
    fn registration_lifetime_is_visible_but_zero_free_is_not() {
        let readings = Arc::new(Mutex::new(PoolEffectReadings::new(true, 16)));
        readings.lock().unwrap().read = || (Some(1234), Some(0));
        readings.lock().unwrap().stream = false;
        let pool: Arc<dyn MemoryPool> = Arc::new(PoolEffectPool::new(
            Arc::new(GreedyMemoryPool::new(64)),
            readings.clone(),
        ));
        let reservation = MemoryConsumer::new("lifetime").register(&pool);
        assert!(matches!(
            readings.lock().unwrap().events[0].operation,
            Operation::Register
        ));
        assert_eq!(reservation.free(), 0);
        assert_eq!(readings.lock().unwrap().events.len(), 1);
        reservation.try_grow(12).unwrap();
        let sibling = reservation.split(4);
        drop(reservation);
        assert!(
            !readings
                .lock()
                .unwrap()
                .events
                .iter()
                .any(|e| matches!(e.operation, Operation::Unregister))
        );
        drop(sibling);
        let r = readings.lock().unwrap();
        let last = r.events.last().unwrap();
        assert!(matches!(last.operation, Operation::Unregister));
        assert_eq!(last.after, 0);
        assert_eq!(last.allocated, Some(1234));
        assert_eq!(last.uncertainty, Some(0));
        assert_eq!(r.events.len(), 5);
    }
}
