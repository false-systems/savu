//! A single serial dispatcher's access to Savu in the server's own cgroup.
use savu::{PressureError, PressureGuard, cgroup};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::time::Duration;

const MIB: u64 = 1 << 20;
const WINDOW: u64 = 384 * MIB;
const LIMIT: u64 = 6144 * MIB;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener = UnixListener::bind("guard.sock")?;
    let (mut output, _) = listener.accept()?;
    let input = BufReader::new(output.try_clone()?);
    let mut guard = None;
    let mut permit = None;
    for line in input.lines() {
        let line = line?;
        match line.as_str() {
            "begin" if permit.is_none() => {
                let observation = cgroup::read_headroom()?;
                if observation.limit != LIMIT || observation.remaining() <= WINDOW {
                    return Err("unexpected limiting cgroup or insufficient initial room".into());
                }
                // Reset the experimental allowance only between serial pairs.
                let allowance = observation.remaining() - WINDOW;
                guard = Some(PressureGuard::new(allowance, Duration::from_millis(250))?);
                writeln!(output, "begin {} {allowance}", observation.current)?;
            }
            "heavy" | "point" if permit.is_none() => {
                let bytes = if line == "heavy" { 368 * MIB } else { 16 * MIB };
                let guard = guard.as_ref().ok_or("no trial")?;
                match guard.try_reserve(bytes) {
                    Ok(p) => {
                        permit = Some(p);
                        writeln!(output, "admit {bytes} {}", guard.pending()?)?;
                    }
                    Err(PressureError::InsufficientHeadroom { available, .. }) => {
                        writeln!(output, "wait {bytes} {available}")?;
                    }
                    Err(e) => return Err(e.into()),
                }
            }
            "release" if permit.is_some() => {
                drop(permit.take());
                writeln!(output, "released {}", guard.as_ref().unwrap().pending()?)?;
            }
            _ => return Err("invalid transition".into()),
        }
    }
    Ok(())
}
