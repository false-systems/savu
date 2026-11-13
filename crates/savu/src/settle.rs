//! Settling per-thread counters into one global counter.
//!
//! A pure copy of the Lean model in `spec/Savu/Settle.lean`, where
//! `settle_exact` and `settle_bound` are proved. The counting allocator calls
//! [`add_local`], the same step the model uses.

/// One thread's counter after it records `bytes`: the amount it still holds,
/// and the amount it flushes to the global counter.
///
/// Expects `held + bytes` to fit in `u64`. In the allocator `held` is below the
/// threshold and `bytes` below `isize::MAX`, so it always does.
#[inline]
pub fn add_local(threshold: u64, held: u64, bytes: u64) -> (u64, u64) {
    let sum = held + bytes;
    if threshold <= sum { (0, sum) } else { (sum, 0) }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settle {
    pub threshold: u64,
    pub global: u64,
    /// One counter per thread.
    pub locals: Vec<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// A thread records `bytes`.
    Add { thread: usize, bytes: u64 },
    /// A thread ends and flushes what it holds.
    Exit { thread: usize },
}

impl Settle {
    pub fn init(threshold: u64, threads: usize) -> Settle {
        Settle {
            threshold,
            global: 0,
            locals: vec![0; threads],
        }
    }

    /// An event for a thread outside the counters changes nothing.
    pub fn apply(&mut self, event: &Event) {
        match *event {
            Event::Add { thread, bytes } => {
                if let Some(held) = self.locals.get_mut(thread) {
                    let (kept, flushed) = add_local(self.threshold, *held, bytes);
                    *held = kept;
                    self.global += flushed;
                }
            }
            Event::Exit { thread } => {
                if let Some(held) = self.locals.get_mut(thread) {
                    self.global += *held;
                    *held = 0;
                }
            }
        }
    }

    pub fn run(&mut self, events: &[Event]) {
        for e in events {
            self.apply(e);
        }
    }
}

/// The true total: every byte any thread recorded.
pub fn added(events: &[Event]) -> u64 {
    events
        .iter()
        .map(|e| match *e {
            Event::Add { bytes, .. } => bytes,
            Event::Exit { .. } => 0,
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flushes_exactly_at_the_threshold() {
        assert_eq!(add_local(10, 9, 0), (9, 0));
        assert_eq!(add_local(10, 9, 1), (0, 10));
        assert_eq!(add_local(0, 0, 0), (0, 0));
    }

    #[test]
    fn global_plus_locals_is_the_true_total() {
        let events = [
            Event::Add {
                thread: 0,
                bytes: 6,
            },
            Event::Add {
                thread: 1,
                bytes: 3,
            },
            Event::Add {
                thread: 0,
                bytes: 4,
            },
            Event::Add {
                thread: 1,
                bytes: 30,
            },
            Event::Add {
                thread: 1,
                bytes: 2,
            },
            Event::Exit { thread: 1 },
        ];
        let mut s = Settle::init(10, 2);
        s.run(&events);
        assert_eq!(s.global + s.locals.iter().sum::<u64>(), added(&events));
        assert!(s.locals.iter().sum::<u64>() <= s.threshold * s.locals.len() as u64);
    }
}
