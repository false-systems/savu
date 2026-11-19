//! Many random operation sequences on small ledgers, each step checked against
//! what the Lean theorems promise. Lean proves the model; this tests that the
//! Rust copy keeps the same promises on paths the vectors do not cover.
//!
//! The generator is seeded, so a failure names a seed that reproduces it.

mod common;

use common::check_promises;
use savu::ledger::{Class, Consumer, Ledger, Op};

/// xorshift64: small, deterministic, no dependency.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    /// A number in `0..n`.
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

fn random_ledger(rng: &mut Rng) -> Ledger {
    let capacity = rng.below(300);
    let count = 1 + rng.below(5);
    let consumers = (0..count)
        .map(|id| {
            let protected = rng.below(2) == 0;
            Consumer {
                id,
                kind: if protected {
                    Class::Protected
                } else {
                    Class::Elastic
                },
                reservation: 0,
                priority: rng.below(4),
                floor: if protected { rng.below(120) } else { 0 },
            }
        })
        .collect();
    Ledger::fresh(capacity, consumers).expect("a fresh ledger with valid floors")
}

fn random_op(rng: &mut Rng) -> Op {
    // Ids reach one past the consumers and buffers that exist, so unknown ids
    // are exercised too.
    let consumer = rng.below(6);
    let buffer = rng.below(4);
    let bytes = rng.below(150);
    match rng.below(7) {
        0 => Op::Reserve { consumer, bytes },
        1 => Op::Release {
            consumer,
            bytes: bytes / 3,
        },
        2 => Op::Share {
            buffer,
            consumer,
            size: 16 * (buffer + 1),
        },
        3 => Op::Unshare { buffer, consumer },
        4 => Op::GrowDebt { bytes },
        5 => Op::ShrinkDebt { bytes: bytes / 2 },
        _ => Op::Reclaim { bytes },
    }
}

#[test]
fn random_sequences_keep_the_checked_properties() {
    let mut accepted = 0;
    let mut refused = 0;
    let mut overrun_seen = 0;
    for seed in 1..=4000u64 {
        let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let mut l = random_ledger(&mut rng);
        for step in 0..40 {
            let op = random_op(&mut rng);
            let before = l.clone();
            let result = l.step(&op);
            match result {
                Ok(()) => accepted += 1,
                Err(_) => refused += 1,
            }
            if l.overrun() > 0 {
                overrun_seen += 1;
            }
            if let Err(why) = check_promises(&before, &op, &l, result.is_ok()) {
                panic!("seed {seed}, step {step}, {op:?}: {why}\nbefore: {before:?}\nafter: {l:?}");
            }
        }
    }
    // The run must reach the interesting states, or it proves little.
    assert!(
        accepted > 10_000,
        "only {accepted} operations were accepted"
    );
    assert!(refused > 10_000, "only {refused} operations were refused");
    assert!(
        overrun_seen > 1_000,
        "overrun appeared only {overrun_seen} times"
    );
}
