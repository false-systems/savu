//! Cooperative admission for bounded, fully materialized memory growth.

use std::fmt;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use datafusion_common::{DataFusionError, Result as DataFusionResult};
use datafusion_execution::memory_pool::{
    MemoryConsumer, MemoryLimit, MemoryPool, MemoryReservation,
};

use crate::cgroup::{self, Headroom, KernelUnavailable};

mod recheck;
pub use recheck::{RecheckError, RecheckPolicy};

#[derive(Debug, Default)]
struct Shared {
    pending: Mutex<u128>,
    returned: Condvar,
}

/// A shared authority for in-flight physical growth, alongside a logical pool.
///
/// Clone this guard for all cooperating callers in the cgroup; independent
/// guards would each promise the same headroom. Each request synchronously reads
/// the complete visible cgroup hierarchy under the admission lock. No background
/// sampler, allocator interception, purge, or waiting queue is installed.
///
/// The host must bound *all* additional physical growth in an operation,
/// including temporary copies, and retain its [`GrowthPermit`] until those pages
/// are materialized or the operation is abandoned. Lazy allocation, later page
/// faults, escaping work and uncoordinated processes are not intercepted.
/// `headroom` covers unmanaged growth, observation lag and allocator overhead;
/// it must be chosen from measurements of the host workload, not assumed universal.
/// This is not an unconditional OOM guarantee or a replacement for `admit`.
#[derive(Clone, Debug)]
pub struct PressureGuard {
    shared: Arc<Shared>,
    headroom: u64,
    max_age: Duration,
}

/// An advisory reading, not a reservation or a promise of future capacity.
///
/// The observation and pending counter are read under the admission lock, but
/// kernel readings are sequential and other growth can occur immediately after
/// return. Always use admission before allocating, even after a healthy report.
#[derive(Clone, Debug)]
pub struct PressureStatus {
    /// The ancestor with the least observed remaining room, not always the leaf.
    pub observation: Headroom,
    /// Age at the time the guard checked the observation.
    pub age: Duration,
    /// All outstanding promises, including infallible DataFusion growth.
    pub pending: u128,
    /// Explicit allowance for unmanaged growth, lag and allocator overhead.
    pub allowance: u64,
    /// Observed room after deducting allowance and promises; zero is valid.
    /// Does not include the logical pool's capacity or fairness restrictions.
    pub available: u64,
}

/// Room promised to an operation whose physical growth may still be pending.
///
/// Retain through allocation AND touching pages. For async work, keep it in the
/// task until all growth has finished or cancellation has actually completed.
/// Dropping it does not claim that any resident memory was freed. Subsequent
/// requests still observe the kernel, including allocator-retained pages.
#[derive(Debug)]
#[must_use = "retain until the bounded growth is materialized or abandoned"]
pub struct GrowthPermit {
    shared: Arc<Shared>,
    bytes: u64,
}

impl GrowthPermit {
    pub fn bytes(&self) -> u64 {
        self.bytes
    }
}

impl Drop for GrowthPermit {
    fn drop(&mut self) {
        if self.bytes == 0 {
            return;
        }
        // Releases must remain possible after poisoning; new admissions refuse.
        let mut pending = self
            .shared
            .pending
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        *pending = pending
            .checked_sub(u128::from(self.bytes))
            .expect("growth permit accounting underflow");
        drop(pending);
        // Waiters may request different amounts. Each must check fresh headroom.
        self.shared.returned.notify_all();
    }
}

#[derive(Debug)]
pub enum PressureError {
    InvalidPolicy,
    Unavailable(KernelUnavailable),
    StaleObservation { age: Duration, maximum: Duration },
    FutureObservation,
    InsufficientHeadroom { requested: u64, available: u64 },
    Poisoned,
}

impl fmt::Display for PressureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidPolicy => {
                f.write_str("pressure headroom and maximum observation age must be nonzero")
            }
            Self::Unavailable(error) => write!(f, "pressure observation unavailable: {error}"),
            Self::StaleObservation { age, maximum } => {
                write!(f, "pressure observation age {age:?} exceeds {maximum:?}")
            }
            Self::FutureObservation => {
                f.write_str("pressure observation timestamp is in the future")
            }
            Self::InsufficientHeadroom {
                requested,
                available,
            } => write!(
                f,
                "physical growth refused: requested {requested} bytes, {available} bytes available"
            ),
            Self::Poisoned => f.write_str("pressure admission state is poisoned"),
        }
    }
}

