//! The allocator's view: a counting allocator that wraps another one.
//!
//! The library provides [`CountingAllocator`]; the host binary installs it:
//!
//! ```ignore
//! #[global_allocator]
//! static ALLOCATOR: savu::CountingAllocator = savu::CountingAllocator::new(std::alloc::System);
//! ```
//!
//! It wraps any allocator, so a host that uses jemalloc can keep it:
//! `CountingAllocator<Jemalloc>`.
//!
//! Each thread counts in its own counters, one for bytes allocated and one for
//! bytes freed. It settles a counter into one global count, allocated minus
//! freed, once that counter reaches [`SETTLE_THRESHOLD`] bytes, and settles
//! both when the thread ends. That is the settlement scheme proved in
//! `spec/Savu/Settle.lean`, once per direction: the global count differs from
//! the truth by less than the threshold for each thread that holds bytes.
//!
//! A reading loads the global count once, so it describes one moment. Two more
//! counters that only grow, threads started and threads ended, bound how many
//! threads held bytes at that moment.
//!
//! Lean proves the scheme, not this code: thread-locals, atomics, thread exit
//! and reading while other threads settle are tested here, not proved.

// GlobalAlloc can only be implemented with `unsafe`. This module is the one
// place in the crate that allows it.
#![allow(unsafe_code)]

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};

use crate::settle::add_local;

/// Bytes a thread may hold before it settles them, per direction (allocated,
/// freed).
pub const SETTLE_THRESHOLD: u64 = 64 * 1024;

/// The process-wide counters.
///
/// Every access is `SeqCst`, so the three counters change in one order that
/// every thread agrees on; [`Counters::read`] relies on it. A thread touches
/// them once per [`SETTLE_THRESHOLD`] bytes at most, so the cost does not
/// matter.
struct Counters {
    /// Bytes allocated minus bytes freed, as far as threads have settled them.
    net: AtomicI64,
    /// Threads that started counting in their own counters.
    started: AtomicU64,
    /// Threads that settled their own counters for the last time.
    ended: AtomicU64,
}

impl Counters {
    const fn new() -> Self {
        Counters {
            net: AtomicI64::new(0),
            started: AtomicU64::new(0),
            ended: AtomicU64::new(0),
        }
    }

    /// A thread is about to hold bytes in its own counters.
    fn start(&self) {
        self.started.fetch_add(1, Ordering::SeqCst);
    }

    /// Add `bytes` to the net count: negative for frees. Wraps on overflow
    /// instead of panicking.
    fn settle(&self, bytes: i64) {
        self.net.fetch_add(bytes, Ordering::SeqCst);
    }

    /// A thread settles what it holds for the last time.
    /// `pause` permits a test reading between the two atomic updates.
    fn end(&self, bytes: i64, pause: impl FnOnce()) {
        // Settle first: until `ended` counts this thread, a reading still
        // allows for the bytes it holds.
        self.settle(bytes);
        pause();
        self.ended.fetch_add(1, Ordering::SeqCst);
    }

    /// The net count, and at least the number of threads that held unsettled
    /// bytes when it was loaded. `pause` runs between the loads: it does
    /// nothing outside tests, which use it to put other threads' steps there.
    fn read(&self, mut pause: impl FnMut()) -> (i64, u64) {
        // A thread holds bytes when `net` is loaded only if it started before
        // and had not ended. `ended`, loaded earlier, is at most the threads
        // ended by then; `started`, loaded later, at least the threads started
        // by then. Their difference counts every such thread, perhaps more.
        let ended = self.ended.load(Ordering::SeqCst);
        pause();
        let net = self.net.load(Ordering::SeqCst);
        pause();
        let started = self.started.load(Ordering::SeqCst);
        (net, started.saturating_sub(ended))
    }
}

static COUNTERS: Counters = Counters::new();
/// Set by the first allocation a [`CountingAllocator`] serves.
static INSTALLED: AtomicBool = AtomicBool::new(false);

/// A thread's own counters. Dropping them, when the thread ends, settles what
/// they hold: the `exit` event of the model.
struct Local {
    registered: Cell<bool>,
    allocated: Cell<u64>,
    freed: Cell<u64>,
}

impl Drop for Local {
    fn drop(&mut self) {
        // A thread holds bytes only after it registered.
        if self.registered.get() {
            let allocated = Direction::Allocated.signed(self.allocated.replace(0));
            let freed = Direction::Freed.signed(self.freed.replace(0));
            COUNTERS.end(allocated.wrapping_add(freed), || {});
        }
    }
}

