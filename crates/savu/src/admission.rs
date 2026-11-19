//! Cooperative application admission through the host's DataFusion pool.
//!
//! This is a fixed-budget primitive, not kernel-pressure enforcement. Use the
//! same finite pool in DataFusion and [`admit`]. The caller supplies an upper
//! bound on the value's allocation, including temporary construction memory.
//! Neither the factory nor allocations made through the value are intercepted.
//! DataFusion's infallible `grow`/`resize` paths can bypass a pool's limit.

use std::error::Error;
use std::fmt;
use std::sync::Arc;

use datafusion_execution::memory_pool::{
    MemoryConsumer, MemoryLimit, MemoryPool, MemoryReservation,
};

/// A value and its reservation, released in that order.
///
/// Share `Arc<Admitted<T>>`, not a clone of an inner `Arc<T>`: an escaping inner
/// owner could outlive this reservation. Only shared access is exposed, but
/// interior mutability or cloning can still bypass the declared byte bound.
/// The host must keep all such allocations and owners covered. This type does
/// not measure `T`, enforce its size, or provide automatic growth/reclamation.
#[derive(Debug)]
#[must_use = "keep the admitted owner alive for as long as its allocation is used"]
pub struct Admitted<T> {
    // Rust drops fields in declaration order: never return capacity before T.
    value: T,
    reservation: MemoryReservation,
}

impl<T> Admitted<T> {
    /// Borrow the value without detaching its reservation.
    pub fn get(&self) -> &T {
        &self.value
    }

    /// Bytes reserved, including any unused part of the declared upper bound.
    pub fn reserved(&self) -> usize {
        self.reservation.size()
    }
}

/// Why the factory was not called, or the error it returned after admission.
#[derive(Debug)]
pub enum AdmissionError<E> {
    /// A single admitted allocation bound must fit in `isize::MAX` bytes.
    InvalidSize { bytes: usize },
    /// A supported finite pool limit must fit in `isize::MAX` bytes.
    InvalidLimit { bytes: usize },
    /// The pool must advertise a finite operational limit.
    UnboundedPool,
    /// The underlying pool refused. Its original error and source are retained.
    Reservation(Box<dyn Error + Send + Sync>),
    /// Construction failed; the reservation has already been returned.
    Build(E),
}

impl<E: fmt::Display> fmt::Display for AdmissionError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidSize { bytes } => write!(f, "invalid admission size: {bytes} bytes"),
            Self::InvalidLimit { bytes } => write!(f, "invalid pool limit: {bytes} bytes"),
            Self::UnboundedPool => f.write_str("admission requires a known finite pool limit"),
            Self::Reservation(error) => write!(f, "memory reservation refused: {error}"),
            Self::Build(error) => write!(f, "admitted construction failed: {error}"),
        }
    }
}

impl<E: Error + 'static> Error for AdmissionError<E> {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Reservation(error) => Some(error.as_ref()),
            Self::Build(error) => Some(error),
            _ => None,
        }
    }
}

/// Reserve `bytes` from the host's pool **before** invoking `build`.
///
/// Pass this same pool to DataFusion's runtime. Refusal does not invoke the
/// factory. A factory error or unwinding panic returns the reservation. On
/// success, it stays with the value until the value is destroyed. Consumer
/// registration and error reporting themselves have small unreserved overhead.
///
/// The caller must bound all memory owned by the result and peak construction
/// memory by `bytes`, and must not detach owners or grow through interior
/// mutability beyond that bound. Use fallible allocation inside `build` where
/// available: admission does not guarantee the allocator can satisfy a request.
///
/// This deliberately reuses DataFusion's reservation policy, not the abstract
/// Savu ledger: there are no Protected floors, automatic cuts, kernel checks,
/// remote grants, or claims that returning a reservation frees resident pages.
pub fn admit<T, E>(
    pool: &Arc<dyn MemoryPool>,
    name: impl Into<String>,
    bytes: usize,
    build: impl FnOnce() -> Result<T, E>,
) -> Result<Admitted<T>, AdmissionError<E>> {
    if bytes > isize::MAX as usize || pool.reserved().checked_add(bytes).is_none() {
        return Err(AdmissionError::InvalidSize { bytes });
    }
    match pool.memory_limit() {
        MemoryLimit::Finite(limit) if limit <= isize::MAX as usize => {}
        MemoryLimit::Finite(bytes) => return Err(AdmissionError::InvalidLimit { bytes }),
        _ => return Err(AdmissionError::UnboundedPool),
    }
    let reservation = MemoryConsumer::new(name).register(pool);
    reservation
        .try_grow(bytes)
        .map_err(|error| AdmissionError::Reservation(Box::new(error)))?;
    let value = build().map_err(AdmissionError::Build)?;
    Ok(Admitted { value, reservation })
}