impl std::error::Error for PressureError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Unavailable(error) => Some(error),
            _ => None,
        }
    }
}

impl PressureGuard {
    pub fn new(headroom: u64, max_age: Duration) -> Result<Self, PressureError> {
        if headroom == 0 || max_age.is_zero() {
            return Err(PressureError::InvalidPolicy);
        }
        Ok(Self {
            shared: Arc::default(),
            headroom,
            max_age,
        })
    }

    /// Refuse before growth if fresh physical room cannot cover all promises.
    /// Performs synchronous procfs/cgroup I/O; no caller work runs under the lock.
    pub fn try_reserve(&self, bytes: u64) -> Result<GrowthPermit, PressureError> {
        self.reserve_with(bytes, cgroup::read_headroom)
    }

    /// All outstanding physical promises, including infallible pool growth.
    /// Wider than an individual request so bypass growth cannot wrap the total
    /// into apparent capacity at the platform's allocation-size boundary.
    pub fn pending(&self) -> Result<u128, PressureError> {
        self.shared
            .pending
            .lock()
            .map(|pending| *pending)
            .map_err(|_| PressureError::Poisoned)
    }

    /// Inspect readiness without reserving. Uses the same observation and
    /// freshness checks as admission; missing data remains a typed error.
    /// Performs synchronous procfs/cgroup I/O under the admission lock.
    pub fn status(&self) -> Result<PressureStatus, PressureError> {
        self.status_with(cgroup::read_headroom)
    }

    fn status_with(
        &self,
        observe: impl FnOnce() -> Result<Headroom, KernelUnavailable>,
    ) -> Result<PressureStatus, PressureError> {
        let pending = self
            .shared
            .pending
            .lock()
            .map_err(|_| PressureError::Poisoned)?;
        self.observe_status(*pending, observe)
    }

    fn reserve_with(
        &self,
        bytes: u64,
        observe: impl FnOnce() -> Result<Headroom, KernelUnavailable>,
    ) -> Result<GrowthPermit, PressureError> {
        let mut pending = self
            .shared
            .pending
            .lock()
            .map_err(|_| PressureError::Poisoned)?;
        let available = self.observe_status(*pending, observe)?.available;
        self.grant_locked(&mut pending, bytes, available)
    }

    fn grant_locked(
        &self,
        pending: &mut u128,
        bytes: u64,
        available: u64,
    ) -> Result<GrowthPermit, PressureError> {
        if bytes > available {
            return Err(PressureError::InsufficientHeadroom {
                requested: bytes,
                available,
            });
        }
        // available has already deducted pending, so this cannot overflow.
        *pending += u128::from(bytes);
        Ok(GrowthPermit {
            shared: Arc::clone(&self.shared),
            bytes,
        })
    }

    fn observe_status(
        &self,
        pending: u128,
        observe: impl FnOnce() -> Result<Headroom, KernelUnavailable>,
    ) -> Result<PressureStatus, PressureError> {
        let sample = observe().map_err(PressureError::Unavailable)?;
        let age = Instant::now()
            .checked_duration_since(sample.observed_at)
            .ok_or(PressureError::FutureObservation)?;
        if age > self.max_age {
            return Err(PressureError::StaleObservation {
                age,
                maximum: self.max_age,
            });
        }
        let available = u128::from(sample.remaining().saturating_sub(self.headroom))
            .saturating_sub(pending) as u64;
        Ok(PressureStatus {
            observation: sample,
            age,
            pending,
            allowance: self.headroom,
            available,
        })
    }
}

