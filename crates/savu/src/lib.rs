//! Savu shows the smoke before the fire: how much memory DataFusion thinks it
//! uses, how much the allocator sees, and how much Linux actually charges.
//!
//! - [`snapshot`] reads the three views sequentially and computes the debt
//!   between them.
//! - [`CountingAllocator`] is the allocator's view; the host installs it with
//!   `#[global_allocator]`.
//! - [`AllocatorStats`] is an optional source of the allocator's own figures,
//!   so the debt splits into fragmentation, memory the allocator holds, and
//!   what is left unexplained. [`JemallocStats`]
//!   reads jemalloc's, with the `jemalloc` feature.
//! - [`cgroup`] is the kernel's view, read on Linux with the `linux` feature.
//! - [`ledger`] is the ledger of memory promises, specified and proved in Lean
//!   4 (`spec/`) and implemented here. It decides; nothing acts on it yet.
//! - [`admit`] reserves from the host's DataFusion pool before constructing an
//!   application value, and keeps the reservation with its owner. This is
//!   cooperative fixed-budget admission, not kernel-pressure enforcement.
//! - [`admit_with_completion`] reserves work and output together so encoding
//!   can proceed even when the pool has no remaining capacity.
//! - [`PressureGuard`] separately admits bounded physical growth using fresh
//!   cgroup headroom and shared in-flight promises. Hosts must wire it into all
//!   growth paths. [`PressurePool`] wraps DataFusion's logical pool to check each
//!   fallible reservation growth, not arbitrary unreserved allocations.
//! - [`PressureGuard::reserve_until`] lets a blocking host recheck after permit
//!   returns and optionally release disposable scratch on a fresh refusal.

#![deny(unsafe_code)]

mod admission;
pub mod allocator;
pub mod cgroup;
mod held;
pub mod ledger;
mod pressure;
pub mod settle;
mod snapshot;

pub use admission::{
    AdmissionError, AdmissionPanic, Admitted, CompletionPermit, admit, admit_with_completion,
};
pub use allocator::{AllocatorView, CountingAllocator, SETTLE_THRESHOLD, allocator_view};
#[cfg(feature = "jemalloc")]
pub use held::JemallocStats;
pub use held::{AllocatorHeld, AllocatorStats};
pub use pressure::{
    GrowthPermit, PressureError, PressureGuard, PressurePool, PressureStatus, RecheckError,
    RecheckPolicy,
};
pub use snapshot::{Debt, PoolLimit, PoolView, Snapshot, snapshot};
