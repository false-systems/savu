//! Sequential readings of the three views, and the debt between them.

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
    /// Free space inside pages that hold live data: the allocator's active
    /// bytes minus its allocated bytes. `None` when the host gave no
    /// [`AllocatorStats`] or a figure is missing.
    pub fragmentation: Option<u64>,
    /// Memory the allocator holds beyond the pages with live data: its
    /// resident bytes minus its active bytes, mostly freed memory it has not
    /// returned to the kernel. `None` like `fragmentation`. It can be larger
    /// than `debt`.
    pub held_by_allocator: Option<u64>,
    /// What is left: `charge - claimed - fragmentation - held_by_allocator`,
    /// with its sign. Where there is a debt this is the debt minus both parts.
    /// Below 0, the allocator's figures account for more than the kernel
    /// charges beyond the claim: the views were read at different moments, or
    /// the allocator counts pages the kernel no longer charges. It is never
    /// clipped to 0. `None` when either part is unknown.
    pub unexplained: Option<i64>,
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
        let fragmentation = self.held.and_then(|figures| figures.fragmentation());
        let held_by_allocator = self.held.and_then(|figures| figures.held());
        // Signed, and wide enough that no subtraction can wrap. A result that
        // does not fit is unknown; nothing is clipped.
        let unexplained = fragmentation
            .zip(held_by_allocator)
            .and_then(|(fragmentation, held)| {
                let left = i128::from(charge)
                    - i128::from(claimed)
                    - i128::from(fragmentation)
                    - i128::from(held);
                i64::try_from(left).ok()
            });
        Some(Debt {
            charge,
            claimed,
            debt: charge.saturating_sub(claimed),
            overclaim: claimed.saturating_sub(charge),
            fragmentation,
            held_by_allocator,
            unexplained,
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

/// Bytes as whole MiB, rounded to the nearest. No larger unit: a line that
/// switches to GiB with one decimal moves in steps of about 100 MiB, too coarse
/// to compare readings. Below 1 MiB the figure stays in bytes or KiB, so that a
/// small amount is not rounded to 0.
struct Bytes(u64);

impl fmt::Display for Bytes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        const KIB: u64 = 1 << 10;
        const MIB: u64 = 1 << 20;
        match self.0 {
            bytes if bytes < KIB => write!(f, "{bytes} B"),
            bytes if bytes < MIB => write!(f, "{:.1} KiB", bytes as f64 / KIB as f64),
            bytes => write!(f, "{} MiB", bytes / MIB + u64::from(bytes % MIB >= MIB / 2)),
        }
    }
}

fn optional(value: Option<u64>) -> String {
    value.map_or_else(|| "unknown".to_string(), |v| Bytes(v).to_string())
}