thread_local! {
    /// Set while this thread is inside the bookkeeping. It has no destructor,
    /// so it can be read at any time, even while the thread ends.
    static BUSY: Cell<bool> = const { Cell::new(false) };
    static LOCAL: Local = const {
        Local { registered: Cell::new(false), allocated: Cell::new(0), freed: Cell::new(0) }
    };
}

#[derive(Clone, Copy)]
enum Direction {
    Allocated,
    Freed,
}

impl Direction {
    /// `bytes` as a change to the net count. It fits: no allocation comes near
    /// `i64::MAX` bytes.
    fn signed(self, bytes: u64) -> i64 {
        match self {
            Direction::Allocated => bytes as i64,
            Direction::Freed => (bytes as i64).wrapping_neg(),
        }
    }
}

/// Count `bytes` in the given direction. Never allocates and never panics.
#[inline]
fn record(bytes: u64, direction: Direction) {
    // An allocation made while this thread is already counting, for example by
    // the runtime registering the destructor of `LOCAL` on first use, is
    // settled at once instead of re-entering `LOCAL`.
    let entered = BUSY.try_with(|busy| !busy.replace(true)).unwrap_or(false);
    if !entered {
        COUNTERS.settle(direction.signed(bytes));
        return;
    }
    let counted = LOCAL
        .try_with(|local| {
            // Count the thread before it holds any bytes.
            if !local.registered.replace(true) {
                COUNTERS.start();
            }
            let cell = match direction {
                Direction::Allocated => &local.allocated,
                Direction::Freed => &local.freed,
            };
            let (held, settled) = add_local(SETTLE_THRESHOLD, cell.get(), bytes);
            cell.set(held);
            if settled > 0 {
                COUNTERS.settle(direction.signed(settled));
            }
        })
        .is_ok();
    if !counted {
        // The thread is ending and its counters are already gone.
        COUNTERS.settle(direction.signed(bytes));
    }
    let _ = BUSY.try_with(|busy| busy.set(false));
}

#[inline]
fn mark_installed() {
    if !INSTALLED.load(Ordering::Relaxed) {
        INSTALLED.store(true, Ordering::Relaxed);
    }
}

/// An allocator that counts the bytes it hands out and takes back, and passes
/// every call on to `A`.
pub struct CountingAllocator<A = System> {
    inner: A,
}

impl<A> CountingAllocator<A> {
    pub const fn new(inner: A) -> Self {
        CountingAllocator { inner }
    }
}

// SAFETY: every method passes its arguments unchanged to `A`, which upholds the
// GlobalAlloc contract, and returns `A`'s result unchanged. Counting touches
// only atomics and thread-locals: it never allocates, never panics and never
// unwinds.
unsafe impl<A: GlobalAlloc> GlobalAlloc for CountingAllocator<A> {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: the caller upholds `alloc`'s contract for `layout`; it is
        // passed on as is.
        let ptr = unsafe { self.inner.alloc(layout) };
        if !ptr.is_null() {
            mark_installed();
            record(layout.size() as u64, Direction::Allocated);
        }
        ptr
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // SAFETY: the caller upholds `alloc_zeroed`'s contract for `layout`; it
        // is passed on as is.
        let ptr = unsafe { self.inner.alloc_zeroed(layout) };
        if !ptr.is_null() {
            mark_installed();
            record(layout.size() as u64, Direction::Allocated);
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: the caller guarantees `ptr` came from this allocator, which
        // means from `A`, with this `layout`.
        unsafe { self.inner.dealloc(ptr, layout) };
        record(layout.size() as u64, Direction::Freed);
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // SAFETY: the caller guarantees `ptr` came from this allocator (from
        // `A`) with `layout`, and that `new_size` is valid for it.
        let new_ptr = unsafe { self.inner.realloc(ptr, layout, new_size) };
        if !new_ptr.is_null() {
            // A realloc counts only its change in size.
            let old = layout.size() as u64;
            let new = new_size as u64;
            if new >= old {
                record(new - old, Direction::Allocated);
            } else {
                record(old - new, Direction::Freed);
            }
        }
        new_ptr
    }
}

/// What the allocator had counted at one moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AllocatorView {
    /// Bytes allocated minus bytes freed, as far as threads had settled them. A
    /// realloc counts only its change in size. It can be briefly negative: one
    /// thread can settle a free before another settles the allocation.
    pub in_use: i64,
    /// At least the number of threads that held unsettled bytes at that moment.
    pub threads: u64,
    /// Each such thread held less than this many bytes in each direction.
    pub threshold: u64,
}

impl AllocatorView {
    /// How far `in_use` can be from the bytes really in use at that moment, in
    /// either direction: the threshold times the threads holding bytes.
    pub fn unsettled_bound(&self) -> u64 {
        self.threshold.saturating_mul(self.threads)
    }
}

