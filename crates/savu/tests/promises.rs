//! Check the checker: valid states can still be the wrong result of an operation.

mod common;

use common::check_promises;
use savu::ledger::{Buffer, Class, Consumer, Ledger, Op};

fn elastic(id: u64, reservation: u64, priority: u64) -> Consumer {
    Consumer {
        id,
        kind: Class::Elastic,
        reservation,
        priority,
        floor: 0,
    }
}

fn ledger(consumers: Vec<Consumer>, buffers: Vec<Buffer>) -> Ledger {
    Ledger::new(200, consumers, buffers, 0, 0).unwrap()
}

fn rejects(before: &Ledger, op: &Op, wrong: &Ledger, accepted: bool) {
    // The same input must accept the real implementation's result. This keeps
    // a checker that rejects every transition from satisfying these tests.
    let mut correct = before.clone();
    let result = correct.step(op);
    check_promises(before, op, &correct, result.is_ok()).unwrap();
    assert!(
        check_promises(before, op, wrong, accepted).is_err(),
        "accepted wrong result of {op:?}: {wrong:?}"
    );
}

#[test]
fn rejects_reclaim_in_the_wrong_priority_order() {
    let before = ledger(vec![elastic(0, 40, 0), elastic(1, 40, 1)], vec![]);
    let wrong = ledger(vec![elastic(0, 40, 0), elastic(1, 20, 1)], vec![]);
    rejects(&before, &Op::Reclaim { bytes: 20 }, &wrong, true);
}

#[test]
fn rejects_reclaim_in_the_wrong_id_order_on_a_tie() {
    let before = ledger(vec![elastic(1, 40, 0), elastic(0, 40, 0)], vec![]);
    let wrong = ledger(vec![elastic(1, 20, 0), elastic(0, 40, 0)], vec![]);
    rejects(&before, &Op::Reclaim { bytes: 20 }, &wrong, true);
}

#[test]
fn rejects_reclaim_that_frees_nothing() {
    let before = ledger(vec![elastic(0, 40, 0)], vec![]);
    rejects(&before, &Op::Reclaim { bytes: 20 }, &before, true);
}

#[test]
fn rejects_reclaim_that_frees_too_much() {
    let before = ledger(vec![elastic(0, 40, 0)], vec![]);
    let wrong = ledger(vec![elastic(0, 0, 0)], vec![]);
    rejects(&before, &Op::Reclaim { bytes: 20 }, &wrong, true);
}

#[test]
fn rejects_an_unnecessary_reclaim_refusal() {
    let before = ledger(vec![elastic(0, 40, 0)], vec![]);
    rejects(&before, &Op::Reclaim { bytes: 20 }, &before, false);
}

fn protected() -> Ledger {
    ledger(
        vec![Consumer {
            id: 0,
            kind: Class::Protected,
            reservation: 0,
            priority: 0,
            floor: 100,
        }],
        vec![],
    )
}

#[test]
fn rejects_refusing_an_available_floor() {
    let before = protected();
    rejects(
        &before,
        &Op::Reserve {
            consumer: 0,
            bytes: 20,
        },
        &before,
        false,
    );
}

#[test]
fn rejects_granting_less_than_the_requested_floor() {
    let before = protected();
    rejects(
        &before,
        &Op::Reserve {
            consumer: 0,
            bytes: 20,
        },
        &before,
        true,
    );
}

fn shared(size: u64, holders: Vec<u64>) -> Ledger {
    ledger(
        vec![elastic(0, 0, 0), elastic(1, 0, 1)],
        vec![Buffer {
            id: 7,
            size,
            holders,
        }],
    )
}

#[test]
fn rejects_counting_a_shared_buffer_twice_on_join() {
    let before = shared(40, vec![0]);
    let wrong = shared(80, vec![0, 1]);
    rejects(
        &before,
        &Op::Share {
            buffer: 7,
            consumer: 1,
            size: 40,
        },
        &wrong,
        true,
    );
}

#[test]
fn rejects_a_join_that_does_not_record_the_holder() {
    let before = shared(40, vec![0]);
    rejects(
        &before,
        &Op::Share {
            buffer: 7,
            consumer: 1,
            size: 40,
        },
        &before,
        true,
    );
}

#[test]
fn rejects_freeing_a_buffer_while_another_holder_remains() {
    let before = shared(40, vec![0, 1]);
    let wrong = ledger(before.consumers().to_vec(), vec![]);
    rejects(
        &before,
        &Op::Unshare {
            buffer: 7,
            consumer: 0,
        },
        &wrong,
        true,
    );
}

#[test]
fn rejects_keeping_a_buffer_after_its_last_holder_leaves() {
    let before = shared(40, vec![0]);
    rejects(
        &before,
        &Op::Unshare {
            buffer: 7,
            consumer: 0,
        },
        &before,
        true,
    );
}

#[test]
fn checks_charge_beyond_u64_without_overflowing() {
    let before = Ledger::new(u64::MAX, vec![], vec![], u64::MAX, u64::MAX).unwrap();
    let mut after = before.clone();
    let op = Op::ShrinkDebt { bytes: u64::MAX };
    after.step(&op).unwrap();
    check_promises(&before, &op, &after, true).unwrap();
    assert_eq!(after.debt(), u64::MAX);
    assert_eq!(after.overrun(), 0);
}
