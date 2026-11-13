//! Replays every scenario in `vectors/`, the same files the Lean model replays
//! (`lake exe savu-vectors`). Each operation's result and the end state must
//! match the expected values. After every step it also checks what the Lean
//! theorems promise, because this Rust copy is tested, not proved.

use std::fs;
use std::path::{Path, PathBuf};

mod common;

use common::check_promises;
use savu::ledger::{Buffer, Class, Consumer, Ledger, Op};
use savu::settle::{Event, Settle};
use serde_json::Value;

/// The repository root: the nearest directory above the current one that holds
/// both `vectors/` and `spec/`.
fn repo_root() -> PathBuf {
    let start = std::env::current_dir()
        .expect("current directory")
        .canonicalize()
        .expect("canonical");
    let mut dir = start.as_path();
    loop {
        if dir.join("vectors").is_dir() && dir.join("spec").is_dir() {
            return dir.to_path_buf();
        }
        dir = dir
            .parent()
            .unwrap_or_else(|| panic!("no vectors/ above {}", start.display()));
    }
}

fn nat(j: &Value, k: &str) -> Result<u64, String> {
    j.get(k)
        .ok_or(format!("missing field \"{k}\""))?
        .as_u64()
        .ok_or(format!("field \"{k}\" is not a natural number"))
}

fn arr<'a>(j: &'a Value, k: &str) -> Result<&'a Vec<Value>, String> {
    j.get(k)
        .ok_or(format!("missing field \"{k}\""))?
        .as_array()
        .ok_or(format!("field \"{k}\" is not an array"))
}

fn text<'a>(j: &'a Value, k: &str) -> Result<&'a str, String> {
    j.get(k)
        .ok_or(format!("missing field \"{k}\""))?
        .as_str()
        .ok_or(format!("field \"{k}\" is not a string"))
}

fn consumer(j: &Value) -> Result<Consumer, String> {
    let kind = match text(j, "kind")? {
        "Protected" => Class::Protected,
        "Elastic" => Class::Elastic,
        other => return Err(format!("unknown kind \"{other}\"")),
    };
    Ok(Consumer {
        id: nat(j, "id")?,
        kind,
        reservation: nat(j, "reservation")?,
        priority: nat(j, "priority")?,
        floor: nat(j, "floor")?,
    })
}

fn buffer(j: &Value) -> Result<Buffer, String> {
    let holders = arr(j, "holders")?
        .iter()
        .map(|h| {
            h.as_u64()
                .ok_or("a holder is not a natural number".to_string())
        })
        .collect::<Result<_, _>>()?;
    Ok(Buffer {
        id: nat(j, "id")?,
        size: nat(j, "size")?,
        holders,
    })
}

fn ledger(j: &Value) -> Result<Ledger, String> {
    let consumers = arr(j, "consumers")?
        .iter()
        .map(consumer)
        .collect::<Result<_, _>>()?;
    let buffers = arr(j, "buffers")?
        .iter()
        .map(buffer)
        .collect::<Result<_, _>>()?;
    Ledger::new(
        nat(j, "capacity")?,
        consumers,
        buffers,
        nat(j, "debt")?,
        nat(j, "overrun")?,
    )
    .map_err(|m| format!("not a valid ledger: {m}"))
}

fn op(j: &Value) -> Result<Op, String> {
    Ok(match text(j, "op")? {
        "reserve" => Op::Reserve {
            consumer: nat(j, "consumer")?,
            bytes: nat(j, "bytes")?,
        },
        "release" => Op::Release {
            consumer: nat(j, "consumer")?,
            bytes: nat(j, "bytes")?,
        },
        "share" => Op::Share {
            buffer: nat(j, "buffer")?,
            consumer: nat(j, "consumer")?,
            size: nat(j, "size")?,
        },
        "unshare" => Op::Unshare {
            buffer: nat(j, "buffer")?,
            consumer: nat(j, "consumer")?,
        },
        "grow_debt" => Op::GrowDebt {
            bytes: nat(j, "bytes")?,
        },
        "shrink_debt" => Op::ShrinkDebt {
            bytes: nat(j, "bytes")?,
        },
        "reclaim" => Op::Reclaim {
            bytes: nat(j, "bytes")?,
        },
        other => return Err(format!("unknown op \"{other}\"")),
    })
}