/// A DataFusion pool adapter that admits each fallible reservation growth.
///
/// Wrap the host's existing logical pool and install this adapter in its runtime.
/// All cooperating application growth must share the same [`PressureGuard`].
/// Application values that are fully materialized can use the underlying pool
/// with a short-lived [`GrowthPermit`] instead of keeping a physical promise for
/// their entire lifetime.
///
/// DataFusion does not report when reserved pages become resident. This adapter
/// conservatively retains each growth promise until the reservation shrinks or
/// drops, so live bytes may also appear in the kernel charge. It does not infer
/// reclamation from a logical release. Unreserved operator allocations and
/// allocator overhead still need the host's explicit unmanaged headroom.
/// Some DataFusion operators allocate before updating their reservation: hash
/// aggregation can process an entire input batch before calling `try_resize`.
/// Such growth can OOM before this adapter is called. The host must bound these
/// pre-reservation bursts too; wrapping a pool does not establish those bounds.
///
/// **Infallible `grow`/`resize` bypass refusal**, as required by DataFusion's trait.
/// Their promises are nevertheless accounted for and restrict later fallible
/// growth. Pressure failures preserve a typed [`PressureError`] inside
/// [`DataFusionError::External`]; they do not promise automatic spilling.
#[derive(Debug)]
pub struct PressurePool {
    inner: Arc<dyn MemoryPool>,
    guard: PressureGuard,
    #[cfg(test)]
    observe: fn() -> Result<Headroom, KernelUnavailable>,
}

impl PressurePool {
    pub fn new(inner: Arc<dyn MemoryPool>, guard: PressureGuard) -> Self {
        Self {
            inner,
            guard,
            #[cfg(test)]
            observe: cgroup::read_headroom,
        }
    }
}

impl fmt::Display for PressurePool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "pressure({})", self.inner)
    }
}

impl MemoryPool for PressurePool {
    fn name(&self) -> &str {
        "pressure"
    }

    fn register(&self, consumer: &MemoryConsumer) {
        self.inner.register(consumer);
    }

    fn unregister(&self, consumer: &MemoryConsumer) {
        self.inner.unregister(consumer);
    }

    fn grow(&self, reservation: &MemoryReservation, additional: usize) {
        // Infallible calls must work even without observations or after poison.
        // u128 keeps aggregate promises from wrapping at the usize/u64 boundary.
        let mut pending = self
            .guard
            .shared
            .pending
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        *pending += additional as u128;
        drop(pending);
        let mut permit = GrowthPermit {
            shared: Arc::clone(&self.guard.shared),
            bytes: additional as u64,
        };
        self.inner.grow(reservation, additional);
        // Ownership transfers to the DataFusion reservation; shrink releases it.
        permit.bytes = 0;
    }

    fn shrink(&self, reservation: &MemoryReservation, shrink: usize) {
        self.inner.shrink(reservation, shrink);
        drop(GrowthPermit {
            shared: Arc::clone(&self.guard.shared),
            bytes: shrink as u64,
        });
    }

    fn try_grow(&self, reservation: &MemoryReservation, additional: usize) -> DataFusionResult<()> {
        if additional == 0 {
            return self.inner.try_grow(reservation, additional);
        }
        #[cfg(test)]
        let observe = self.observe;
        #[cfg(not(test))]
        let observe = cgroup::read_headroom;
        let mut permit = self
            .guard
            .reserve_with(additional as u64, observe)
            .map_err(|error| DataFusionError::External(Box::new(error)))?;
        self.inner.try_grow(reservation, additional)?;
        permit.bytes = 0;
        Ok(())
    }

    fn reserved(&self) -> usize {
        self.inner.reserved()
    }

    fn memory_limit(&self) -> MemoryLimit {
        self.inner.memory_limit()
    }
}

#[cfg(test)]
#[path = "pressure_vectors.rs"]
mod vectors;

#[cfg(test)]
mod tests {
    use super::*;
    use datafusion_execution::memory_pool::{FairSpillPool, GreedyMemoryPool};
    use std::sync::Barrier;

    fn guard() -> PressureGuard {
        PressureGuard::new(10, Duration::from_secs(1)).unwrap()
    }
    fn sample(current: u64) -> Result<Headroom, KernelUnavailable> {
        Ok(Headroom {
            current,
            limit: 100,
            cgroup: "/test".into(),
            observed_at: Instant::now(),
        })
    }

    fn pool(inner: Arc<dyn MemoryPool>, guard: &PressureGuard) -> Arc<dyn MemoryPool> {
        let mut pool = PressurePool::new(inner, guard.clone());
        pool.observe = || sample(10);
        Arc::new(pool)
    }

