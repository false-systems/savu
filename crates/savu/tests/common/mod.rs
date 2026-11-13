//! Shared by the test files: what the Lean theorems promise about one step,
//! checked on the Rust copy of the ledger.

use savu::ledger::{Class, Ledger, Op};

pub fn check_promises(
    before: &Ledger,
    op: &Op,
    after: &Ledger,
    accepted: bool,
) -> Result<(), String> {
    // step_valid: the ledger after a step is one `Ledger::new` accepts.
    Ledger::new(
        after.capacity(),
        after.consumers().to_vec(),
        after.buffers().to_vec(),
        after.debt(),
        after.overrun(),
    )
    .map_err(|m| format!("not a valid ledger after the step: {m}"))?;
    // conservation and overrun_means_exhausted
    if after.total() > after.capacity() {
        return Err(format!(
            "total {} passed capacity {}",
            after.total(),
            after.capacity()
        ));
    }
    if after.overrun() > 0 && (after.room() != 0 || after.elastic() != 0) {
        return Err("overrun while room or Elastic memory is left".into());
    }
    // protection
    for c in before
        .consumers()
        .iter()
        .filter(|c| c.kind == Class::Protected)
    {
        let own_release = matches!(op, Op::Release { consumer, .. } if *consumer == c.id);
        if !own_release && after.reservation_of(c.id) < c.reservation {
            return Err(format!("Protected consumer {} was lowered", c.id));
        }
    }
    // charge_kept and grow_debt_charges_exactly
    let charge = |l: &Ledger| l.debt() + l.overrun();
    let expected = match (op, accepted) {
        (Op::GrowDebt { bytes }, true) => charge(before) + bytes,
        (Op::ShrinkDebt { bytes }, true) => charge(before) - bytes,
        _ => charge(before),
    };
    if charge(after) != expected {
        return Err(format!(
            "unclaimed charge {} but expected {expected}",
            charge(after)
        ));
    }
    // A refused operation changes nothing.
    if !accepted && after != before {
        return Err("a refused operation changed the ledger".into());
    }
    Ok(())
}
