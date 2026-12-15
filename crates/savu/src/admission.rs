//! Cooperative application admission through the host's DataFusion pool.
//!
//! This is a fixed-budget primitive, not kernel-pressure enforcement. Use the
//! same finite pool in DataFusion and [`admit`]. The caller supplies an upper
//! bound on the value's allocation, including temporary construction memory.
//! Neither the factory nor allocations made through the value are intercepted.
//! DataFusion's infallible `grow`/`resize` paths can bypass a pool's limit.

use std::any::Any;
use std::error::Error;
use std::fmt;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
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

/// An unwinding factory panic, with its original payload and reservation.
///
/// A caller catching the panic can downcast to this type, then use [`Admitted::get`]
/// to inspect the original payload. Drop it to return the reserved capacity.
pub type AdmissionPanic = Admitted<Box<dyn Any + Send>>;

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
    /// Construction failed; the error may own partial allocations, so its
    /// reservation stays attached until the error is destroyed.
    Build(Admitted<E>),
}

impl<E: fmt::Display> fmt::Display for AdmissionError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidSize { bytes } => write!(f, "invalid admission size: {bytes} bytes"),
            Self::InvalidLimit { bytes } => write!(f, "invalid pool limit: {bytes} bytes"),
            Self::UnboundedPool => f.write_str("admission requires a known finite pool limit"),
            Self::Reservation(error) => write!(f, "memory reservation refused: {error}"),
            Self::Build(error) => write!(f, "admitted construction failed: {}", error.get()),
        }
    }
}

impl<E: Error + 'static> Error for AdmissionError<E> {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Reservation(error) => Some(error.as_ref()),
            Self::Build(error) => Some(error.get()),
            _ => None,
        }
    }
}

/// Reserve `bytes` from the host's pool **before** invoking `build`.
///
/// Pass this same pool to DataFusion's runtime. Refusal does not invoke the
/// factory. The reservation stays with the returned value or construction error
/// until that owner is destroyed. An unwinding panic resumes with an
/// [`AdmissionPanic`] payload retaining both the original payload and reservation.
/// Consumer registration and error/panic reporting have small unreserved overhead.
///
/// The caller must bound all memory owned by the result and peak construction
/// memory by `bytes`, and must not detach owners or grow through interior
/// mutability beyond that bound. Use fallible allocation inside `build` where
/// available: admission does not guarantee the allocator can satisfy a request.
///
/// This deliberately reuses DataFusion's reservation policy, not the abstract
/// Savu ledger: there are no Protected floors, automatic cuts, remote grants,
/// or claims that returning a reservation frees resident pages. Kernel checks
/// are supplied only when the caller passes a [`crate::PressurePool`].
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
    CompletionPermit { reservation }.build(build)
}

/// Reserve work and its eventual output in one fallible pool request.
///
/// The pool must accept the sum before `build` runs. On success, the work
/// owns `work_bytes` and the returned permit owns `completion_bytes`. Splitting
/// the grant neither releases capacity nor asks the pool for more. A work
/// construction error or panic retains the entire grant, as in [`admit`].
///
/// Bound the two stages separately, including their overlap. Keep the work
/// owner through the last use of its buffers, including any aliases in the
/// output. Prepaying covers only the declared output budget. It cannot
/// guarantee successful allocation, execution or delivery.
///
/// ```
/// use std::{convert::Infallible, sync::Arc};
/// use datafusion_execution::memory_pool::{GreedyMemoryPool, MemoryPool};
/// use savu::admit_with_completion;
///
/// let pool: Arc<dyn MemoryPool> = Arc::new(GreedyMemoryPool::new(12));
/// let (work, finish) = admit_with_completion(&pool, "request", 8, 4, || {
///     Ok::<_, Infallible>(vec![7u8; 8])
/// }).unwrap();
/// assert_eq!(pool.reserved(), 12);
/// let reply = finish.build(|| Ok::<_, Infallible>(work.get()[..4].to_vec())).unwrap();
/// drop(work);
/// assert_eq!(pool.reserved(), 4);
/// drop(reply);
/// assert_eq!(pool.reserved(), 0);
/// ```
pub fn admit_with_completion<T, E>(
    pool: &Arc<dyn MemoryPool>,
    name: impl Into<String>,
    work_bytes: usize,
    completion_bytes: usize,
    build: impl FnOnce() -> Result<T, E>,
) -> Result<(Admitted<T>, CompletionPermit), AdmissionError<E>> {
    // On overflow the saturated sum exceeds admit's isize::MAX bound.
    let total = work_bytes.saturating_add(completion_bytes);
    let work = admit(pool, name, total, build)?;
    let reservation = work.reservation.split(completion_bytes);
    Ok((work, CompletionPermit { reservation }))
}

/// One pre-authorized construction. Dropping an unused permit returns its
/// capacity, including when a query is cancelled before producing output.
#[derive(Debug)]
#[must_use = "retain the permit until completion or cancellation"]
pub struct CompletionPermit {
    reservation: MemoryReservation,
}

impl CompletionPermit {
    /// Bytes available for output construction and its retained value.
    pub fn reserved(&self) -> usize {
        self.reservation.size()
    }

    /// Consume the permit without another admission decision. Success,
    /// construction errors and unwinding panics retain this grant exactly
    /// as in [`admit`]. The caller must enforce the construction bound.
    pub fn build<T, E>(
        self,
        build: impl FnOnce() -> Result<T, E>,
    ) -> Result<Admitted<T>, AdmissionError<E>> {
        let reservation = self.reservation;
        // Never reuse potentially inconsistent factory state after a panic.
        match catch_unwind(AssertUnwindSafe(build)) {
            Ok(Ok(value)) => Ok(Admitted { value, reservation }),
            Ok(Err(value)) => Err(AdmissionError::Build(Admitted { value, reservation })),
            Err(value) => resume_unwind(Box::new(AdmissionPanic { value, reservation })),
        }
    }
}