    #[test]
    fn status_is_advisory_and_accounts_for_pending_without_reserving() {
        let guard = guard();
        let held = guard.reserve_with(30, || sample(10)).unwrap();
        let status = guard.status_with(|| sample(10)).unwrap();
        assert_eq!(status.observation.cgroup, std::path::Path::new("/test"));
        assert_eq!(status.observation.current, 10);
        assert_eq!(status.observation.limit, 100);
        assert_eq!(status.pending, 30);
        assert_eq!(status.allowance, 10);
        assert_eq!(status.available, 50);
        assert!(status.age <= Duration::from_secs(1));
        assert_eq!(guard.pending().unwrap(), 30);
        let other = guard.reserve_with(50, || sample(10)).unwrap();
        // The earlier report is not a transferable grant or permission to grow.
        assert!(guard.reserve_with(status.available, || sample(10)).is_err());
        drop((other, held));
        assert_eq!(guard.status_with(|| sample(10)).unwrap().available, 80);
        assert_eq!(guard.status_with(|| sample(110)).unwrap().available, 0);
        // Dropping promises did not turn retained physical charge into room.
        assert_eq!(guard.status_with(|| sample(90)).unwrap().available, 0);
    }

    #[test]
    fn status_preserves_observation_failures_and_wide_pending() {
        let guard = guard();
        assert!(matches!(
            guard.status_with(|| Err(KernelUnavailable::NoCgroupV2)),
            Err(PressureError::Unavailable(KernelUnavailable::NoCgroupV2))
        ));
        assert!(matches!(
            guard.status_with(|| {
                let mut observation = sample(10)?;
                observation.observed_at -= Duration::from_secs(2);
                Ok(observation)
            }),
            Err(PressureError::StaleObservation { .. })
        ));
        assert!(matches!(
            guard.status_with(|| {
                let mut observation = sample(10)?;
                observation.observed_at += Duration::from_secs(1);
                Ok(observation)
            }),
            Err(PressureError::FutureObservation)
        ));
        let pool = pool(Arc::new(GreedyMemoryPool::new(100)), &guard);
        let app = guard.reserve_with(1, || sample(10)).unwrap();
        let reservation = MemoryConsumer::new("bypass").register(&pool);
        reservation.grow(usize::MAX);
        let status = guard.status_with(|| sample(10)).unwrap();
        assert_eq!(status.pending, usize::MAX as u128 + 1);
        assert_eq!(status.available, 0);
        drop((reservation, app));
        let _ = std::panic::catch_unwind(|| {
            let _lock = guard.shared.pending.lock().unwrap();
            panic!("poison");
        });
        assert!(matches!(
            guard.status_with(|| panic!("must not observe")),
            Err(PressureError::Poisoned)
        ));
    }

    #[test]
    fn pool_growth_split_shrink_and_drop_preserve_both_accounts() {
        let guard = guard();
        let inner: Arc<dyn MemoryPool> = Arc::new(GreedyMemoryPool::new(100));
        let pool = pool(Arc::clone(&inner), &guard);
        let reservation = MemoryConsumer::new("query").register(&pool);
        reservation.try_grow(60).unwrap();
        assert_eq!(inner.reserved(), 60);
        assert_eq!(guard.pending().unwrap(), 60);
        let error = reservation.try_grow(21).unwrap_err();
        assert!(matches!(error, DataFusionError::External(error)
            if matches!(error.downcast_ref::<PressureError>(), Some(PressureError::InsufficientHeadroom { available: 20, .. }))));
        assert_eq!(reservation.size(), 60);
        let split = reservation.split(20);
        assert_eq!(guard.pending().unwrap(), 60);
        reservation.shrink(10);
        assert_eq!(guard.pending().unwrap(), 50);
        drop(split);
        assert_eq!(guard.pending().unwrap(), 30);
        drop(reservation);
        assert_eq!(inner.reserved(), 0);
        assert_eq!(guard.pending().unwrap(), 0);
        assert!(matches!(pool.memory_limit(), MemoryLimit::Finite(100)));
    }

