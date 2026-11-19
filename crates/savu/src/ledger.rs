//! The ledger of memory promises.
//!
//! A pure, deterministic copy of the Lean model in `spec/Savu/Ledger.lean`: no
//! input or output, no clocks, no threads. Names match the model, with Lean's
//! camelCase written as snake_case. Lean proves the rules; this copy is tested
//! against the same scenarios in `vectors/`.
//!
//! Lean counts with unbounded natural numbers and Rust with `u64`. Every Lean
//! subtraction stops at zero, and so does every subtraction here. A ledger that
//! [`Ledger::new`] accepts keeps reservations plus shared plus debt within
//! its `u64` capacity. Debt plus overrun may exceed `u64::MAX`; callers adding
//! them must use a wider type. The overrun field itself can still run out,
//! and only `grow_debt` raises it; there the
//! operation is refused with [`Refusal::Overflow`] instead of wrapping. Lean has
//! no such refusal.

use std::fmt;

pub type ConsumerId = u64;
pub type BufferId = u64;

/// How a consumer's reservation is treated when memory runs short.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    /// Holds up to its floor, and only its own release lowers what it holds.
    Protected,
    /// May be cut by reclaim.
    Elastic,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Consumer {
    pub id: ConsumerId,
    pub kind: Class,
    pub reservation: u64,
    /// Lower priority is cut first.
    pub priority: u64,
    /// The budget promised to a Protected consumer. Its reservation never goes
    /// above it. Always 0 for an Elastic consumer.
    pub floor: u64,
}

/// A buffer held jointly by several consumers. Its size counts once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Buffer {
    pub id: BufferId,
    pub size: u64,
    pub holders: Vec<ConsumerId>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Op {
    Reserve {
        consumer: ConsumerId,
        bytes: u64,
    },
    Release {
        consumer: ConsumerId,
        bytes: u64,
    },
    Share {
        buffer: BufferId,
        consumer: ConsumerId,
        size: u64,
    },
    Unshare {
        buffer: BufferId,
        consumer: ConsumerId,
    },
    GrowDebt {
        bytes: u64,
    },
    ShrinkDebt {
        bytes: u64,
    },
    Reclaim {
        bytes: u64,
    },
}

/// Why an operation was refused. A refused operation changes nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    UnknownConsumer,
    OverCapacity,
    AboveFloor,
    ReleaseExceedsReservation,
    UnknownBuffer,
    SizeMismatch,
    AlreadyHolder,
    NotHolder,
    ShrinkExceedsDebt,
    /// Rust only: overrun would pass `u64::MAX`.
    Overflow,
}

impl Refusal {
    /// The name the Lean model and the test vectors use.
    pub fn name(self) -> &'static str {
        match self {
            Refusal::UnknownConsumer => "unknown_consumer",
            Refusal::OverCapacity => "over_capacity",
            Refusal::AboveFloor => "above_floor",
            Refusal::ReleaseExceedsReservation => "release_exceeds_reservation",
            Refusal::UnknownBuffer => "unknown_buffer",
            Refusal::SizeMismatch => "size_mismatch",
            Refusal::AlreadyHolder => "already_holder",
            Refusal::NotHolder => "not_holder",
            Refusal::ShrinkExceedsDebt => "shrink_exceeds_debt",
            Refusal::Overflow => "overflow",
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl std::error::Error for Refusal {}

/// Why [`Ledger::new`] rejected a starting state: it is not what the Lean
/// model calls `Valid`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Malformed {
    DuplicateConsumer(ConsumerId),
    /// An Elastic consumer with a floor other than 0.
    ElasticFloor(ConsumerId),
    /// A Protected consumer holding more than its floor.
    AboveFloor(ConsumerId),
    DuplicateBuffer(BufferId),
    /// A buffer with no holder, a holder listed twice, or an unknown holder.
    BadHolders(BufferId),
    /// Reservations, the shared account, debt or floors do not fit in `u64`.
    Overflow,
    /// Reservations plus shared plus debt exceed the capacity.
    OverCapacity,
    /// Overrun while there is still room or Elastic memory to cut.
    OverrunNotExhausted,
}

impl fmt::Display for Malformed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Malformed::DuplicateConsumer(id) => write!(f, "consumer {id} appears twice"),
            Malformed::ElasticFloor(id) => write!(f, "Elastic consumer {id} has a floor"),
            Malformed::AboveFloor(id) => {
                write!(f, "Protected consumer {id} holds more than its floor")
            }
            Malformed::DuplicateBuffer(id) => write!(f, "buffer {id} appears twice"),
            Malformed::BadHolders(id) => {
                write!(
                    f,
                    "buffer {id} has no holder, a repeated holder or an unknown holder"
                )
            }
            Malformed::Overflow => f.write_str("the accounts do not fit in 64 bits"),
            Malformed::OverCapacity => {
                f.write_str("reservations, shared and debt exceed the capacity")
            }
            Malformed::OverrunNotExhausted => {
                f.write_str("overrun while room or Elastic memory is left")
            }
        }
    }
}

