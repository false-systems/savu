//! Exercise the reader with the allocator the process actually uses.

use std::sync::Arc;

use datafusion_execution::memory_pool::{GreedyMemoryPool, MemoryConsumer, MemoryPool};
use savu::{AllocatorStats, CountingAllocator, JemallocStats, allocator_view, snapshot};

#[global_allocator]
static ALLOCATOR: CountingAllocator<tikv_jemallocator::Jemalloc> =
    CountingAllocator::new(tikv_jemallocator::Jemalloc);

const SIZE: usize = 32 << 20;

fn main() {
    let pool: Arc<dyn MemoryPool> = Arc::new(GreedyMemoryPool::new(SIZE));
    let reservation = MemoryConsumer::new("jemalloc-test").register(&pool);

    // Refresh once before the baseline, so reader initialization is not
    // mistaken for the allocation under test.
    let _ = JemallocStats.read();
    let before = JemallocStats.read().allocated.expect("jemalloc allocated");
    let counted_before = allocator_view().expect("counting allocator installed");
    let block = vec![0xA5u8; SIZE];
    std::hint::black_box(&block);
    let counted_live = allocator_view().unwrap();
    let live = JemallocStats.read().allocated.expect("jemalloc allocated");
    assert!(
        live >= before + SIZE as u64,
        "jemalloc did not see the live block: {before} -> {live}"
    );
    let bound =
        i128::from(counted_before.unsettled_bound()) + i128::from(counted_live.unsettled_bound());
    assert!(
        (i128::from(counted_live.in_use) - i128::from(counted_before.in_use) - SIZE as i128).abs()
            <= bound
    );

    drop(block);
    let freed = JemallocStats.read().allocated.expect("jemalloc allocated");
    assert!(
        freed <= live - SIZE as u64,
        "jemalloc did not see the free: {live} -> {freed}"
    );

    // Read the public snapshot with a real pool and real allocator source.
    // Reservations are deliberately distinct from allocator usage.
    reservation.try_grow(SIZE / 2).unwrap();
    let snap = snapshot(&pool, Some(&JemallocStats));
    assert_eq!(snap.pool.reserved, (SIZE / 2) as u64);
    let held = snap.held.expect("allocator source present");
    assert!(held.fragmentation().is_some());
    assert!(held.held().is_some());
    #[cfg(all(feature = "linux", target_os = "linux"))]
    {
        let kernel = snap.kernel.as_ref().expect("real cgroup v2 accounting");
        assert!(kernel.current > 0);
        let debt = snap.debt().expect("all required views are present");
        assert_eq!(debt.fragmentation, held.fragmentation());
        assert_eq!(debt.held_by_allocator, held.held());
        assert!(debt.unexplained.is_some());
    }
    println!("jemalloc allocated bytes: before={before}, live={live}, freed={freed}");
    println!("{snap}");
}
