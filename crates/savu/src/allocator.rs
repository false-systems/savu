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
//! Each thread counts in its own counter and adds it to a global counter once
//! it reaches [`SETTLE_THRESHOLD`] bytes, or when the thread ends. That is the
//! settlement scheme proved in `spec/Savu/Settle.lean`: the global counters lag
//! the truth by at most the threshold times the number of live threads, in each
//! direction. Lean proves the scheme, not this code: thread-locals, atomics and
//! thread exit are tested here, not proved.

// GlobalAlloc can only be implemented with `unsafe`. This module is the one
// place in the crate that allows it.
#![allow(unsafe_code)]

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use crate::settle::add_local;

/// Bytes a thread may hold before it adds them to the global counter, per
/// direction (allocated, freed).
pub const SETTLE_THRESHOLD: u64 = 64 * 1024;

static ALLOCATED: AtomicU64 = AtomicU64::new(0);
static FREED: AtomicU64 = AtomicU64::new(0);
/// Threads whose own counters may hold bytes not yet added to the global ones.
static THREADS: AtomicU64 = AtomicU64::new(0);
/// Set by the first allocation a [`CountingAllocator`] serves.
static INSTALLED: AtomicBool = AtomicBool::new(false);

/// A thread's own counters. Dropping them, when the thread ends, adds what
/// they hold to the global counters: the `exit` event of the model.
struct Local {
    registered: Cell<bool>,
    allocated: Cell<u64>,
    freed: Cell<u64>,
}

impl Drop for Local {
    fn drop(&mut self) {
        ALLOCATED.fetch_add(self.allocated.replace(0), Ordering::Relaxed);
        FREED.fetch_add(self.freed.replace(0), Ordering::Relaxed);
        if self.registered.get() {
            THREADS.fetch_sub(1, Ordering::Relaxed);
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
    fn global(self) -> &'static AtomicU64 {
        match self {
            Direction::Allocated => &ALLOCATED,
            Direction::Freed => &FREED,
        }
    }
}

/// Count `bytes` in the given direction. Never allocates and never panics.
#[inline]
fn record(bytes: u64, direction: Direction) {
    // An allocation made while this thread is already counting, for example by
    // the runtime registering the destructor of `LOCAL` on first use, goes
    // straight to the global counter instead of re-entering `LOCAL`.
    let entered = BUSY.try_with(|busy| !busy.replace(true)).unwrap_or(false);
    if !entered {
        direction.global().fetch_add(bytes, Ordering::Relaxed);
        return;
    }
    let counted = LOCAL
        .try_with(|local| {
            if !local.registered.replace(true) {
                THREADS.fetch_add(1, Ordering::Relaxed);
            }
            let cell = match direction {
                Direction::Allocated => &local.allocated,
                Direction::Freed => &local.freed,
            };
            let (held, flushed) = add_local(SETTLE_THRESHOLD, cell.get(), bytes);
            cell.set(held);
            if flushed > 0 {
                direction.global().fetch_add(flushed, Ordering::Relaxed);
            }
        })
        .is_ok();
    if !counted {
        // The thread is ending and its counters are already gone.
        direction.global().fetch_add(bytes, Ordering::Relaxed);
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

/// What the allocator has counted, as of the last flushes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AllocatorView {
    /// Bytes allocated since the start, as far as threads have flushed them.
    /// A realloc counts only its growth.
    pub allocated: u64,
    /// Bytes freed since the start, as far as threads have flushed them. A
    /// realloc counts only its shrinkage.
    pub freed: u64,
    /// Threads whose own counters may still hold bytes.
    pub threads: u64,
    /// Bytes each such thread may hold per direction.
    pub threshold: u64,
}

impl AllocatorView {
    /// Bytes in use: allocated minus freed. It can be briefly negative when one
    /// thread has flushed a free before another flushed the allocation.
    pub fn in_use(&self) -> i64 {
        // Two's complement: exact for any difference below 2^63 bytes.
        self.allocated.wrapping_sub(self.freed) as i64
    }

    /// How far `in_use` can be from the truth, in either direction: the
    /// threshold times the threads still holding bytes.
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
    Some(AllocatorView {
        allocated: ALLOCATED.load(Ordering::Relaxed),
        freed: FREED.load(Ordering::Relaxed),
        threads: THREADS.load(Ordering::Relaxed),
        threshold: SETTLE_THRESHOLD,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn in_use_can_be_briefly_negative() {
        let view = AllocatorView {
            allocated: 100,
            freed: 160,
            threads: 2,
            threshold: 64,
        };
        assert_eq!(view.in_use(), -60);
    }

    #[test]
    fn the_bound_is_threshold_times_threads() {
        let view = AllocatorView {
            allocated: 0,
            freed: 0,
            threads: 3,
            threshold: SETTLE_THRESHOLD,
        };
        assert_eq!(view.unsettled_bound(), 3 * 64 * 1024);
    }
}
