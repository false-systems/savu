//! Cooperative admission for bounded, fully materialized memory growth.

use std::fmt;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::cgroup::{self, Headroom, KernelUnavailable};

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
    pending: Arc<Mutex<u64>>,
    headroom: u64,
    max_age: Duration,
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
    pending: Arc<Mutex<u64>>,
    bytes: u64,
}

impl GrowthPermit {
    pub fn bytes(&self) -> u64 {
        self.bytes
    }
}

impl Drop for GrowthPermit {
    fn drop(&mut self) {
        // Releases must remain possible after poisoning; new admissions refuse.
        let mut pending = self
            .pending
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        *pending = pending
            .checked_sub(self.bytes)
            .expect("growth permit accounting underflow");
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
            pending: Arc::new(Mutex::new(0)),
            headroom,
            max_age,
        })
    }

    /// Refuse before growth if fresh physical room cannot cover all promises.
    /// Performs synchronous procfs/cgroup I/O; no caller work runs under the lock.
    pub fn try_reserve(&self, bytes: u64) -> Result<GrowthPermit, PressureError> {
        self.reserve_with(bytes, cgroup::read_headroom)
    }

    pub fn pending(&self) -> Result<u64, PressureError> {
        self.pending
            .lock()
            .map(|pending| *pending)
            .map_err(|_| PressureError::Poisoned)
    }

    fn reserve_with(
        &self,
        bytes: u64,
        observe: impl FnOnce() -> Result<Headroom, KernelUnavailable>,
    ) -> Result<GrowthPermit, PressureError> {
        let mut pending = self.pending.lock().map_err(|_| PressureError::Poisoned)?;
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
        let available = sample
            .remaining()
            .saturating_sub(self.headroom)
            .saturating_sub(*pending);
        if bytes > available {
            return Err(PressureError::InsufficientHeadroom {
                requested: bytes,
                available,
            });
        }
        // available has already deducted pending, so this cannot overflow.
        *pending += bytes;
        Ok(GrowthPermit {
            pending: Arc::clone(&self.pending),
            bytes,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
        assert_eq!(*guard.pending.lock().unwrap_err().into_inner(), 0);
    }
}
