//! What the allocator itself reports about the memory it holds.
//!
//! [`crate::CountingAllocator`] counts the bytes the program asked for. The
//! allocator underneath keeps more than that: pages it has freed inside but
//! not yet returned to the kernel. Only the allocator knows how much, so a
//! host that wants the figure passes an [`AllocatorStats`] to
//! [`crate::snapshot`]. Savu names no allocator; [`JemallocStats`] is one
//! reader, behind the `jemalloc` feature.

/// The allocator's own figures at one moment, in bytes. A figure the allocator
/// does not give is `None`, never 0.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AllocatorHeld {
    /// Bytes the program asked for and has not freed.
    pub allocated: Option<u64>,
    /// Bytes in pages that hold live data. Above `allocated` by fragmentation.
    pub active: Option<u64>,
    /// Bytes in pages the allocator physically holds, its own bookkeeping
    /// included. Linux charges these.
    pub resident: Option<u64>,
    /// Address space the allocator keeps with no memory behind it. Linux does
    /// not charge it, and it is no part of [`AllocatorHeld::held`].
    pub retained: Option<u64>,
    /// How many arenas the allocator runs. Each keeps its own freed pages.
    pub arenas: Option<u64>,
}

impl AllocatorHeld {
    /// `resident - active`: memory the allocator holds beyond the pages with
    /// live data, which is mostly freed memory it has not returned. `None`
    /// when either figure is missing.
    pub fn held(&self) -> Option<u64> {
        Some(self.resident?.saturating_sub(self.active?))
    }
}

/// A source of the allocator's own figures.
pub trait AllocatorStats {
    /// Read the figures now.
    fn read(&self) -> AllocatorHeld;
}

/// jemalloc's figures, read through `tikv-jemalloc-ctl`. The host must link
/// the same jemalloc it allocates with.
#[cfg(feature = "jemalloc")]
#[derive(Clone, Copy, Debug, Default)]
pub struct JemallocStats;

#[cfg(feature = "jemalloc")]
impl AllocatorStats for JemallocStats {
    fn read(&self) -> AllocatorHeld {
        use tikv_jemalloc_ctl::{arenas, epoch, stats};

        // jemalloc serves these figures from a cached set that only an epoch
        // advance refreshes. Without it they are stale, so they stay unknown.
        if epoch::advance().is_err() {
            return AllocatorHeld::default();
        }
        let bytes = |read: tikv_jemalloc_ctl::Result<usize>| read.ok().map(|bytes| bytes as u64);
        AllocatorHeld {
            allocated: bytes(stats::allocated::read()),
            active: bytes(stats::active::read()),
            resident: bytes(stats::resident::read()),
            retained: bytes(stats::retained::read()),
            arenas: arenas::narenas::read().ok().map(u64::from),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIB: u64 = 1 << 20;

    #[test]
    fn held_is_resident_minus_active() {
        // Ahti's probe at its worst moment.
        let figures = AllocatorHeld {
            allocated: Some(15 * MIB),
            active: Some(96 * MIB),
            resident: Some(1151 * MIB),
            retained: Some(664 * MIB),
            arenas: Some(32),
        };
        assert_eq!(figures.held(), Some(1055 * MIB));
    }

    #[test]
    fn retained_is_no_part_of_held() {
        let figures = AllocatorHeld {
            active: Some(10),
            resident: Some(10),
            retained: Some(1 << 40),
            ..AllocatorHeld::default()
        };
        assert_eq!(figures.held(), Some(0));
    }

    #[test]
    fn a_missing_figure_leaves_held_unknown() {
        let no_resident = AllocatorHeld {
            active: Some(96),
            ..AllocatorHeld::default()
        };
        assert_eq!(no_resident.held(), None);

        let no_active = AllocatorHeld {
            resident: Some(1151),
            ..AllocatorHeld::default()
        };
        assert_eq!(no_active.held(), None);

        assert_eq!(AllocatorHeld::default().held(), None);
    }

    #[cfg(feature = "jemalloc")]
    #[test]
    fn jemalloc_gives_every_figure() {
        let figures = JemallocStats.read();
        let allocated = figures.allocated.expect("allocated");
        let active = figures.active.expect("active");
        let resident = figures.resident.expect("resident");
        assert!(figures.retained.is_some());
        assert!(
            allocated <= active,
            "{allocated} allocated, {active} active"
        );
        assert!(active <= resident, "{active} active, {resident} resident");
        assert!(figures.arenas.expect("arenas") >= 1);
        assert_eq!(figures.held(), Some(resident - active));
    }
}