impl std::error::Error for Malformed {}

/// `a` is cut before `b`: lower priority first, ties broken by lower id.
pub fn cuts_before(a: &Consumer, b: &Consumer) -> bool {
    a.priority < b.priority || (a.priority == b.priority && a.id < b.id)
}

/// The ledger. Built only by [`Ledger::new`] or [`Ledger::fresh`], changed only
/// by [`Ledger::step`], so it always satisfies the hypotheses of the theorems.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ledger {
    capacity: u64,
    consumers: Vec<Consumer>,
    buffers: Vec<Buffer>,
    debt: u64,
    overrun: u64,
}

impl Ledger {
    /// A ledger in the given state, if it is valid in the sense of the model.
    pub fn new(
        capacity: u64,
        consumers: Vec<Consumer>,
        buffers: Vec<Buffer>,
        debt: u64,
        overrun: u64,
    ) -> Result<Ledger, Malformed> {
        let ledger = Ledger {
            capacity,
            consumers,
            buffers,
            debt,
            overrun,
        };
        ledger.validate()?;
        Ok(ledger)
    }

    /// A ledger before any operation: nothing reserved, shared or owed.
    pub fn fresh(capacity: u64, consumers: Vec<Consumer>) -> Result<Ledger, Malformed> {
        let consumers = consumers
            .into_iter()
            .map(|c| Consumer {
                reservation: 0,
                ..c
            })
            .collect();
        Ledger::new(capacity, consumers, Vec::new(), 0, 0)
    }