    #[test]
    fn logical_refusal_returns_the_physical_promise_and_preserves_fairness() {
        let guard = guard();
        let inner: Arc<dyn MemoryPool> = Arc::new(FairSpillPool::new(60));
        let pool = pool(Arc::clone(&inner), &guard);
        let a = MemoryConsumer::new("a")
            .with_can_spill(true)
            .register(&pool);
        let b = MemoryConsumer::new("b")
            .with_can_spill(true)
            .register(&pool);
        a.try_grow(30).unwrap();
        assert!(matches!(
            a.try_grow(1),
            Err(DataFusionError::ResourcesExhausted(_))
        ));
        assert_eq!(guard.pending().unwrap(), 30);
        assert_eq!(inner.reserved(), 30);
        b.try_grow(30).unwrap();
        drop(b);
        // Unregister must reach FairSpillPool: a now owns the full logical share.
        a.try_grow(30).unwrap();
        assert_eq!(guard.pending().unwrap(), 60);
        drop(a);
        assert_eq!(guard.pending().unwrap(), 0);
        assert_eq!(inner.reserved(), 0);
    }

    #[test]
    fn concurrent_pool_and_application_promises_share_one_authority() {
        let guard = guard();
        let app = guard.reserve_with(20, || sample(10)).unwrap();
        let inner: Arc<dyn MemoryPool> = Arc::new(GreedyMemoryPool::new(100));
        let pool = pool(Arc::clone(&inner), &guard);
        let barrier = Arc::new(Barrier::new(17));
        let workers: Vec<_> = (0..16)
            .map(|_| {
                let pool = Arc::clone(&pool);
                let barrier = Arc::clone(&barrier);
                std::thread::spawn(move || {
                    let reservation = MemoryConsumer::new("query").register(&pool);
                    barrier.wait();
                    let result = reservation.try_grow(10);
                    barrier.wait();
                    result.map(|()| reservation)
                })
            })
            .collect();
        barrier.wait();
        barrier.wait();
        let held: Vec<_> = workers
            .into_iter()
            .map(|worker| worker.join().unwrap())
            .collect();
        assert_eq!(held.iter().filter(|result| result.is_ok()).count(), 6);
        assert_eq!(inner.reserved(), 60);
        assert_eq!(guard.pending().unwrap(), 80);
        drop(held);
        assert_eq!(guard.pending().unwrap(), 20);
        drop(app);
        assert_eq!(guard.pending().unwrap(), 0);
    }

    #[test]
    fn missing_observation_refuses_growth_but_infallible_growth_and_release_work() {
        let guard = guard();
        let inner: Arc<dyn MemoryPool> = Arc::new(GreedyMemoryPool::new(100));
        let mut adapter = PressurePool::new(Arc::clone(&inner), guard.clone());
        adapter.observe = || Err(KernelUnavailable::NoCgroupV2);
        let pool: Arc<dyn MemoryPool> = Arc::new(adapter);
        let reservation = MemoryConsumer::new("query").register(&pool);
        let error = reservation.try_grow(1).unwrap_err();
        assert!(matches!(error, DataFusionError::External(error)
            if matches!(error.downcast_ref::<PressureError>(), Some(PressureError::Unavailable(_)))));
        assert_eq!(inner.reserved(), 0);
        assert_eq!(guard.pending().unwrap(), 0);
        reservation.try_grow(0).unwrap();
        reservation.grow(120);
        assert_eq!(inner.reserved(), 120);
        assert_eq!(guard.pending().unwrap(), 120);
        assert!(guard.reserve_with(1, || sample(0)).is_err());
        drop(reservation);
        assert_eq!(inner.reserved(), 0);
        assert_eq!(guard.pending().unwrap(), 0);
    }

    #[test]
    fn infallible_promises_do_not_wrap_and_poison_does_not_prevent_release() {
        let guard = guard();
        let app = guard.reserve_with(1, || sample(10)).unwrap();
        let inner: Arc<dyn MemoryPool> = Arc::new(GreedyMemoryPool::new(100));
        let pool = pool(Arc::clone(&inner), &guard);
        let reservation = MemoryConsumer::new("query").register(&pool);
        reservation.grow(usize::MAX);
        assert_eq!(guard.pending().unwrap(), usize::MAX as u128 + 1);
        let _ = std::panic::catch_unwind(|| {
            let _lock = guard.shared.pending.lock().unwrap();
            panic!("poison");
        });
        assert!(
            matches!(reservation.try_grow(1), Err(DataFusionError::External(error))
            if matches!(error.downcast_ref::<PressureError>(), Some(PressureError::Poisoned)))
        );
        reservation.shrink(usize::MAX);
        reservation.grow(10);
        drop(reservation);
        drop(app);
        assert_eq!(inner.reserved(), 0);
        assert_eq!(*guard.shared.pending.lock().unwrap_err().into_inner(), 0);
    }

