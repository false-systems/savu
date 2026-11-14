//! A host program that installs the counting allocator and prints a snapshot
//! every second while it grows: some memory the pool is told about, some it is
//! not.
//!
//! Run it on Linux with the kernel's view:
//! `cargo run --example watch --features linux -- 10`

use std::alloc::System;
use std::sync::Arc;
use std::time::Duration;

use datafusion_execution::memory_pool::{GreedyMemoryPool, MemoryConsumer, MemoryPool};
use savu::{CountingAllocator, snapshot};

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator::new(System);

const MIB: usize = 1024 * 1024;

fn main() {
    let ticks: u32 = std::env::args()
        .nth(1)
        .and_then(|a| a.parse().ok())
        .unwrap_or(10);
    let pool: Arc<dyn MemoryPool> = Arc::new(GreedyMemoryPool::new(256 * MIB));
    let reservation = MemoryConsumer::new("watch").register(&pool);

    let mut told = Vec::new();
    let mut untold = Vec::new();
    for _ in 0..ticks {
        println!("{}", snapshot(&pool, None));
        // 8 MiB the pool is told about, 4 MiB it is not. Filled with ones, so
        // the kernel charges every page.
        reservation.grow(8 * MIB);
        told.push(vec![1u8; 8 * MIB]);
        untold.push(vec![1u8; 4 * MIB]);
        std::thread::sleep(Duration::from_secs(1));
    }
    println!("{}", snapshot(&pool, None));
}