/// The allocator's view, or `None` while no [`CountingAllocator`] has served an
/// allocation in this process, which means none is installed.
pub fn allocator_view() -> Option<AllocatorView> {
    if !INSTALLED.load(Ordering::Relaxed) {
        return None;
    }
    let (in_use, threads) = COUNTERS.read(|| {});
    Some(AllocatorView {
        in_use,
        threads,
        threshold: SETTLE_THRESHOLD,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bound_is_threshold_times_threads() {
        let view = AllocatorView {
            in_use: 0,
            threads: 3,
            threshold: SETTLE_THRESHOLD,
        };
        assert_eq!(view.unsettled_bound(), 3 * 64 * 1024);
    }

    /// One thread's step on the counters, the way `record` and `Local::drop`
    /// take it.
    #[derive(Clone, Copy, Debug)]
    enum Step {
        /// Its first count: it is counted as started.
        Start(usize),
        /// It counts bytes in its own counters without settling them; negative
        /// for frees.
        Hold(usize, i64),
        /// It settles what it holds.
        Settle(usize),
        /// It ends, settling what it holds.
        End(usize),
    }

    fn take(counters: &Counters, held: &mut [i64; 2], step: Step) {
        match step {
            Step::Start(t) => {
                assert_eq!(held[t], 0, "thread {t} held bytes before it started");
                counters.start();
            }
            Step::Hold(t, bytes) => held[t] += bytes,
            Step::Settle(t) => counters.settle(std::mem::take(&mut held[t])),
            Step::End(t) => counters.end(std::mem::take(&mut held[t]), || {}),
        }
    }

    /// Run `steps` with a reading placed at every pair of points in them:
    /// before the reading, during each of its two pauses, and after. Each
    /// reading must be within its bound of the bytes really in use when it
    /// loaded the net count.
    fn every_interleaving_keeps_the_bound(steps: &[Step]) {
        let t = SETTLE_THRESHOLD as i64;
        let n = steps.len();
        for a in 0..=n {
            for b in a..=n {
                for c in b..=n {
                    let counters = Counters::new();
                    let mut held = [0i64; 2];
                    for &step in &steps[..a] {
                        take(&counters, &mut held, step);
                    }
                    let mut pauses = 0;
                    let mut truth = None;
                    let (in_use, threads) = counters.read(|| {
                        let range = if pauses == 0 { a..b } else { b..c };
                        for &step in &steps[range] {
                            take(&counters, &mut held, step);
                        }
                        if pauses == 0 {
                            // The net count is loaded right after this pause.
                            let net = counters.net.load(Ordering::SeqCst);
                            truth = Some(net + held.iter().sum::<i64>());
                        }
                        pauses += 1;
                    });
                    let truth = truth.unwrap();
                    assert!(
                        (truth - in_use).abs() <= t * threads as i64,
                        "steps {steps:?} split at {a}, {b}, {c}: in use {truth}, \
                         reading {in_use}, {threads} threads"
                    );
                }
            }
        }
    }

    #[test]
    fn a_thread_ending_mid_reading_is_allowed_for() {
        let t = SETTLE_THRESHOLD as i64;
        every_interleaving_keeps_the_bound(&[Step::Start(0), Step::Hold(0, t - 1), Step::End(0)]);
        every_interleaving_keeps_the_bound(&[
            Step::Start(0),
            Step::Hold(0, -(t - 1)),
            Step::End(0),
        ]);
    }

    #[test]
    fn a_reading_during_thread_exit_keeps_the_bound() {
        for bytes in [SETTLE_THRESHOLD as i64 - 1, -(SETTLE_THRESHOLD as i64 - 1)] {
            let counters = Counters::new();
            counters.start();
            // This thread owns `bytes` of unsettled accounting. A read while
            // it exits must include those bytes or still allow for the thread.
            counters.end(bytes, || {
                let (net, threads) = counters.read(|| {});
                assert!(
                    (bytes - net).unsigned_abs() <= SETTLE_THRESHOLD * threads,
                    "exit lost {bytes} bytes: net {net}, threads {threads}"
                );
            });
            assert_eq!(counters.read(|| {}), (bytes, 0));
        }
    }

    #[test]
    fn threads_starting_settling_and_ending_mid_reading_are_allowed_for() {
        let t = SETTLE_THRESHOLD as i64;
        every_interleaving_keeps_the_bound(&[
            Step::Start(0),
            Step::Hold(0, t - 1),
            Step::Start(1),
            Step::Hold(1, -(t - 1)),
            Step::Settle(0),
            Step::Hold(0, t - 1),
            Step::End(1),
            Step::Hold(0, -(2 * t - 2)),
            Step::End(0),
        ]);
    }
}
