//! Run in a private, memory-limited Linux cgroup. See the README for a command.
//! The host owns the disposable data. Savu only asks how much it may discard.

use std::io;
use std::num::NonZeroU64;
use std::thread;
use std::time::{Duration, Instant};

use savu::{PressureGuard, RecheckPolicy, cgroup};

const MIB: u64 = 1 << 20;
const BLOCK: u64 = 8 * MIB;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Constrain the example to 92 MiB of new growth inside a larger cgroup.
    let room = cgroup::read_headroom()?.remaining();
    if room < 192 * MIB {
        return Err("run in a private cgroup with at least 192 MiB free".into());
    }
    let guard = PressureGuard::new(room - 92 * MIB, Duration::from_secs(1))?;
    let build = guard.try_reserve(8 * BLOCK)?;
    let mut scratch: Vec<_> = (0..8).map(|_| vec![1u8; BLOCK as usize]).collect();
    std::hint::black_box(&scratch);
    drop(build); // All pages have been touched and are still resident.

    let worker = guard.try_reserve(16 * MIB)?;
    let policy = RecheckPolicy {
        max_release: 4 * BLOCK,
        release_unit: NonZeroU64::new(BLOCK).unwrap(),
        padding: 0,
        min_remaining: Duration::from_millis(100),
        retry_interval: Duration::from_secs(1),
    };
    let start = Instant::now();
    let grant = thread::scope(|scope| {
        scope.spawn(move || {
            thread::sleep(Duration::from_millis(150));
            drop(worker); // The worker abandons its planned growth.
        });
        guard.reserve_until(48 * MIB, start + Duration::from_secs(3), policy, |bytes| {
            let blocks = (bytes / BLOCK) as usize;
            scratch.truncate(scratch.len() - blocks);
            println!("Host discarded {} MiB of scratch", bytes / MIB);
            Ok::<_, io::Error>(())
        })
    })?;
    println!(
        "Granted {} MiB after {} ms with {} MiB of scratch retained",
        grant.bytes() / MIB,
        start.elapsed().as_millis(),
        scratch.len() as u64 * BLOCK / MIB
    );
    let output = vec![2u8; grant.bytes() as usize];
    std::hint::black_box((&scratch, &output));
    drop(grant);
    assert_eq!(guard.pending()?, 0);
    Ok(())
}
