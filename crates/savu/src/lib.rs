//! Savu shows the smoke before the fire: how much memory DataFusion thinks it
//! uses, how much the allocator sees, and how much Linux actually charges.
//!
//! On top of those three views sits a ledger of memory promises, specified and
//! proved in Lean 4 (`spec/`) and implemented here in [`ledger`].

#![deny(unsafe_code)]

pub mod ledger;
pub mod settle;
