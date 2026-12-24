//! Single-threaded executable only. Account requested layouts, not RSS.
//! A successful realloc replaces the old layout in one accounting step.
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

struct Meter;
#[global_allocator]
static ALLOCATOR: Meter = Meter;
static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

fn add(bytes: usize) {
    PEAK.fetch_max(LIVE.fetch_add(bytes, SeqCst).wrapping_add(bytes), SeqCst);
}

// SAFETY: all pointers and layouts are forwarded unchanged to System.
// The bookkeeping performs no allocation, logging, locking or unwinding.
unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc(layout) };
        if !p.is_null() {
            add(layout.size());
        }
        p
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc_zeroed(layout) };
        if !p.is_null() {
            add(layout.size());
        }
        p
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) };
        LIVE.fetch_sub(layout.size(), SeqCst);
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        let p = unsafe { System.realloc(ptr, layout, size) };
        if !p.is_null() {
            LIVE.fetch_sub(layout.size(), SeqCst);
            add(size);
        }
        p
    }
}

pub fn live() -> usize {
    LIVE.load(SeqCst)
}
pub fn reset_peak() -> usize {
    let base = live();
    PEAK.store(base, SeqCst);
    base
}
pub fn peak() -> usize {
    PEAK.load(SeqCst)
}
