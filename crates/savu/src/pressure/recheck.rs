//! Deadline-bounded retries for a host that owns disposable scratch.

use std::fmt;
use std::num::NonZeroU64;
use std::time::{Duration, Instant};

use super::{GrowthPermit, PressureError, PressureGuard, PressureStatus};
use crate::cgroup::{self, Headroom, KernelUnavailable};

/// Host policy for one call to [`PressureGuard::reserve_until`].
#[derive(Clone, Copy, Debug)]
pub struct RecheckPolicy {
    /// Maximum bytes the host can safely discard. Zero disables the callback.
    pub max_release: u64,
    /// Smallest disposable unit in bytes, for example the host's page size.
    pub release_unit: NonZeroU64,
    /// Optional extra bytes before rounding up, capped at whole units within
    /// `max_release`. Use zero for the smallest sufficient release.
    pub padding: u64,
    /// Skip the callback if less time remains. Admission may still succeed.
    pub min_remaining: Duration,
    /// Nonzero fallback interval for charge changes without a permit return.
    pub retry_interval: Duration,
}

impl RecheckPolicy {
    fn release_size(&self, bytes: u64, status: &PressureStatus) -> Option<u64> {
        // Available saturates at zero. Include any shortfall in the allowance
        // itself, even when the kernel is already over its limit.
        let ceiling = status.observation.limit.checked_sub(status.allowance)?;
        let target = ceiling.checked_sub(bytes)?;
        let gap = status.observation.current.checked_sub(target)?;
        let unit = self.release_unit.get();
        let cap = self.max_release / unit * unit;
        if gap == 0 || gap > cap {
            return None;
        }
        // Clip to an aligned cap first, so rounding cannot overflow.
        Some(
            gap.saturating_add(self.padding)
                .min(cap)
                .next_multiple_of(unit),
        )
    }
}

/// Failure to obtain a permit. The host retains its own callback error type.
#[derive(Debug)]
pub enum RecheckError<E> {
    /// The retry interval must be positive.
    InvalidRetryInterval,
    /// No grant before the deadline. The callback may already have run.
    DeadlineElapsed,
    /// Observation or admission failed.
    Pressure(PressureError),
    /// The host failed to release scratch. No permit was issued.
    Release(E),
}

impl<E: fmt::Display> fmt::Display for RecheckError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidRetryInterval => f.write_str("retry interval must be positive"),
            Self::DeadlineElapsed => f.write_str("pressure admission deadline elapsed"),
            Self::Pressure(error) => error.fmt(f),
            Self::Release(error) => write!(f, "scratch release failed: {error}"),
        }
    }
}

impl<E: std::error::Error + 'static> std::error::Error for RecheckError<E> {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Pressure(error) => Some(error),
            Self::Release(error) => Some(error),
            _ => None,
        }
    }
}

impl PressureGuard {
    /// Wait for a fresh physical growth grant, optionally releasing scratch once.
    ///
    /// A positive permit return (including a [`PressurePool`](super::PressurePool)
    /// shrink) wakes waiters on this guard and its clones. Each wake or timer
    /// expiry retries admission against the current cgroup hierarchy. Only the
    /// first refusal with no outstanding promises can trigger `release`.
    /// The callback receives the requested byte count outside the admission
    /// lock. The next attempt reads the kernel again even if release succeeded.
    ///
    /// Use a blocking worker, keeping threads that return permits free to run.
    /// The deadline bounds admission, not synchronous I/O or the host callback.
    /// Other callers may win the race or start new work during release. The
    /// host must own the disposable range exclusively and tolerate losing it
    /// even if admission fails. There is no FIFO ordering or automatic eviction.
    ///
    /// ```no_run
    /// use std::{fs::File, io, num::NonZeroU64, time::{Duration, Instant}};
    /// use savu::{GrowthPermit, PressureGuard, RecheckError, RecheckPolicy};
    ///
    /// // The host owns this scratch file exclusively. Only its suffix is disposable.
    /// fn start(guard: &PressureGuard, scratch: &mut File, disposable: u64)
    ///     -> Result<GrowthPermit, RecheckError<io::Error>>
    /// {
    ///     let policy = RecheckPolicy {
    ///         max_release: disposable.min(128 << 20),
    ///         release_unit: NonZeroU64::new(4096).unwrap(),
    ///         padding: 0,
    ///         min_remaining: Duration::from_millis(100),
    ///         retry_interval: Duration::from_millis(25),
    ///     };
    ///     let deadline = Instant::now() + Duration::from_secs(1);
    ///     guard.reserve_until(224 << 20, deadline, policy, |bytes| {
    ///         let keep = scratch.metadata()?.len().checked_sub(bytes)
    ///             .ok_or_else(|| io::Error::other("scratch size changed"))?;
    ///         scratch.set_len(keep)
    ///     })
    /// }
    /// ```
    pub fn reserve_until<E>(
        &self,
        bytes: u64,
        deadline: Instant,
        policy: RecheckPolicy,
        release: impl FnOnce(u64) -> Result<(), E>,
    ) -> Result<GrowthPermit, RecheckError<E>> {
        self.reserve_until_with(bytes, deadline, policy, release, cgroup::read_headroom)
    }

