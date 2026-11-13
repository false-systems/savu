//! The counting allocator, installed for real in this test binary.
//!
//! Other threads of the test harness allocate too, so the checks are lower
//! bounds on how much the counters moved, never exact totals.

use std::alloc::System;
use std::sync::Mutex;

use savu::{CountingAllocator, SETTLE_THRESHOLD, allocator_view};

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator::new(System);

/// The tests measure global counters, so they take turns: one test's large
/// allocation must not land inside another's measurement.
static TURN: Mutex<()> = Mutex::new(());

#[test]
fn counts_allocations_frees_and_ending_threads() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    let start = allocator_view().expect("the counting allocator is installed");
    assert_eq!(start.threshold, SETTLE_THRESHOLD);

    // An allocation above the threshold reaches the global counter at once.
    let big = vec![1u8; 1 << 20];
    let after_alloc = allocator_view().unwrap();
    assert!(after_alloc.allocated - start.allocated >= 1 << 20);

    drop(big);
    let after_free = allocator_view().unwrap();
    assert!(after_free.freed - after_alloc.freed >= 1 << 20);

    // A thread that counts less than the threshold adds it when it ends.
    let small = 1000;
    assert!(small < SETTLE_THRESHOLD as usize);
    let before = allocator_view().unwrap();
    std::thread::spawn(move || {
        let held = vec![1u8; small];
        std::hint::black_box(&held);
    })
    .join()
    .unwrap();
    let after = allocator_view().unwrap();
    assert!(
        after.allocated - before.allocated >= small as u64,
        "the ending thread did not add its {small} allocated bytes"
    );
    assert!(
        after.freed - before.freed >= small as u64,
        "the ending thread did not add its {small} freed bytes"
    );
}

#[test]
fn a_realloc_counts_only_its_change() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    let mut v: Vec<u8> = Vec::with_capacity(SETTLE_THRESHOLD as usize * 4);
    v.push(1);
    let before = allocator_view().unwrap();
    v.reserve_exact(SETTLE_THRESHOLD as usize * 8);
    let after = allocator_view().unwrap();
    // Growing from 4 to 8+ thresholds adds at least 4 thresholds, and far less
    // than the 12 a free-then-allocate count would add.
    let grown = after.allocated - before.allocated;
    assert!(grown >= SETTLE_THRESHOLD * 4, "grew by {grown}");
    assert!(grown < SETTLE_THRESHOLD * 12, "grew by {grown}");
}
