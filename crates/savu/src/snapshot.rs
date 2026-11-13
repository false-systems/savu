//! All three views at one moment, and the debt between them.

use std::fmt;
use std::sync::Arc;
use std::time::SystemTime;

use datafusion_execution::memory_pool::{MemoryLimit, MemoryPool};

use crate::allocator::{AllocatorView, allocator_view};
use crate::cgroup::{self, KernelUnavailable, KernelView};

/// The pool's limit. DataFusion's `MemoryLimit`, in a form that can be copied
/// and compared.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PoolLimit {
    Infinite,
    Finite(u64),
    Unknown,
}

impl From<MemoryLimit> for PoolLimit {
    fn from(limit: MemoryLimit) -> Self {
        match limit {
            MemoryLimit::Infinite => PoolLimit::Infinite,
            MemoryLimit::Finite(bytes) => PoolLimit::Finite(bytes as u64),
            MemoryLimit::Unknown => PoolLimit::Unknown,
        }
    }
}

/// What DataFusion's memory pool has reserved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PoolView {
    pub name: String,
    pub reserved: u64,
    pub limit: PoolLimit,
}

/// The three views, read one right after another.
#[derive(Clone, Debug, PartialEq)]
pub struct Snapshot {
    pub taken_at: SystemTime,
    pub pool: PoolView,
    /// `None` when no [`crate::CountingAllocator`] is installed.
    pub allocator: Option<AllocatorView>,
    /// The kernel's view, or why there is none.
    pub kernel: Result<KernelView, KernelUnavailable>,
}

/// Memory the kernel charges that neither the allocator nor the pool accounts
/// for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Debt {
    /// `memory.current` minus the page cache the kernel could drop
    /// (`file - shmem`).
    pub charge: u64,
    /// The larger of the allocator's bytes in use and the pool's reservations.
    /// Pool reservations describe memory the allocator already counts, so they
    /// are not added on top.
    pub claimed: u64,
    /// `charge - claimed`, or 0 when the claim is larger.
    pub debt: u64,
    /// `claimed - charge`, or 0 when the charge is larger. Memory claimed but
    /// not yet charged, such as pages allocated but never touched.
    pub overclaim: u64,
}

impl Snapshot {
    /// The debt, or `None` when the allocator's or the kernel's view, or the
    /// `file` or `shmem` line, is missing.
    pub fn debt(&self) -> Option<Debt> {
        let kernel = self.kernel.as_ref().ok()?;
        let allocator = self.allocator?;
        let reclaimable = kernel.stat.file?.saturating_sub(kernel.stat.shmem?);
        let charge = kernel.current.saturating_sub(reclaimable);
        // A briefly negative in-use figure claims nothing; the pool's
        // reservations still count.
        let in_use = u64::try_from(allocator.in_use()).unwrap_or(0);
        let claimed = in_use.max(self.pool.reserved);
        Some(Debt {
            charge,
            claimed,
            debt: charge.saturating_sub(claimed),
            overclaim: claimed.saturating_sub(charge),
        })
    }
}

/// Read all three views now.
pub fn snapshot(pool: &Arc<dyn MemoryPool>) -> Snapshot {
    let taken_at = SystemTime::now();
    let allocator = allocator_view();
    let pool = PoolView {
        name: pool.name().to_string(),
        reserved: pool.reserved() as u64,
        limit: pool.memory_limit().into(),
    };
    // The kernel goes last: reading its files allocates, and those allocations
    // should not land in this snapshot's allocator figure.
    let kernel = cgroup::read();
    Snapshot {
        taken_at,
        pool,
        allocator,
        kernel,
    }
}

/// Bytes in the largest unit that keeps the number at or above 1.
struct Bytes(u64);

impl fmt::Display for Bytes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        const UNITS: [&str; 4] = ["KiB", "MiB", "GiB", "TiB"];
        if self.0 < 1024 {
            return write!(f, "{} B", self.0);
        }
        let mut value = self.0 as f64 / 1024.0;
        let mut unit = 0;
        while value >= 1024.0 && unit + 1 < UNITS.len() {
            value /= 1024.0;
            unit += 1;
        }
        write!(f, "{value:.1} {}", UNITS[unit])
    }
}

fn optional(value: Option<u64>) -> String {
    value.map_or_else(|| "unknown".to_string(), |v| Bytes(v).to_string())
}

