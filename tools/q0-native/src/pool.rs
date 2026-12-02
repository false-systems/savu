use std::fmt;
use std::sync::{Arc, Mutex};

use datafusion::common::Result;
use datafusion::execution::memory_pool::{
    MemoryConsumer, MemoryLimit, MemoryPool, MemoryReservation,
};
use serde_json::{Value, json};

#[derive(Debug, Default)]
struct Effects {
    active: Option<usize>,
    registrations: usize,
    unregistrations: usize,
    zero_growth: usize,
    positive_growth: usize,
    infallible_grows: usize,
    refused: usize,
    shrinks: usize,
    invalid: bool,
}

#[derive(Debug)]
pub struct ObservedPool {
    inner: Arc<dyn MemoryPool>,
    effects: Mutex<Effects>,
}

impl ObservedPool {
    pub fn new(inner: Arc<dyn MemoryPool>) -> Self {
        Self {
            inner,
            effects: Mutex::default(),
        }
    }

    pub fn reading(&self) -> Value {
        let effects = self.effects.lock().unwrap();
        json!({
            "kind": "pool_effects",
            "active": effects.active.is_some(),
            "registrations": effects.registrations,
            "unregistrations": effects.unregistrations,
            "zero_growth": effects.zero_growth,
            "positive_growth": effects.positive_growth,
            "infallible_grows": effects.infallible_grows,
            "refused": effects.refused,
            "shrinks": effects.shrinks,
            "invalid": effects.invalid,
            "reserved": self.inner.reserved(),
        })
    }

    fn observe_growth(&self, reservation: &MemoryReservation, bytes: usize, granted: bool) {
        let mut effects = self.effects.lock().unwrap();
        effects.invalid |= effects.active != Some(reservation.consumer().id());
        if !granted {
            effects.refused += 1;
        } else if bytes == 0 {
            effects.zero_growth += 1;
        } else {
            effects.positive_growth += 1;
        }
    }
}

impl fmt::Display for ObservedPool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "observed({})", self.inner)
    }
}

impl MemoryPool for ObservedPool {
    fn name(&self) -> &str {
        self.inner.name()
    }

    fn register(&self, consumer: &MemoryConsumer) {
        self.inner.register(consumer);
        let mut effects = self.effects.lock().unwrap();
        effects.invalid |= effects.active.is_some() || consumer.name() != "AggregateStream[0]";
        effects.active = Some(consumer.id());
        effects.registrations += 1;
    }

    fn unregister(&self, consumer: &MemoryConsumer) {
        self.inner.unregister(consumer);
        let mut effects = self.effects.lock().unwrap();
        effects.invalid |= effects.active != Some(consumer.id());
        effects.active = None;
        effects.unregistrations += 1;
    }

    fn grow(&self, reservation: &MemoryReservation, additional: usize) {
        self.inner.grow(reservation, additional);
        let mut effects = self.effects.lock().unwrap();
        effects.invalid |= effects.active != Some(reservation.consumer().id());
        effects.infallible_grows += 1;
    }

    fn try_grow(&self, reservation: &MemoryReservation, additional: usize) -> Result<()> {
        let result = self.inner.try_grow(reservation, additional);
        self.observe_growth(reservation, additional, result.is_ok());
        result
    }

    fn shrink(&self, reservation: &MemoryReservation, shrink: usize) {
        self.inner.shrink(reservation, shrink);
        let mut effects = self.effects.lock().unwrap();
        effects.invalid |= effects.active != Some(reservation.consumer().id());
        effects.shrinks += 1;
    }

    fn reserved(&self) -> usize {
        self.inner.reserved()
    }

    fn memory_limit(&self) -> MemoryLimit {
        self.inner.memory_limit()
    }
}
