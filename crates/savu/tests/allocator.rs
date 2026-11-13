//! The counting allocator, installed for real in this test binary.
//!
//! The test harness allocates too, so each check allows for both readings'
//! bounds and a margin, and uses sizes far above them.

use std::alloc::System;
use std::sync::Mutex;

use savu::{AllocatorView, CountingAllocator, SETTLE_THRESHOLD, allocator_view};

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator::new(System);

/// The tests measure global counters, so they take turns: one test's large
/// allocation must not land inside another's measurement.
static TURN: Mutex<()> = Mutex::new(());

/// Bytes the test harness may allocate or free during a measurement.
const MARGIN: i64 = 256 << 10;

const MIB: i64 = 1 << 20;

/// How far apart two readings may be from what happened between them.
fn slack(before: &AllocatorView, after: &AllocatorView) -> i64 {
    (before.unsettled_bound() + after.unsettled_bound()) as i64 + MARGIN
}

#[test]
fn counts_allocations_and_frees() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    let start = allocator_view().expect("the counting allocator is installed");
    assert_eq!(start.threshold, SETTLE_THRESHOLD);

    let big: Vec<u8> = Vec::with_capacity(16 * MIB as usize);
    std::hint::black_box(&big);
    let allocated = allocator_view().unwrap();
    let grown = allocated.in_use - start.in_use;
    assert!(
        (grown - 16 * MIB).abs() <= slack(&start, &allocated),
        "grew by {grown}"
    );

    drop(big);
    let freed = allocator_view().unwrap();
    let shrunk = allocated.in_use - freed.in_use;
    assert!(
        (shrunk - 16 * MIB).abs() <= slack(&allocated, &freed),
        "shrank by {shrunk}"
    );
}

#[test]
fn ending_threads_settle_what_they_hold() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    // Each thread allocates, or frees, less than the threshold: it holds the
    // bytes in its own counters until it ends.
    const THREADS: usize = 64;
    const SIZE: usize = 60 << 10;
    assert!(SIZE < SETTLE_THRESHOLD as usize);
    let total = (THREADS * SIZE) as i64;

    let start = allocator_view().unwrap();
    let blocks: Vec<Vec<u8>> = (0..THREADS)
        .map(|_| {
            std::thread::spawn(|| Vec::<u8>::with_capacity(SIZE))
                .join()
                .unwrap()
        })
        .collect();
    let allocated = allocator_view().unwrap();
    let grown = allocated.in_use - start.in_use;
    assert!(
        (grown - total).abs() <= slack(&start, &allocated),
        "ending threads did not settle their allocations: grew by {grown}, not {total}"
    );

    for block in blocks {
        std::thread::spawn(move || drop(block)).join().unwrap();
    }
    let freed = allocator_view().unwrap();
    let shrunk = allocated.in_use - freed.in_use;
    assert!(
        (shrunk - total).abs() <= slack(&allocated, &freed),
        "ending threads did not settle their frees: shrank by {shrunk}, not {total}"
    );
}

#[test]
fn a_realloc_counts_its_change_in_size() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    let mut v: Vec<u8> = Vec::with_capacity(4 * MIB as usize);
    v.push(1);

    let start = allocator_view().unwrap();
    v.reserve_exact(12 * MIB as usize); // capacity 4 MiB -> 12 MiB + 1
    let grown_view = allocator_view().unwrap();
    let grown = grown_view.in_use - start.in_use;
    assert!(
        (grown - 8 * MIB).abs() <= slack(&start, &grown_view),
        "grew by {grown}"
    );

    v.shrink_to(2 * MIB as usize); // capacity 12 MiB + 1 -> 2 MiB
    let shrunk_view = allocator_view().unwrap();
    let shrunk = grown_view.in_use - shrunk_view.in_use;
    assert!(
        (shrunk - 10 * MIB).abs() <= slack(&grown_view, &shrunk_view),
        "shrank by {shrunk}"
    );
}

#[test]
fn a_reading_stays_within_its_bound_while_other_threads_churn() {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::{Duration, Instant};

    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    // Nothing else frees memory while this test holds its turn, so bytes really
    // in use stay at or above where they start. A reading below that, minus
    // both readings' bounds and the margin, has broken its bound.
    let start = allocator_view().unwrap();
    let stop = Arc::new(AtomicBool::new(false));
    let worker = {
        let stop = Arc::clone(&stop);
        std::thread::spawn(move || {
            while !stop.load(Ordering::Relaxed) {
                let block: Vec<u8> = Vec::with_capacity(MIB as usize);
                std::hint::black_box(&block);
            }
        })
    };

    let deadline = Instant::now() + Duration::from_secs(2);
    let mut broken = None;
    let mut readings = 0u64;
    while broken.is_none() && Instant::now() < deadline {
        let view = allocator_view().unwrap();
        readings += 1;
        if view.in_use < start.in_use - slack(&start, &view) {
            broken = Some(view);
        }
    }
    stop.store(true, Ordering::Relaxed);
    worker.join().unwrap();
    assert_eq!(
        broken, None,
        "a reading broke its bound ({readings} readings, starting from {start:?})"
    );
}
