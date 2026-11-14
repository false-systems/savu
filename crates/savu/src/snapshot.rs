//! All three views at one moment, and the debt between them.

use std::fmt;
use std::sync::Arc;
use std::time::SystemTime;

use datafusion_execution::memory_pool::{MemoryLimit, MemoryPool};

use crate::allocator::{AllocatorView, allocator_view};
use crate::cgroup::{self, KernelUnavailable, KernelView};
use crate::held::{AllocatorHeld, AllocatorStats};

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
    /// The allocator's own figures. `None` when the host gave no
    /// [`AllocatorStats`].
    pub held: Option<AllocatorHeld>,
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
    /// The part the allocator holds: its resident bytes minus its active
    /// bytes, mostly freed memory it has not returned to the kernel. `None`
    /// when the host gave no [`AllocatorStats`] or a figure is missing. It can
    /// be larger than `debt`.
    pub held_by_allocator: Option<u64>,
    /// `debt - held_by_allocator`, or 0 when the allocator holds more than the
    /// debt. `None` whenever `held_by_allocator` is. It still contains the
    /// free space inside pages that hold live data (the allocator's active
    /// bytes minus its allocated bytes), which is not held memory.
    pub unexplained: Option<u64>,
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
        let in_use = u64::try_from(allocator.in_use).unwrap_or(0);
        let claimed = in_use.max(self.pool.reserved);
        let debt = charge.saturating_sub(claimed);
        let held_by_allocator = self.held.and_then(|figures| figures.held());
        Some(Debt {
            charge,
            claimed,
            debt,
            overclaim: claimed.saturating_sub(charge),
            held_by_allocator,
            unexplained: held_by_allocator.map(|held| debt.saturating_sub(held)),
        })
    }
}