/// A signed byte count: a leading `-` below 0.
fn signed(value: Option<i64>) -> String {
    value.map_or_else(
        || "unknown".to_string(),
        |v| {
            let sign = if v < 0 { "-" } else { "" };
            format!("{sign}{}", Bytes(v.unsigned_abs()))
        },
    )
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
                ": fragmentation {}, held {}, unexplained {}, ",
                optional(figures.fragmentation()),
                optional(figures.held()),
                signed(debt.and_then(|d| d.unexplained))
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

    fn figures(allocated: u64, active: u64, resident: u64) -> AllocatorHeld {
        AllocatorHeld {
            allocated: Some(allocated),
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
    fn the_debt_splits_into_three_parts() {
        // Debt 300. Active 150 over allocated 100: fragmentation 50. Resident
        // 250 over active 150: held 100. Left: 150.
        let d = with_figures(300, figures(100, 150, 250)).debt().unwrap();
        assert_eq!(d.debt, 300);
        assert_eq!(d.fragmentation, Some(50));
        assert_eq!(d.held_by_allocator, Some(100));
        assert_eq!(d.unexplained, Some(150));
    }

    #[test]
    fn held_above_the_debt_makes_unexplained_negative() {
        // Ahti's probe: debt 809 MiB; allocated 15, active 96, resident 1151.
        let d = with_figures(809 * MIB, figures(15 * MIB, 96 * MIB, 1151 * MIB))
            .debt()
            .unwrap();
        assert_eq!(d.fragmentation, Some(81 * MIB));
        assert_eq!(d.held_by_allocator, Some(1055 * MIB));
        assert_eq!(d.unexplained, Some(-327 * (MIB as i64)));
    }

    #[test]
    fn without_a_source_every_part_is_unknown() {
        let d = snap(0, 0, 300, 0, 0).debt().unwrap();
        assert_eq!(d.debt, 300);
        assert_eq!(d.fragmentation, None);
        assert_eq!(d.held_by_allocator, None);
        assert_eq!(d.unexplained, None);
    }

    #[test]
    fn a_missing_figure_is_unknown_not_zero() {
        let all = figures(100, 150, 250);

        let d = with_figures(
            300,
            AllocatorHeld {
                resident: None,
                ..all
            },
        )
        .debt()
        .unwrap();
        assert_eq!(d.debt, 300, "the debt itself is still known");
        assert_eq!(d.fragmentation, Some(50), "the part that can be known is");
        assert_eq!(d.held_by_allocator, None);
        assert_eq!(d.unexplained, None);

        let d = with_figures(
            300,
            AllocatorHeld {
                allocated: None,
                ..all
            },
        )
        .debt()
        .unwrap();
        assert_eq!(d.fragmentation, None);
        assert_eq!(d.held_by_allocator, Some(100));
        assert_eq!(d.unexplained, None);

        let d = with_figures(
            300,
            AllocatorHeld {
                active: None,
                ..all
            },
        )
        .debt()
        .unwrap();
        assert_eq!(d.fragmentation, None);
        assert_eq!(d.held_by_allocator, None);
        assert_eq!(d.unexplained, None);
    }

    #[test]
    fn figures_out_of_order_are_unknown_not_zero() {
        // Active below allocated: read at different moments.
        let d = with_figures(300, figures(200, 150, 250)).debt().unwrap();
        assert_eq!(d.fragmentation, None);
        assert_eq!(d.held_by_allocator, Some(100));
        assert_eq!(d.unexplained, None);
    }

    #[test]
    fn an_overclaim_pushes_unexplained_further_below_zero() {
        // Claimed 900 against a charge of 600: debt 0, overclaim 300.
        // 600 - 900 - 50 - 100 = -450; nothing is clipped at the debt's 0.
        let mut s = snap(900, 0, 600, 0, 0);
        s.held = Some(figures(100, 150, 250));
        let d = s.debt().unwrap();
        assert_eq!(d.debt, 0);
        assert_eq!(d.overclaim, 300);
        assert_eq!(d.fragmentation, Some(50));
        assert_eq!(d.held_by_allocator, Some(100));
        assert_eq!(d.unexplained, Some(-450));
    }

    #[test]
    fn a_remainder_too_large_for_its_type_is_unknown() {
        let d = with_figures(u64::MAX, figures(0, 0, 0)).debt().unwrap();
        assert_eq!(d.debt, u64::MAX);
        assert_eq!(d.unexplained, None);
    }

    #[test]
    fn snapshot_reads_the_source_it_is_given() {
        use datafusion_execution::memory_pool::GreedyMemoryPool;

        let pool: Arc<dyn MemoryPool> = Arc::new(GreedyMemoryPool::new(1 << 20));
        let given = figures(100, 150, 250);
        assert_eq!(snapshot(&pool, Some(&Fixed(given))).held, Some(given));
        assert_eq!(snapshot(&pool, None).held, None);
    }

    #[test]
    fn the_line_names_the_three_parts() {
        let line = with_figures(809 * MIB, figures(15 * MIB, 96 * MIB, 1151 * MIB)).to_string();
        assert!(
            line.ends_with(
                " | debt 809 MiB: fragmentation 81 MiB, held 1055 MiB, \
                 unexplained -327 MiB, up to 32 arenas"
            ),
            "{line}"
        );

        let line = with_figures(300 * MIB, figures(100 * MIB, 150 * MIB, 250 * MIB)).to_string();
        assert!(
            line.ends_with(
                " | debt 300 MiB: fragmentation 50 MiB, held 100 MiB, \
                 unexplained 150 MiB, up to 32 arenas"
            ),
            "{line}"
        );
    }

    #[test]
    fn the_line_names_the_parts_when_there_is_no_debt() {
        // Claimed 900 MiB against a charge of 600 MiB: overclaim 300 MiB.
        let mut s = snap(900 << 20, 0, 600 << 20, 0, 0);
        s.held = Some(figures(100 * MIB, 150 * MIB, 250 * MIB));
        let line = s.to_string();
        assert!(
            line.ends_with(
                " | debt 0 B, overclaim 300 MiB: fragmentation 50 MiB, held 100 MiB, \
                 unexplained -450 MiB, up to 32 arenas"
            ),
            "{line}"
        );
    }

    #[test]
    fn the_line_says_unknown_for_a_missing_figure() {
        let all = figures(100 * MIB, 150 * MIB, 250 * MIB);

        let one_arena = AllocatorHeld {
            resident: None,
            arenas: Some(1),
            ..all
        };
        let line = with_figures(300 * MIB, one_arena).to_string();
        assert!(
            line.ends_with(
                " | debt 300 MiB: fragmentation 50 MiB, held unknown, \
                 unexplained unknown, up to 1 arena"
            ),
            "{line}"
        );

        let no_arenas = AllocatorHeld {
            arenas: None,
            ..all
        };
        let line = with_figures(300 * MIB, no_arenas).to_string();
        assert!(
            line.ends_with(", unexplained 150 MiB, arenas unknown"),
            "{line}"
        );

        // The debt itself unknown: the allocator's parts are still shown.
        let mut s = with_figures(300 * MIB, all);
        s.allocator = None;
        let line = s.to_string();
        assert!(
            line.ends_with(
                " | debt unknown: fragmentation 50 MiB, held 100 MiB, \
                 unexplained unknown, up to 32 arenas"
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
                fragmentation: None,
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
                fragmentation: None,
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
    fn bytes_print_as_whole_mib_and_never_a_larger_unit() {
        let show = |bytes: u64| Bytes(bytes).to_string();
        assert_eq!(show(MIB), "1 MiB");
        assert_eq!(show(1055 * MIB), "1055 MiB");
        assert_eq!(show(4 << 30), "4096 MiB");
        assert_eq!(show(5 << 40), "5242880 MiB");
        // Rounded to the nearest, not cut.
        assert_eq!(show(MIB + MIB / 2 - 1), "1 MiB");
        assert_eq!(show(MIB + MIB / 2), "2 MiB");
        assert_eq!(show(u64::MAX), "17592186044416 MiB");
    }

    #[test]
    fn a_small_amount_is_not_rounded_to_zero() {
        let show = |bytes: u64| Bytes(bytes).to_string();
        assert_eq!(show(0), "0 B");
        assert_eq!(show(1023), "1023 B");
        assert_eq!(show(64 << 10), "64.0 KiB");
        assert_eq!(show(MIB - 1), "1024.0 KiB");
    }

    #[test]
    fn one_line_for_logs() {
        let line = snap(2 << 20, 1 << 20, 5 << 20, 1 << 20, 0).to_string();
        assert_eq!(
            line,
            "pool 1 MiB of 1024 MiB | allocator 2 MiB ±64.0 KiB | kernel 5 MiB, file 1 MiB, \
             shmem 0 B, stall unknown | debt 2 MiB"
        );
    }
}