    #[test]
    fn concurrent_pending_growth_cannot_spend_the_same_physical_room() {
        let guard = guard();
        let barrier = Arc::new(Barrier::new(17));
        let workers: Vec<_> = (0..16)
            .map(|_| {
                let guard = guard.clone();
                let barrier = Arc::clone(&barrier);
                std::thread::spawn(move || {
                    barrier.wait();
                    let permit = guard.reserve_with(10, || sample(10));
                    barrier.wait();
                    permit
                })
            })
            .collect();
        barrier.wait();
        barrier.wait();
        let results: Vec<_> = workers
            .into_iter()
            .map(|worker| worker.join().unwrap())
            .collect();
        assert_eq!(results.iter().filter(|result| result.is_ok()).count(), 8);
        assert_eq!(guard.pending().unwrap(), 80);
        drop(results);
        assert_eq!(guard.pending().unwrap(), 0);
    }

    #[test]
    fn releasing_a_promise_does_not_release_retained_kernel_charge() {
        let guard = guard();
        let permit = guard.reserve_with(80, || sample(10)).unwrap();
        assert_eq!(permit.bytes(), 80);
        drop(permit);
        assert!(matches!(
            guard.reserve_with(1, || sample(90)),
            Err(PressureError::InsufficientHeadroom { available: 0, .. })
        ));
        // Only an actual lower observation reopens admission.
        assert!(guard.reserve_with(80, || sample(10)).is_ok());
    }

    #[test]
    fn unavailable_and_stale_observations_never_create_room() {
        let guard = guard();
        let held = guard.reserve_with(40, || sample(10)).unwrap();
        assert!(matches!(
            guard.reserve_with(1, || Err(KernelUnavailable::NoCgroupV2)),
            Err(PressureError::Unavailable(_))
        ));
        assert!(matches!(
            guard.reserve_with(1, || {
                let mut sample = sample(10)?;
                sample.observed_at -= Duration::from_secs(2);
                Ok(sample)
            }),
            Err(PressureError::StaleObservation { .. })
        ));
        assert_eq!(guard.pending().unwrap(), 40);
        drop(held);
        assert_eq!(guard.pending().unwrap(), 0);
    }

    #[test]
    fn future_observations_and_invalid_policies_are_refused() {
        assert!(PressureGuard::new(0, Duration::from_secs(1)).is_err());
        assert!(PressureGuard::new(10, Duration::ZERO).is_err());
        assert!(matches!(
            guard().reserve_with(1, || {
                let mut sample = sample(10)?;
                sample.observed_at += Duration::from_secs(1);
                Ok(sample)
            }),
            Err(PressureError::FutureObservation)
        ));
    }

    #[test]
    fn tighter_limits_and_large_requests_cannot_wrap_into_capacity() {
        let guard = guard();
        let held = guard.reserve_with(80, || sample(10)).unwrap();
        assert!(guard.reserve_with(u64::MAX, || sample(10)).is_err());
        assert!(
            guard
                .reserve_with(1, || {
                    let mut sample = sample(10)?;
                    sample.limit = 50;
                    Ok(sample)
                })
                .is_err()
        );
        assert!(guard.reserve_with(1, || sample(110)).is_err());
        drop(held);
    }

    #[test]
    fn poisoning_refuses_new_admissions_but_does_not_prevent_release() {
        let guard = guard();
        let held = guard.reserve_with(40, || sample(10)).unwrap();
        let _ = std::panic::catch_unwind(|| {
            let _ = guard.reserve_with(1, || panic!("observation panicked"));
        });
        assert!(matches!(
            guard.reserve_with(1, || sample(0)),
            Err(PressureError::Poisoned)
        ));
        drop(held);
        assert_eq!(*guard.shared.pending.lock().unwrap_err().into_inner(), 0);
    }
}
