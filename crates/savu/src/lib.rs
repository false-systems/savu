//! Savu shows the smoke before the fire: how much memory DataFusion thinks it
//! uses, how much the allocator sees, and how much Linux actually charges.
//!
//! - [`snapshot`] reads all three views at one moment and computes the debt
//!   between them.
//! - [`CountingAllocator`] is the allocator's view; the host installs it with
//!   `#[global_allocator]`.
//! - [`cgroup`] is the kernel's view, read on Linux with the `linux` feature.
//! - [`ledger`] is the ledger of memory promises, specified and proved in Lean
//!   4 (`spec/`) and implemented here. It decides; nothing acts on it yet.

#![deny(unsafe_code)]

pub mod allocator;
pub mod cgroup;
pub mod ledger;
pub mod settle;
mod snapshot;

pub use allocator::{AllocatorView, CountingAllocator, SETTLE_THRESHOLD, allocator_view};
pub use snapshot::{Debt, PoolLimit, PoolView, Snapshot, snapshot};