    fn reserve_until_with<E>(
        &self,
        bytes: u64,
        deadline: Instant,
        policy: RecheckPolicy,
        release: impl FnOnce(u64) -> Result<(), E>,
        mut observe: impl FnMut() -> Result<Headroom, KernelUnavailable>,
    ) -> Result<GrowthPermit, RecheckError<E>> {
        if policy.retry_interval.is_zero() {
            return Err(RecheckError::InvalidRetryInterval);
        }
        let mut release = Some(release);
        let mut considered = false;
        loop {
            let mut pending = self
                .shared
                .pending
                .lock()
                .map_err(|_| RecheckError::Pressure(PressureError::Poisoned))?;
            if Instant::now() >= deadline {
                return Err(RecheckError::DeadlineElapsed);
            }
            let status = self
                .observe_status(*pending, &mut observe)
                .map_err(RecheckError::Pressure)?;
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(RecheckError::DeadlineElapsed);
            }
            match self.grant_locked(&mut pending, bytes, status.available) {
                Ok(permit) => return Ok(permit),
                Err(PressureError::InsufficientHeadroom { .. }) => {}
                Err(error) => return Err(RecheckError::Pressure(error)),
            }
            if *pending == 0 && !considered {
                considered = true;
                if remaining >= policy.min_remaining
                    && let Some(size) = policy.release_size(bytes, &status)
                {
                    drop(pending);
                    release.take().expect("single release decision")(size)
                        .map_err(RecheckError::Release)?;
                    continue;
                }
            }
            // Atomically unlock and park. A permit cannot return between
            // observing the pending count and registering for its wakeup.
            drop(
                self.shared
                    .returned
                    .wait_timeout(pending, remaining.min(policy.retry_interval))
                    .map_err(|_| RecheckError::Pressure(PressureError::Poisoned))?,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PressurePool;
    use datafusion_execution::memory_pool::{GreedyMemoryPool, MemoryConsumer, MemoryPool};
    use std::cell::Cell;
    use std::sync::{Arc, mpsc};

    fn guard() -> PressureGuard {
        PressureGuard::new(10, Duration::from_secs(1)).unwrap()
    }

    fn policy() -> RecheckPolicy {
        RecheckPolicy {
            max_release: 32,
            release_unit: NonZeroU64::new(4).unwrap(),
            padding: 0,
            min_remaining: Duration::ZERO,
            // A missed notification must time out, not pass via polling.
            retry_interval: Duration::from_secs(60),
        }
    }

    fn deadline() -> Instant {
        Instant::now() + Duration::from_secs(5)
    }

    fn sample(current: u64) -> Result<Headroom, KernelUnavailable> {
        Ok(Headroom {
            current,
            limit: 100,
            cgroup: "/test".into(),
            observed_at: Instant::now(),
        })
    }

    fn no_release(_: u64) -> Result<(), ()> {
        panic!("unexpected scratch release")
    }

    #[test]
    fn immediate_fit_uses_the_same_account_as_try_reserve() {
        let guard = guard();
        let held = guard.reserve_with(20, || sample(40)).unwrap();
        let grant = guard
            .reserve_until_with(30, deadline(), policy(), no_release, || sample(40))
            .unwrap();
        assert_eq!(grant.bytes(), 30);
        assert_eq!(guard.pending().unwrap(), 50);
        assert!(guard.reserve_with(1, || sample(40)).is_err());
        drop((grant, held));
        assert_eq!(guard.pending().unwrap(), 0);
    }

    #[test]
    fn one_return_wakes_both_waiters_with_different_sizes() {
        let guard = guard();
        let held = guard.reserve_with(70, || sample(0)).unwrap();
        let (tx, rx) = mpsc::channel();
        let threads = [40, 50].map(|bytes| {
            let waiter = guard.clone();
            let mut ready = Some(tx.clone());
            std::thread::spawn(move || {
                waiter
                    .reserve_until_with(bytes, deadline(), policy(), no_release, || {
                        if let Some(tx) = ready.take() {
                            tx.send(()).unwrap();
                        }
                        sample(0)
                    })
                    .unwrap()
            })
        });
        // Both first observations run under the lock with only 20 bytes free.
        for _ in 0..2 {
            rx.recv_timeout(Duration::from_secs(5)).unwrap();
        }
        drop(held);
        // Keep both permits live so no second notification can mask a missed wake.
        let grants = threads.map(|thread| thread.join().unwrap());
        assert_eq!(grants.each_ref().map(GrowthPermit::bytes), [40, 50]);
        assert_eq!(guard.pending().unwrap(), 90);
        drop(grants);
        assert_eq!(guard.pending().unwrap(), 0);
    }

    #[test]
    fn final_permit_return_rechecks_the_new_shortage_then_reads_again() {
        let guard = guard();
        let first = guard.reserve_with(10, || sample(0)).unwrap();
        let last = guard.reserve_with(10, || sample(0)).unwrap();
        let (tx, rx) = mpsc::channel();
        let waiter = guard.clone();
        let thread = std::thread::spawn(move || {
            let released = Cell::new(0);
            let permit = waiter
                .reserve_until_with(
                    40,
                    deadline(),
                    policy(),
                    |size| {
                        assert_eq!(waiter.pending().unwrap(), 0);
                        assert_eq!(size, 12);
                        released.set(size);
                        Ok::<_, ()>(())
                    },
                    || {
                        // The observer runs under the lock. Dropping the permit
                        // upon receipt races the atomic unlock-and-wait.
                        tx.send(()).unwrap();
                        sample(61 - released.get())
                    },
                )
                .unwrap();
            assert_eq!(released.get(), 12);
            permit
        });
        rx.recv_timeout(Duration::from_secs(5)).unwrap();
        drop(first);
        rx.recv_timeout(Duration::from_secs(5)).unwrap();
        drop(last);
        let permit = thread.join().unwrap();
        assert_eq!(guard.pending().unwrap(), 40);
        drop(permit);
        assert_eq!(guard.pending().unwrap(), 0);
    }

    #[test]
    fn datafusion_shrink_wakes_a_waiter_without_trimming() {
        let guard = guard();
        let mut adapter = PressurePool::new(Arc::new(GreedyMemoryPool::new(100)), guard.clone());
        adapter.observe = || sample(0);
        let pool: Arc<dyn MemoryPool> = Arc::new(adapter);
        let reservation = MemoryConsumer::new("held").register(&pool);
        reservation.try_grow(50).unwrap();
        let (tx, rx) = mpsc::channel();
        let waiter = guard.clone();
        let thread = std::thread::spawn(move || {
            waiter
                .reserve_until_with(60, deadline(), policy(), no_release, || {
                    tx.send(()).unwrap();
                    sample(0)
                })
                .unwrap()
        });
        rx.recv_timeout(Duration::from_secs(5)).unwrap();
        reservation.shrink(20);
        let grant = thread.join().unwrap();
        assert_eq!(guard.pending().unwrap(), 90);
        drop((grant, reservation));
        assert_eq!(guard.pending().unwrap(), 0);
    }

    #[test]
    fn competing_grant_during_release_cannot_spend_the_same_room_twice() {
        let guard = guard();
        let competitor = Cell::new(None);
        let mut readings = [60, 50].into_iter();
        let result = guard.reserve_until_with(
            40,
            deadline(),
            RecheckPolicy {
                retry_interval: Duration::from_millis(1),
                ..policy()
            },
            |size| {
                assert_eq!(size, 12);
                competitor.set(Some(guard.reserve_with(10, || sample(60)).unwrap()));
                Ok::<_, ()>(())
            },
            || {
                readings
                    .next()
                    .map_or(Err(KernelUnavailable::NoCgroupV2), sample)
            },
        );
        // Wake the second refusal via a short fallback poll, not a second trim.
        assert!(matches!(
            result,
            Err(RecheckError::Pressure(PressureError::Unavailable(_)))
        ));
        assert_eq!(guard.pending().unwrap(), 10);
        drop(competitor.take());
        assert_eq!(guard.pending().unwrap(), 0);
    }

    #[test]
    fn callback_success_never_supplies_credit_and_reclamation_can_lag() {
        let guard = guard();
        let mut readings = [60, 60, 50].into_iter();
        let grant = guard
            .reserve_until_with(
                40,
                deadline(),
                RecheckPolicy {
                    retry_interval: Duration::from_millis(1),
                    ..policy()
                },
                |size| {
                    assert_eq!(size, 12);
                    Ok::<_, ()>(())
                },
                || sample(readings.next().unwrap()),
            )
            .unwrap();
        assert_eq!(readings.len(), 0);
        drop(grant);
    }

    #[test]
    fn release_failure_or_panic_leaves_no_grant_and_no_poison() {
        let guard = guard();
        let result = guard.reserve_until_with(
            40,
            deadline(),
            policy(),
            |_| Err("host refused"),
            || sample(60),
        );
        assert!(matches!(result, Err(RecheckError::Release("host refused"))));
        let panic = std::panic::catch_unwind(|| {
            let _ = guard.reserve_until_with(40, deadline(), policy(), no_release, || sample(60));
        });
        assert!(panic.is_err());
        assert_eq!(guard.pending().unwrap(), 0);
    }

    #[test]
    fn deadline_and_zero_interval_do_not_start_work() {
        let guard = guard();
        let result = guard.reserve_until_with(1, Instant::now(), policy(), no_release, || panic!());
        assert!(matches!(result, Err(RecheckError::DeadlineElapsed)));
        let invalid = RecheckPolicy {
            retry_interval: Duration::ZERO,
            ..policy()
        };
        let result = guard.reserve_until_with(1, deadline(), invalid, no_release, || panic!());
        assert!(matches!(result, Err(RecheckError::InvalidRetryInterval)));
        let late = RecheckPolicy {
            min_remaining: Duration::from_secs(1),
            ..policy()
        };
        let result = guard.reserve_until_with(
            40,
            Instant::now() + Duration::from_millis(5),
            late,
            no_release,
            || sample(60),
        );
        assert!(matches!(result, Err(RecheckError::DeadlineElapsed)));
        assert_eq!(guard.pending().unwrap(), 0);
    }

    #[test]
    fn release_respects_units_allowance_and_cap_without_overflow() {
        let guard = guard();
        let mut status = guard.status_with(|| sample(60)).unwrap();
        let padded = RecheckPolicy {
            padding: 3,
            max_release: 18,
            ..policy()
        };
        assert_eq!(padded.release_size(40, &status), Some(16));
        assert_eq!(padded.release_size(46, &status), Some(16));
        assert_eq!(padded.release_size(47, &status), None);
        let disabled = RecheckPolicy {
            max_release: 0,
            ..policy()
        };
        assert_eq!(disabled.release_size(40, &status), None);
        status.observation.current = 105;
        assert_eq!(policy().release_size(1, &status), Some(16));
        assert_eq!(policy().release_size(91, &status), None);
        let wide = RecheckPolicy {
            max_release: u64::MAX,
            padding: u64::MAX,
            ..policy()
        };
        assert_eq!(wide.release_size(1, &status), Some(u64::MAX - 3));
    }
}