fn event(j: &Value) -> Result<Event, String> {
    let thread = usize::try_from(nat(j, "thread")?).map_err(|e| e.to_string())?;
    Ok(match text(j, "event")? {
        "add" => Event::Add {
            thread,
            bytes: nat(j, "bytes")?,
        },
        "exit" => Event::Exit { thread },
        other => return Err(format!("unknown event \"{other}\"")),
    })
}

fn check_ledger(sc: &Value) -> Result<(), String> {
    let mut l = ledger(sc.get("start").ok_or("missing field \"start\"")?)?;
    let expect = sc.get("expect").ok_or("missing field \"expect\"")?;
    let want: Vec<&str> = arr(expect, "results")?
        .iter()
        .map(|r| r.as_str().unwrap_or("?"))
        .collect();
    let mut got = Vec::new();
    for o in arr(sc, "ops")? {
        let o = op(o)?;
        let before = l.clone();
        let result = l.step(&o);
        got.push(match result {
            Ok(()) => "ok",
            Err(r) => r.name(),
        });
        check_promises(&before, &o, &l, result.is_ok()).map_err(|e| format!("after {o:?}: {e}"))?;
    }
    if got != want {
        return Err(format!("results {got:?} but expected {want:?}"));
    }
    let end = ledger(expect.get("end").ok_or("missing field \"end\"")?)?;
    if l != end {
        return Err(format!("end state {l:?} but expected {end:?}"));
    }
    Ok(())
}

fn check_settle(sc: &Value) -> Result<(), String> {
    let events = arr(sc, "events")?
        .iter()
        .map(event)
        .collect::<Result<Vec<_>, _>>()?;
    let threads = usize::try_from(nat(sc, "threads")?).map_err(|e| e.to_string())?;
    let mut s = Settle::init(nat(sc, "threshold")?, threads);
    s.run(&events);
    let expect = sc.get("expect").ok_or("missing field \"expect\"")?;
    let global = nat(expect, "global")?;
    let locals: Vec<u64> = arr(expect, "locals")?
        .iter()
        .map(|v| v.as_u64().unwrap_or(u64::MAX))
        .collect();
    if s.global != global || s.locals != locals {
        return Err(format!(
            "global {}, locals {:?}; expected {global}, {locals:?}",
            s.global, s.locals
        ));
    }
    Ok(())
}

fn replay(dir: &Path) -> (usize, Vec<String>) {
    let mut files: Vec<PathBuf> = fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", dir.display()))
        .map(|e| e.expect("directory entry").path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    files.sort();
    let mut total = 0;
    let mut failures = Vec::new();
    for file in &files {
        let name = file.file_name().unwrap().to_string_lossy().into_owned();
        let doc: Value = serde_json::from_str(&fs::read_to_string(file).expect("read vector file"))
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        let scenarios = doc
            .get("scenarios")
            .and_then(Value::as_array)
            .unwrap_or_else(|| panic!("{name}: no scenarios"));
        for sc in scenarios {
            total += 1;
            let title = sc
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("(no name)");
            let outcome = if sc.get("events").is_some() {
                check_settle(sc)
            } else {
                check_ledger(sc)
            };
            if let Err(why) = outcome {
                failures.push(format!("{name}: {title}: {why}"));
            }
        }
    }
    (total, failures)
}

#[test]
fn every_vector_matches() {
    let (total, failures) = replay(&repo_root().join("vectors"));
    assert!(total > 0, "no scenarios found");
    assert!(
        failures.is_empty(),
        "{} of {total} scenarios failed:\n{}",
        failures.len(),
        failures.join("\n")
    );
}