/// One line, for logs.
impl fmt::Display for Snapshot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "pool {}", Bytes(self.pool.reserved))?;
        match self.pool.limit {
            PoolLimit::Finite(limit) => write!(f, " of {}", Bytes(limit))?,
            PoolLimit::Infinite => f.write_str(" (no limit)")?,
            PoolLimit::Unknown => f.write_str(" (limit unknown)")?,
        }
        match self.allocator {
            Some(a) => {
                let in_use = a.in_use();
                let sign = if in_use < 0 { "-" } else { "" };
                write!(
                    f,
                    " | allocator {sign}{} ±{}",
                    Bytes(in_use.unsigned_abs()),
                    Bytes(a.unsettled_bound())
                )?;
            }
            None => f.write_str(" | allocator unknown (not installed)")?,
        }
        match &self.kernel {
            Ok(k) => {
                write!(
                    f,
                    " | kernel {}, file {}, shmem {}",
                    Bytes(k.current),
                    optional(k.stat.file),
                    optional(k.stat.shmem)
                )?;
                match k.pressure {
                    Some(p) => write!(
                        f,
                        ", stalled {:.2}% some, {:.2}% full (10 s)",
                        p.some.avg10, p.full.avg10
                    )?,
                    None => f.write_str(", stall unknown")?,
                }
            }
            Err(why) => write!(f, " | kernel unknown ({why})")?,
        }
        match self.debt() {
            Some(d) if d.overclaim > 0 => {
                write!(f, " | debt 0 B, overclaim {}", Bytes(d.overclaim))
            }
            Some(d) => write!(f, " | debt {}", Bytes(d.debt)),
            None => f.write_str(" | debt unknown"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cgroup::MemoryStat;

    fn snap(
        allocated: u64,
        freed: u64,
        reserved: u64,
        current: u64,
        file: u64,
        shmem: u64,
    ) -> Snapshot {
        Snapshot {
            taken_at: SystemTime::UNIX_EPOCH,
            pool: PoolView {
                name: "test".into(),
                reserved,
                limit: PoolLimit::Finite(1 << 30),
            },
            allocator: Some(AllocatorView {
                allocated,
                freed,
                threads: 1,
                threshold: 64 * 1024,
            }),
            kernel: Ok(KernelView {
                cgroup: "/sys/fs/cgroup/test".into(),
                current,
                stat: MemoryStat {
                    file: Some(file),
                    shmem: Some(shmem),
                    ..MemoryStat::default()
                },
                pressure: None,
            }),
        }
    }

    #[test]
    fn debt_is_charge_minus_claim() {
        // 1000 charged, 300 of it page cache of which 100 is shmem: charge 800.
        // Allocator holds 500, pool 400: claim 500, debt 300.
        let d = snap(700, 200, 400, 1000, 300, 100).debt().unwrap();
        assert_eq!(
            d,
            Debt {
                charge: 800,
                claimed: 500,
                debt: 300,
                overclaim: 0
            }
        );
    }

    #[test]
    fn pool_reservations_are_not_added_to_the_allocator() {
        let d = snap(500, 0, 450, 600, 0, 0).debt().unwrap();
        assert_eq!(d.claimed, 500);
        assert_eq!(d.debt, 100);
    }

    #[test]
    fn a_claim_above_the_charge_is_overclaim_not_negative_debt() {
        let d = snap(900, 0, 0, 600, 0, 0).debt().unwrap();
        assert_eq!(
            d,
            Debt {
                charge: 600,
                claimed: 900,
                debt: 0,
                overclaim: 300
            }
        );
    }

    #[test]
    fn missing_views_leave_the_debt_unknown() {
        let mut s = snap(500, 0, 0, 600, 0, 0);
        s.allocator = None;
        assert_eq!(s.debt(), None);

        let mut s = snap(500, 0, 0, 600, 0, 0);
        s.kernel = Err(KernelUnavailable::NotBuilt);
        assert_eq!(s.debt(), None);

        let mut s = snap(500, 0, 0, 600, 0, 0);
        if let Ok(k) = &mut s.kernel {
            k.stat.shmem = None;
        }
        assert_eq!(s.debt(), None);
    }

    #[test]
    fn one_line_for_logs() {
        let line = snap(3 << 20, 1 << 20, 1 << 20, 5 << 20, 1 << 20, 0).to_string();
        assert_eq!(
            line,
            "pool 1.0 MiB of 1.0 GiB | allocator 2.0 MiB ±64.0 KiB | kernel 5.0 MiB, file 1.0 MiB, \
             shmem 0 B, stall unknown | debt 2.0 MiB"
        );
    }
}
