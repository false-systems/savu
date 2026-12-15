//! Private to the experiment binary. Count successes in the Rust global
//! allocator, with no locks, allocation, logging or unwinding in hooks.
#![allow(unsafe_code)]
use serde::{Deserialize, Serialize};
use std::{
    alloc::{GlobalAlloc, Layout, System},
    sync::atomic::{AtomicUsize, Ordering::SeqCst},
    thread,
    time::Duration,
};

struct Observer;
#[global_allocator]
static ALLOCATOR: Observer = Observer;
static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

fn add(size: usize) {
    let old = LIVE.fetch_add(size, SeqCst);
    PEAK.fetch_max(old.wrapping_add(size), SeqCst);
}

// SAFETY: every operation forwards the original pointer, sizes and layout
// unchanged to System. Bookkeeping never reads or alters the pointed-to data.
unsafe impl GlobalAlloc for Observer {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc(layout) };
        if !p.is_null() {
            add(layout.size());
        }
        p
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc_zeroed(layout) };
        if !p.is_null() {
            add(layout.size());
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size(), SeqCst);
        unsafe { System.dealloc(p, layout) }
    }
    unsafe fn realloc(&self, p: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        let next = unsafe { System.realloc(p, layout, size) };
        if !next.is_null() {
            if size > layout.size() {
                add(size - layout.size());
            } else {
                LIVE.fetch_sub(layout.size() - size, SeqCst);
            }
        }
        next
    }
}

pub struct Window(usize);
impl Window {
    // The worker is single-threaded here, before runtime and sampler startup.
    pub fn start() -> Self {
        let base = LIVE.load(SeqCst);
        PEAK.store(base, SeqCst);
        Self(base)
    }
    pub fn peak(&self) -> u64 {
        (PEAK.load(SeqCst) - self.0) as u64
    }
    pub fn live(&self) -> i64 {
        LIVE.load(SeqCst) as i64 - self.0 as i64
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Kernel {
    pub baseline: u64,
    pub sampled_max: u64,
    pub samples: usize,
}

pub struct Sampler {
    stop: std::sync::mpsc::Sender<()>,
    handle: thread::JoinHandle<Option<Kernel>>,
}

impl Sampler {
    pub fn start() -> Option<Self> {
        let view = savu::cgroup::read().ok()?;
        let file = view.cgroup.join("memory.current");
        let (stop, rx) = std::sync::mpsc::channel();
        let handle = thread::spawn(move || {
            let mut k = Kernel {
                baseline: view.current,
                sampled_max: view.current,
                samples: 1,
            };
            loop {
                // A disconnected sender (including on unwind) also stops us.
                let done = !matches!(
                    rx.recv_timeout(Duration::from_millis(5)),
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout)
                );
                let current = std::fs::read_to_string(&file).ok()?.trim().parse().ok()?;
                k.sampled_max = k.sampled_max.max(current);
                k.samples += 1;
                if done {
                    return Some(k);
                }
            }
        });
        Some(Self { stop, handle })
    }
    pub fn finish(self) -> Option<Kernel> {
        drop(self.stop);
        self.handle.join().unwrap()
    }
}

/// Absolute cgroup readings for a fresh systemd service. memory.peak includes
/// startup, shared charges and page faults that the Rust observer never sees.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Isolation {
    pub max: u64,
    pub swap_max: u64,
    pub peak: u64,
    pub oom_kill: u64,
}

impl Isolation {
    pub fn read() -> crate::Result<Self> {
        let path = savu::cgroup::read().map_err(|e| format!("{e:?}"))?.cgroup;
        let number = |name| -> crate::Result<u64> {
            Ok(std::fs::read_to_string(path.join(name))?.trim().parse()?)
        };
        let events = std::fs::read_to_string(path.join("memory.events"))?;
        Ok(Self {
            max: number("memory.max")?,
            swap_max: number("memory.swap.max")?,
            peak: number("memory.peak")?,
            oom_kill: events
                .lines()
                .find_map(|s| s.strip_prefix("oom_kill "))
                .ok_or("missing oom_kill")?
                .parse()?,
        })
    }

    pub fn valid(&self, limit: u64) -> bool {
        self.max == limit && self.swap_max == 0 && self.peak > 0 && self.oom_kill == 0
    }
}
