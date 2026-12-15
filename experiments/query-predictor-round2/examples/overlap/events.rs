//! Private allocator for the current-thread worker. All hook storage is static.
//! Record large request lifetimes, but count *all* requests in the high water mark.
#![allow(unsafe_code)]
use serde::Serialize;
use std::alloc::{GlobalAlloc, Layout, System};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicUsize, Ordering::SeqCst};

const MIN: usize = 128 * 1024;
static ON: AtomicBool = AtomicBool::new(false);
static LIVE: AtomicIsize = AtomicIsize::new(0);
static PEAK: AtomicIsize = AtomicIsize::new(0);
static ORDINAL: AtomicUsize = AtomicUsize::new(0);
static USED: AtomicUsize = AtomicUsize::new(0);
// [ordinal, old pointer, new pointer, old size, new size, signed live delta]
static LOG: [[AtomicUsize; 6]; 256] = [const { [const { AtomicUsize::new(0) }; 6] }; 256];

fn record(old: usize, new: usize, before: usize, after: usize) {
    if !ON.load(SeqCst) {
        return;
    }
    let seq = ORDINAL.fetch_add(1, SeqCst).wrapping_add(1);
    let change = (after as isize).wrapping_sub(before as isize);
    let live = LIVE.fetch_add(change, SeqCst).wrapping_add(change);
    PEAK.fetch_max(live, SeqCst);
    if before.max(after) >= MIN
        && let Some(slot) = LOG.get(USED.fetch_add(1, SeqCst))
    {
        for (v, n) in slot
            .iter()
            .zip([seq, old, new, before, after, live as usize])
        {
            v.store(n, SeqCst);
        }
    }
}

struct Observer;
#[global_allocator]
static ALLOCATOR: Observer = Observer;

// SAFETY: Forward all requests unchanged to System. Only observe successful
// requests, never dereference addresses, allocate, lock or panic in hooks.
unsafe impl GlobalAlloc for Observer {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let p = unsafe { System.alloc(l) };
        if !p.is_null() {
            record(0, p.addr(), 0, l.size());
        }
        p
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        let p = unsafe { System.alloc_zeroed(l) };
        if !p.is_null() {
            record(0, p.addr(), 0, l.size());
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        record(p.addr(), 0, l.size(), 0);
        unsafe { System.dealloc(p, l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        let old = p.addr();
        let q = unsafe { System.realloc(p, l, n) };
        if !q.is_null() {
            record(old, q.addr(), l.size(), n);
        }
        q
    }
}

// One query per process. Keep tests that do not exercise the observer disarmed.
pub fn start() {
    assert!(!ON.load(SeqCst) && seq() == 0);
    ON.store(true, SeqCst);
}
pub fn seq() -> usize {
    ORDINAL.load(SeqCst)
}
pub fn peak() -> isize {
    PEAK.load(SeqCst)
}

#[derive(Debug, Serialize)]
pub struct Event {
    seq: usize,
    id: usize,
    before: usize,
    after: usize,
    live: isize,
}

#[derive(Serialize)]
pub struct Log {
    pub key_id: usize,
    pub count_id: usize,
    pub events: Vec<Event>,
}

// An allocation keeps its logical ID across successful reallocations. A
// later reuse of a freed address gets a new ID. Never serialize addresses.
pub fn finish(mark: usize, outputs: [usize; 2]) -> crate::Result<Log> {
    ON.store(false, SeqCst);
    let slots = LOG.get(..USED.load(SeqCst)).ok_or("event overflow")?;
    let raw = slots
        .iter()
        .map(|slot| slot.each_ref().map(|a| a.load(SeqCst)));
    identify(raw, mark, outputs)
}

fn identify(
    raw: impl Iterator<Item = [usize; 6]>,
    mark: usize,
    outputs: [usize; 2],
) -> crate::Result<Log> {
    let mut active = BTreeMap::new();
    let mut ids = [0; 2];
    let mut events = Vec::new();
    for [seq, old, new, before, after, live] in raw {
        let id = if before >= MIN {
            let (id, previous) = active.remove(&old).ok_or("unmatched large allocation")?;
            if previous != before {
                return Err("allocation size changed".into());
            }
            id
        } else {
            seq
        };
        if after >= MIN && active.insert(new, (id, after)).is_some() {
            return Err("duplicate live address".into());
        }
        if seq <= mark {
            ids = outputs.map(|a| active.get(&a).map_or(0, |(id, _)| *id));
        }
        events.push(Event {
            seq,
            id,
            before,
            after,
            live: live as isize,
        });
    }
    if ids.contains(&0) || ids[0] == ids[1] || !active.is_empty() {
        return Err("missing output lineage or surviving large allocation".into());
    }
    Ok(Log {
        key_id: ids[0],
        count_id: ids[1],
        events,
    })
}

#[test]
fn lineage_survives_moves_but_not_address_reuse() {
    let raw = [
        [1, 0, 10, 0, MIN, 0],
        [2, 10, 20, MIN, 2 * MIN, 0],
        [3, 0, 10, 0, MIN, 0],
        [4, 20, 0, 2 * MIN, 0, 0],
        [5, 10, 0, MIN, 0, 0],
    ];
    let log = identify(raw.into_iter(), 3, [20, 10]).unwrap();
    assert_eq!((log.key_id, log.count_id), (1, 3));
    assert!(identify(raw.into_iter().skip(1), 3, [20, 10]).is_err());
    assert!(identify(raw.into_iter().take(4), 3, [20, 10]).is_err());
}