    fn validate(&self) -> Result<(), Malformed> {
        for (i, c) in self.consumers.iter().enumerate() {
            if self.consumers[..i].iter().any(|d| d.id == c.id) {
                return Err(Malformed::DuplicateConsumer(c.id));
            }
        }
        for (i, b) in self.buffers.iter().enumerate() {
            if self.buffers[..i].iter().any(|d| d.id == b.id) {
                return Err(Malformed::DuplicateBuffer(b.id));
            }
        }
        for c in &self.consumers {
            match c.kind {
                Class::Elastic if c.floor != 0 => return Err(Malformed::ElasticFloor(c.id)),
                Class::Protected if c.reservation > c.floor => {
                    return Err(Malformed::AboveFloor(c.id));
                }
                _ => {}
            }
        }
        for b in &self.buffers {
            let repeated = b
                .holders
                .iter()
                .enumerate()
                .any(|(i, h)| b.holders[..i].contains(h));
            let unknown = b.holders.iter().any(|h| self.consumer(*h).is_none());
            if b.holders.is_empty() || repeated || unknown {
                return Err(Malformed::BadHolders(b.id));
            }
        }
        let sum = |mut it: Box<dyn Iterator<Item = u64> + '_>| {
            it.try_fold(0u64, |acc, x| acc.checked_add(x))
                .ok_or(Malformed::Overflow)
        };
        let reserved = sum(Box::new(self.consumers.iter().map(|c| c.reservation)))?;
        let shared = sum(Box::new(self.buffers.iter().map(|b| b.size)))?;
        sum(Box::new(self.consumers.iter().map(|c| c.floor)))?;
        let total = reserved
            .checked_add(shared)
            .and_then(|t| t.checked_add(self.debt))
            .ok_or(Malformed::Overflow)?;
        if total > self.capacity {
            return Err(Malformed::OverCapacity);
        }
        if self.overrun > 0 && (self.room() != 0 || self.elastic() != 0) {
            return Err(Malformed::OverrunNotExhausted);
        }
        Ok(())
    }

    pub fn capacity(&self) -> u64 {
        self.capacity
    }

    pub fn consumers(&self) -> &[Consumer] {
        &self.consumers
    }

    /// The shared account.
    pub fn buffers(&self) -> &[Buffer] {
        &self.buffers
    }

    /// Bytes the kernel charges that no consumer claimed.
    pub fn debt(&self) -> u64 {
        self.debt
    }

    /// Debt that did not fit under the capacity: the alarm.
    pub fn overrun(&self) -> u64 {
        self.overrun
    }

    pub fn reserved(&self) -> u64 {
        self.consumers.iter().map(|c| c.reservation).sum()
    }

    pub fn shared(&self) -> u64 {
        self.buffers.iter().map(|b| b.size).sum()
    }

    /// What reclaim could still cut.
    pub fn elastic(&self) -> u64 {
        self.consumers
            .iter()
            .filter(|c| c.kind == Class::Elastic)
            .map(|c| c.reservation)
            .sum()
    }

    pub fn floors(&self) -> u64 {
        self.consumers.iter().map(|c| c.floor).sum()
    }

    pub fn total(&self) -> u64 {
        self.reserved() + self.shared() + self.debt
    }

    pub fn room(&self) -> u64 {
        self.capacity.saturating_sub(self.total())
    }

    pub fn consumer(&self, c: ConsumerId) -> Option<&Consumer> {
        self.consumers.iter().find(|x| x.id == c)
    }

    pub fn buffer(&self, b: BufferId) -> Option<&Buffer> {
        self.buffers.iter().find(|x| x.id == b)
    }

    /// 0 for an unknown consumer.
    pub fn reservation_of(&self, c: ConsumerId) -> u64 {
        self.consumer(c).map_or(0, |x| x.reservation)
    }

    pub fn kind_of(&self, c: ConsumerId) -> Option<Class> {
        self.consumer(c).map(|x| x.kind)
    }

    /// Apply one operation, or say why it is refused. A refused operation
    /// changes nothing.
    pub fn step(&mut self, op: &Op) -> Result<(), Refusal> {
        let next = self.exec(op)?;
        *self = next.absorb();
        Ok(())
    }

    fn exec(&self, op: &Op) -> Result<Ledger, Refusal> {
        match *op {
            Op::Reserve {
                consumer: c,
                bytes: n,
            } => {
                let x = self.consumer(c).ok_or(Refusal::UnknownConsumer)?;
                match x.kind {
                    Class::Elastic => {
                        if n <= self.room() {
                            Ok(self.set_reservation(c, x.reservation + n))
                        } else {
                            Err(Refusal::OverCapacity)
                        }
                    }
                    Class::Protected => {
                        // A sum past u64::MAX is past every floor too.
                        let wanted = match x.reservation.checked_add(n) {
                            Some(w) if w <= x.floor => w,
                            _ => return Err(Refusal::AboveFloor),
                        };
                        let made = self.make_room(n);
                        if n <= made.room() {
                            Ok(made.set_reservation(c, wanted))
                        } else {
                            Err(Refusal::OverCapacity)
                        }
                    }
                }
            }
            Op::Release {
                consumer: c,
                bytes: n,
            } => {
                let x = self.consumer(c).ok_or(Refusal::UnknownConsumer)?;
                if n <= x.reservation {
                    Ok(self.set_reservation(c, x.reservation - n))
                } else {
                    Err(Refusal::ReleaseExceedsReservation)
                }
            }
            Op::Share {
                buffer: b,
                consumer: c,
                size: s,
            } => {
                self.consumer(c).ok_or(Refusal::UnknownConsumer)?;
                match self.buffer(b) {
                    Some(buf) => {
                        if buf.size != s {
                            Err(Refusal::SizeMismatch)
                        } else if buf.holders.contains(&c) {
                            Err(Refusal::AlreadyHolder)
                        } else {
                            let mut next = self.clone();
                            for y in next.buffers.iter_mut().filter(|y| y.id == b) {
                                y.holders.push(c);
                            }
                            Ok(next)
                        }
                    }
                    None => {
                        if s <= self.room() {
                            let mut next = self.clone();
                            next.buffers.push(Buffer {
                                id: b,
                                size: s,
                                holders: vec![c],
                            });
                            Ok(next)
                        } else {
                            Err(Refusal::OverCapacity)
                        }
                    }
                }
            }
            Op::Unshare {
                buffer: b,
                consumer: c,
            } => {
                let buf = self.buffer(b).ok_or(Refusal::UnknownBuffer)?;
                if !buf.holders.contains(&c) {
                    return Err(Refusal::NotHolder);
                }
                let mut next = self.clone();
                if buf.holders == [c] {
                    next.buffers.retain(|y| y.id != b);
                } else {
                    for y in next.buffers.iter_mut().filter(|y| y.id == b) {
                        // Lean's `List.erase` drops the first occurrence only.
                        if let Some(i) = y.holders.iter().position(|h| *h == c) {
                            y.holders.remove(i);
                        }
                    }
                }
                Ok(next)
            }
            Op::GrowDebt { bytes: n } => {
                let mut next = self.make_room(n);
                let fits = n.min(next.room());
                next.debt += fits;
                next.overrun = next
                    .overrun
                    .checked_add(n - fits)
                    .ok_or(Refusal::Overflow)?;
                Ok(next)
            }
            Op::ShrinkDebt { bytes: n } => {
                // When debt + overrun passes u64::MAX it is above every `n`,
                // so stopping the sum at u64::MAX keeps the comparison exact.
                if self.debt.saturating_add(self.overrun) < n {
                    return Err(Refusal::ShrinkExceedsDebt);
                }
                let from_overrun = n.min(self.overrun);
                let mut next = self.clone();
                next.overrun -= from_overrun;
                next.debt = next.debt.saturating_sub(n - from_overrun);
                Ok(next)
            }
            Op::Reclaim { bytes } => Ok(self.reclaim(bytes)),
        }
    }

    fn set_reservation(&self, c: ConsumerId, r: u64) -> Ledger {
        let mut next = self.clone();
        for x in next.consumers.iter_mut().filter(|x| x.id == c) {
            x.reservation = r;
        }
        next
    }

    /// Elastic bytes that reclaim takes before it reaches `c`.
    fn ahead(&self, c: &Consumer) -> u64 {
        self.consumers
            .iter()
            .filter(|v| v.kind == Class::Elastic && cuts_before(v, c))
            .map(|v| v.reservation)
            .sum()
    }

    /// Bytes that reclaim takes from `c` when asked to free `bytes`.
    fn cut(&self, bytes: u64, c: &Consumer) -> u64 {
        if c.kind == Class::Elastic {
            c.reservation.min(bytes.saturating_sub(self.ahead(c)))
        } else {
            0
        }
    }

    /// Free `bytes` by cutting Elastic consumers in cut order.
    fn reclaim(&self, bytes: u64) -> Ledger {
        let mut next = self.clone();
        for (x, c) in next.consumers.iter_mut().zip(&self.consumers) {
            x.reservation = c.reservation - self.cut(bytes, c);
        }
        next
    }

    fn make_room(&self, bytes: u64) -> Ledger {
        let room = self.room();
        if bytes <= room {
            self.clone()
        } else {
            self.reclaim(bytes - room)
        }
    }

    /// Move as much overrun into debt as the free room allows.
    fn absorb(mut self) -> Ledger {
        let moved = self.overrun.min(self.room());
        self.debt += moved;
        self.overrun -= moved;
        self
    }
}
