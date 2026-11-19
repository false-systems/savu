//! Executable ledger properties, not a proof of equivalence to Lean.
//! `promises.rs` feeds this checker wrong transitions as well as correct ones.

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
    // Each field fits in u64; their sum need not. Use a wider oracle than the
    // implementation, including when an accepted growth passes u64::MAX.
    let charge = |l: &Ledger| u128::from(l.debt()) + u128::from(l.overrun());
    let expected = match (op, accepted) {
        (Op::GrowDebt { bytes }, true) => charge(before) + u128::from(*bytes),
        (Op::ShrinkDebt { bytes }, true) => charge(before)
            .checked_sub(u128::from(*bytes))
            .ok_or("accepted shrinking more than the charge")?,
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

    // floor_available: check the premise before considering whether the
    // implementation accepted the operation, so a false refusal is caught.
    if let Op::Reserve { consumer, bytes } = *op
        && let Some(c) = before.consumer(consumer)
    {
        let wanted = u128::from(c.reservation) + u128::from(bytes);
        let floors_fit =
            u128::from(before.floors()) + u128::from(before.shared()) + u128::from(before.debt())
                <= u128::from(before.capacity());
        if c.kind == Class::Protected && wanted <= u128::from(c.floor) && floors_fit && !accepted {
            return Err("refused an available Protected floor".into());
        }
        if accepted && u128::from(after.reservation_of(consumer)) != wanted {
            return Err("accepted reserve did not grant the requested bytes".into());
        }
    }

    if matches!(op, Op::Reclaim { .. }) && !accepted {
        return Err("reclaim cannot be refused".into());
    }
    if !accepted {
        return Ok(());
    }

    // Direct reclaim, debt growth and Protected reserves use the same cut
    // policy. Judge observed cuts, not the implementation's `cut` formula.
    let reclaim = match *op {
        Op::Reclaim { bytes } => Some(bytes),
        Op::GrowDebt { bytes } => Some(bytes.saturating_sub(before.room())),
        Op::Reserve { consumer, bytes } if before.kind_of(consumer) == Some(Class::Protected) => {
            Some(bytes.saturating_sub(before.room()))
        }
        _ => None,
    };
    if let Some(requested) = reclaim {
        check_reclaim(before, after, requested)?;
    }

    // Shared-account conservation is a transition property, not merely an
    // upper bound on the total. Check holders too: a no-op join has the right
    // shared total but would let the first departing holder free it early.
    match *op {
        Op::Share {
            buffer,
            consumer,
            size,
        } => {
            let old = before.buffer(buffer);
            let new = after
                .buffer(buffer)
                .ok_or("shared buffer was not created")?;
            let mut holders = old.map_or_else(Vec::new, |b| b.holders.clone());
            holders.push(consumer);
            let expected =
                u128::from(before.shared()) + if old.is_none() { u128::from(size) } else { 0 };
            if new.size != size || new.holders != holders || u128::from(after.shared()) != expected
            {
                return Err("share changed the size, holders or shared account incorrectly".into());
            }
        }
        Op::Unshare { buffer, consumer } => {
            let old = before
                .buffer(buffer)
                .ok_or("accepted unshare of an unknown buffer")?;
            let holders: Vec<_> = old
                .holders
                .iter()
                .copied()
                .filter(|h| *h != consumer)
                .collect();
            if holders.is_empty() {
                if after.buffer(buffer).is_some()
                    || u128::from(after.shared()) + u128::from(old.size)
                        != u128::from(before.shared())
                {
                    return Err("last holder did not free the buffer exactly once".into());
                }
            } else {
                let new = after
                    .buffer(buffer)
                    .ok_or("freed a buffer with remaining holders")?;
                if new.size != old.size
                    || new.holders != holders
                    || after.shared() != before.shared()
                {
                    return Err(
                        "unshare changed a retained buffer's size, holders or shared account"
                            .into(),
                    );
                }
            }
        }
        _ if after.buffers() != before.buffers() => {
            return Err("an unrelated operation changed shared buffers".into());
        }
        _ => {}
    }
    Ok(())
}

fn check_reclaim(before: &Ledger, after: &Ledger, requested: u64) -> Result<(), String> {
    let wanted = requested.min(before.elastic());
    if before.elastic().checked_sub(after.elastic()) != Some(wanted) {
        return Err(format!(
            "reclaim did not free exactly {wanted} Elastic bytes"
        ));
    }
    for c in before
        .consumers()
        .iter()
        .filter(|c| c.kind == Class::Elastic)
    {
        let remaining = after.reservation_of(c.id);
        if remaining > c.reservation {
            return Err("reclaim increased an Elastic reservation".into());
        }
        if remaining < c.reservation {
            for earlier in before
                .consumers()
                .iter()
                .filter(|d| d.kind == Class::Elastic && (d.priority, d.id) < (c.priority, c.id))
            {
                if after.reservation_of(earlier.id) != 0 {
                    return Err(format!(
                        "cut {} before earlier consumer {} was exhausted",
                        c.id, earlier.id
                    ));
                }
            }
        }
    }
    Ok(())
}
