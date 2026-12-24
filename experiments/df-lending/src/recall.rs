// Keep arithmetic wider than the byte counters at the model boundary.
pub fn required(capacity: usize, other: usize, floor: usize, borrowed: usize) -> u128 {
    (other as u128 + floor as u128 + borrowed as u128).saturating_sub(capacity as u128)
}

pub fn lend(
    capacity: usize,
    other: usize,
    floor: usize,
    borrowed: usize,
    guaranteed: usize,
) -> bool {
    guaranteed <= borrowed && required(capacity, other, floor, borrowed) <= guaranteed as u128
}

pub fn fits(capacity: usize, other: usize, floor: usize, borrowed: usize, returned: usize) -> bool {
    returned <= borrowed
        && other as u128 + floor as u128 + (borrowed - returned) as u128 <= capacity as u128
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lean_scenarios() {
        let data: serde_json::Value =
            serde_json::from_str(include_str!("../../../vectors/lending/recall.json")).unwrap();
        let cases = data["scenarios"].as_array().unwrap();
        assert!(!cases.is_empty());
        for v in cases {
            let get = |key: &str| usize::try_from(v[key].as_u64().unwrap()).unwrap();
            let [c, o, f, b, g, r, d] = [
                "capacity",
                "other",
                "floor",
                "borrowed",
                "guaranteed",
                "returned",
                "extra",
            ]
            .map(get);
            assert_eq!(required(c, o, f, b), get("need") as u128, "{v}");
            assert_eq!(lend(c, o, f, b, g), v["lend"].as_bool().unwrap(), "{v}");
            assert_eq!(
                fits(c, o + d, f, b, r),
                v["grant"].as_bool().unwrap(),
                "{v}"
            );
        }
    }

    #[test]
    fn threshold_is_exact() {
        for c in 0..=14 {
            for o in 0..=c {
                for f in 0..=c - o {
                    for b in 0..=c {
                        for g in 0..=b {
                            assert_eq!(lend(c, o, f, b, g), (g..=b).all(|r| fits(c, o, f, b, r)));
                        }
                    }
                }
            }
        }
        let max = usize::MAX;
        assert!(!lend(max, max, 1, max, max));
        assert!(!fits(max, max, 1, max, max));
        assert!(!lend(4, 0, 2, 2, 3));
        assert!(!fits(4, 0, 2, 2, 3));
    }
}