/// Read all three views now, and the allocator's own figures when the host
/// gives a source for them.
pub fn snapshot(pool: &Arc<dyn MemoryPool>, stats: Option<&dyn AllocatorStats>) -> Snapshot {
    let taken_at = SystemTime::now();
    let allocator = allocator_view();
    let pool = PoolView {
        name: pool.name().to_string(),
        reserved: pool.reserved() as u64,
        limit: pool.memory_limit().into(),
    };
    let held = stats.map(AllocatorStats::read);
    // The kernel goes last: reading its files allocates, and those allocations
    // should not land in this snapshot's allocator figure.
    let kernel = cgroup::read();
    Snapshot {
        taken_at,
        pool,
        allocator,
        kernel,
        held,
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
                let sign = if a.in_use < 0 { "-" } else { "" };
                write!(
                    f,
                    " | allocator {sign}{} ±{}",
                    Bytes(a.in_use.unsigned_abs()),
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
        let debt = self.debt();
        match debt {
            Some(d) if d.overclaim > 0 => {
                write!(f, " | debt 0 B, overclaim {}", Bytes(d.overclaim))?;
            }
            Some(d) => write!(f, " | debt {}", Bytes(d.debt))?,
            None => f.write_str(" | debt unknown")?,
        }
        // Only when the host gave a source: without one the line is unchanged.
        if let Some(figures) = self.held {
            write!(
                f,
                ": allocator holds {}, unexplained {}, ",
                optional(figures.held()),
                optional(debt.and_then(|d| d.unexplained))
            )?;
            match figures.arenas {
                Some(1) => f.write_str("up to 1 arena")?,
                Some(arenas) => write!(f, "up to {arenas} arenas")?,
                None => f.write_str("arenas unknown")?,
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cgroup::MemoryStat;

    fn snap(in_use: i64, reserved: u64, current: u64, file: u64, shmem: u64) -> Snapshot {
        Snapshot {
            taken_at: SystemTime::UNIX_EPOCH,
            pool: PoolView {
                name: "test".into(),
                reserved,
                limit: PoolLimit::Finite(1 << 30),
            },
            allocator: Some(AllocatorView {
                in_use,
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
            held: None,
        }
    }

    const MIB: u64 = 1 << 20;

    /// A snapshot with the given debt (no page cache, nothing reserved) and the
    /// allocator's own figures.
    fn with_figures(debt: u64, figures: AllocatorHeld) -> Snapshot {
        let mut s = snap(0, 0, debt, 0, 0);
        s.held = Some(figures);
        s
    }

    fn figures(active: u64, resident: u64) -> AllocatorHeld {
        AllocatorHeld {
            allocated: Some(active / 2),
            active: Some(active),
            resident: Some(resident),
            retained: Some(0),
            arenas: Some(32),
        }
    }

    /// A source that always gives the same figures.
    struct Fixed(AllocatorHeld);

    impl AllocatorStats for Fixed {
        fn read(&self) -> AllocatorHeld {
            self.0
        }
    }

    #[test]
    fn unexplained_is_debt_minus_what_the_allocator_holds() {
        // Debt 300; the allocator holds 250 - 150 = 100 of it.
        let d = with_figures(300, figures(150, 250)).debt().unwrap();
        assert_eq!(d.debt, 300);
        assert_eq!(d.held_by_allocator, Some(100));
        assert_eq!(d.unexplained, Some(200));
    }

    #[test]
    fn an_allocator_holding_more_than_the_debt_leaves_nothing_unexplained() {
        // Ahti's probe: debt 809 MiB, resident 1151 MiB, active 96 MiB.
        let d = with_figures(809 * MIB, figures(96 * MIB, 1151 * MIB))
            .debt()
            .unwrap();
        assert_eq!(d.held_by_allocator, Some(1055 * MIB));
        assert_eq!(d.unexplained, Some(0));
    }

    #[test]
    fn without_a_source_held_and_unexplained_are_unknown() {
        let d = snap(0, 0, 300, 0, 0).debt().unwrap();
        assert_eq!(d.debt, 300);
        assert_eq!(d.held_by_allocator, None);
        assert_eq!(d.unexplained, None);
    }

    #[test]
    fn a_missing_figure_is_unknown_not_zero() {
        for missing in [
            AllocatorHeld {
                resident: None,
                ..figures(150, 250)
            },
            AllocatorHeld {
                active: None,
                ..figures(150, 250)
            },
        ] {
            let d = with_figures(300, missing).debt().unwrap();
            assert_eq!(d.debt, 300, "the debt itself is still known");
            assert_eq!(d.held_by_allocator, None);
            assert_eq!(d.unexplained, None);
        }
    }

    #[test]
    fn the_allocator_can_hold_memory_when_there_is_no_debt() {
        // Claimed 900 against a charge of 600: overclaim, debt 0.
        let mut s = snap(900, 0, 600, 0, 0);
        s.held = Some(figures(150, 250));
        let d = s.debt().unwrap();
        assert_eq!(d.debt, 0);
        assert_eq!(d.held_by_allocator, Some(100));
        assert_eq!(d.unexplained, Some(0));
    }

    #[test]
    fn snapshot_reads_the_source_it_is_given() {
        use datafusion_execution::memory_pool::GreedyMemoryPool;

        let pool: Arc<dyn MemoryPool> = Arc::new(GreedyMemoryPool::new(1 << 20));
        let given = figures(150, 250);
        assert_eq!(snapshot(&pool, Some(&Fixed(given))).held, Some(given));
        assert_eq!(snapshot(&pool, None).held, None);
    }

    #[test]
    fn the_line_names_what_the_allocator_holds() {
        let line = with_figures(809 * MIB, figures(96 * MIB, 1151 * MIB)).to_string();
        assert!(
            line.ends_with(
                " | debt 809.0 MiB: allocator holds 1.0 GiB, unexplained 0 B, up to 32 arenas"
            ),
            "{line}"
        );

        let line = with_figures(300 * MIB, figures(150 * MIB, 250 * MIB)).to_string();
        assert!(
            line.ends_with(
                " | debt 300.0 MiB: allocator holds 100.0 MiB, unexplained 200.0 MiB, up to 32 arenas"
            ),
            "{line}"
        );
    }

    #[test]
    fn the_line_names_what_the_allocator_holds_when_there_is_no_debt() {
        // Claimed 900 MiB against a charge of 600 MiB: overclaim 300 MiB.
        let mut s = snap(900 << 20, 0, 600 << 20, 0, 0);
        s.held = Some(figures(150 * MIB, 250 * MIB));
        let line = s.to_string();
        assert!(
            line.ends_with(
                " | debt 0 B, overclaim 300.0 MiB: allocator holds 100.0 MiB, unexplained 0 B, \
                 up to 32 arenas"
            ),
            "{line}"
        );
    }

    #[test]
    fn the_line_says_unknown_for_a_missing_figure() {
        let one_arena = AllocatorHeld {
            resident: None,
            arenas: Some(1),
            ..figures(150, 250)
        };
        let line = with_figures(300 * MIB, one_arena).to_string();
        assert!(
            line.ends_with(
                " | debt 300.0 MiB: allocator holds unknown, unexplained unknown, up to 1 arena"
            ),
            "{line}"
        );

        let no_arenas = AllocatorHeld {
            arenas: None,
            ..figures(150 * MIB, 250 * MIB)
        };
        let line = with_figures(300 * MIB, no_arenas).to_string();
        assert!(
            line.ends_with(", unexplained 200.0 MiB, arenas unknown"),
            "{line}"
        );

        // The debt itself unknown: what the allocator holds is still shown.
        let mut s = with_figures(300 * MIB, figures(150 * MIB, 250 * MIB));
        s.allocator = None;
        let line = s.to_string();
        assert!(
            line.ends_with(
                " | debt unknown: allocator holds 100.0 MiB, unexplained unknown, up to 32 arenas"
            ),
            "{line}"
        );
    }

    #[test]
    fn debt_is_charge_minus_claim() {
        // 1000 charged, 300 of it page cache of which 100 is shmem: charge 800.
        // Allocator holds 500, pool 400: claim 500, debt 300.
        let d = snap(500, 400, 1000, 300, 100).debt().unwrap();
        assert_eq!(
            d,
            Debt {
                charge: 800,
                claimed: 500,
                debt: 300,
                overclaim: 0,
                held_by_allocator: None,
                unexplained: None,
            }
        );
    }

    #[test]
    fn pool_reservations_are_not_added_to_the_allocator() {
        let d = snap(500, 450, 600, 0, 0).debt().unwrap();
        assert_eq!(d.claimed, 500);
        assert_eq!(d.debt, 100);
    }

    #[test]
    fn a_claim_above_the_charge_is_overclaim_not_negative_debt() {
        let d = snap(900, 0, 600, 0, 0).debt().unwrap();
        assert_eq!(
            d,
            Debt {
                charge: 600,
                claimed: 900,
                debt: 0,
                overclaim: 300,
                held_by_allocator: None,
                unexplained: None,
            }
        );
    }

    #[test]
    fn missing_views_leave_the_debt_unknown() {
        let mut s = snap(500, 0, 600, 0, 0);
        s.allocator = None;
        assert_eq!(s.debt(), None);

        let mut s = snap(500, 0, 600, 0, 0);
        s.kernel = Err(KernelUnavailable::NotBuilt);
        assert_eq!(s.debt(), None);

        let mut s = snap(500, 0, 600, 0, 0);
        if let Ok(k) = &mut s.kernel {
            k.stat.shmem = None;
        }
        assert_eq!(s.debt(), None);
    }

    #[test]
    fn one_line_for_logs() {
        let line = snap(2 << 20, 1 << 20, 5 << 20, 1 << 20, 0).to_string();
        assert_eq!(
            line,
            "pool 1.0 MiB of 1.0 GiB | allocator 2.0 MiB ±64.0 KiB | kernel 5.0 MiB, file 1.0 MiB, \
             shmem 0 B, stall unknown | debt 2.0 MiB"
        );
    }
}
