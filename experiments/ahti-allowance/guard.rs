//! One shared Savu guard for a FIFO dispatcher with several HTTP requests in flight.
use savu::{GrowthPermit, PressureError, PressureGuard, cgroup};
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::time::Duration;

const MIB: u64 = 1 << 20;
const WINDOW: u64 = 512 * MIB;
const LIMIT: u64 = 6144 * MIB;
const BASE: u64 = LIMIT - (961 * MIB + MIB / 4);

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener = UnixListener::bind("guard.sock")?;
    let (mut output, _) = listener.accept()?;
    let input = BufReader::new(output.try_clone()?);
    let mut guard = None;
    let mut live = BTreeMap::<u64, GrowthPermit>::new();
    for line in input.lines() {
        let line = line?;
        let words = line.split_whitespace().collect::<Vec<_>>();
        match words.as_slice() {
            ["begin"] if live.is_empty() => {
                let observation = cgroup::read_headroom()?;
                if observation.limit != LIMIT || observation.remaining() <= WINDOW {
                    return Err("unexpected limiting cgroup or insufficient initial room".into());
                }
                let allowance = BASE;
                guard = Some(PressureGuard::new(allowance, Duration::from_millis(250))?);
                writeln!(output, "begin {} {allowance}", observation.current)?;
            }
            ["budget", extra] if guard.is_some() && live.is_empty() => {
                let extra: u64 = extra.parse()?;
                if ![0, MIB, 4 * MIB, 16 * MIB].contains(&extra) {
                    return Err("unplanned margin".into());
                }
                let allowance = BASE + extra;
                guard = Some(PressureGuard::new(allowance, Duration::from_millis(250))?);
                writeln!(output, "budget {extra} {allowance}")?;
            }
            ["reserve", id, amount] => {
                let id = id.parse()?;
                let bytes: u64 = amount.parse()?;
                if live.contains_key(&id) || !(1..=WINDOW).contains(&bytes) {
                    return Err("invalid or duplicate request".into());
                }
                let guard = guard.as_ref().ok_or("no trial")?;
                match guard.try_reserve(bytes) {
                    Ok(permit) => {
                        live.insert(id, permit);
                        writeln!(output, "admit {id} {}", guard.pending()?)?;
                    }
                    Err(PressureError::InsufficientHeadroom { available, .. }) => {
                        writeln!(output, "wait {id} {} {available}", guard.pending()?)?;
                    }
                    Err(e) => return Err(e.into()),
                }
            }
            ["release", id] => {
                let id: u64 = id.parse()?;
                drop(live.remove(&id).ok_or("unknown request")?);
                writeln!(
                    output,
                    "released {id} {}",
                    guard.as_ref().unwrap().pending()?
                )?;
            }
            _ => return Err("invalid transition".into()),
        }
    }
    Ok(())
}
