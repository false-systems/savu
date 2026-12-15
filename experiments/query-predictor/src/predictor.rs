//! The forecast sees only declared input constraints. No generated keys,
//! realized cardinalities, timing data or previous observations enter here.
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const SQL: &str = "SELECT key, COUNT(*) AS n FROM t GROUP BY key";
pub const VERSION: &str = "int64-count-v1";

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub id: String,
    pub shape: String,
    pub rows: u64,
    pub batch_rows: u64,
    pub domain: Option<u64>,
    pub budget_pct: u64,
    pub strict: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Estimate {
    pub group_cap: u64,
    pub input: u64,
    pub stable: u64,
    pub overlap: u64,
    pub scratch: u64,
    pub allowance: u64,
    pub engine_pool: u64,
    pub result_capacity: u64,
    pub work: u64,
    // Only the two-i64-per-group wire payload has a hard size bound.
    pub response_bound: u64,
    pub total: u64,
    pub budget: u64,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Forecast {
    Estimated(Estimate),
    Unknown(String),
}

impl Forecast {
    pub fn physical_limit(&self) -> u64 {
        // Separate test allowance outside the logical pool. Round up to
        // accommodate both 4 KiB and 64 KiB Linux page sizes.
        let budget = match self {
            Self::Estimated(e) => e.budget,
            Self::Unknown(_) => 0,
        };
        (64 << 20) + budget.div_ceil(65536) * 65536
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Predictions {
    pub version: String,
    pub arch: String,
    pub sql: String,
    pub cases: Vec<(Input, Forecast)>,
}

pub fn predict(inputs: Vec<Input>) -> Result<Predictions, String> {
    let mut ids = BTreeSet::new();
    if inputs.is_empty() || inputs.len() > 256 {
        return Err("expected 1..256 cases".into());
    }
    for i in &inputs {
        if i.id.is_empty()
            || i.id.len() > 64
            || i.shape.is_empty()
            || i.shape.len() > 64
            || !i
                .id
                .bytes()
                .chain(i.shape.bytes())
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
            || !ids.insert(&i.id)
            || i.rows == 0
            || i.batch_rows == 0
            || i.domain == Some(0)
            || !(1..=200).contains(&i.budget_pct)
        {
            return Err(format!(
                "invalid dimensions, budget or duplicate id: {}",
                i.id
            ));
        }
    }
    Ok(Predictions {
        version: VERSION.into(),
        sql: SQL.into(),
        arch: std::env::consts::ARCH.into(),
        cases: inputs
            .into_iter()
            .map(|i| {
                let prediction = forecast(&i);
                (i, prediction)
            })
            .collect(),
    })
}

pub fn forecast(i: &Input) -> Forecast {
    if i.shape != "int64_count" {
        return Forecast::Unknown("unsupported shape".into());
    }
    // This ceiling also bounds all arithmetic below (total < 2 GiB).
    if i.rows > 16_000_000
        || !(1024..=65536).contains(&i.batch_rows)
        || !i.batch_rows.is_power_of_two()
    {
        return Forecast::Unknown("outside experiment dimensions".into());
    }
    let width = if cfg!(all(target_arch = "x86_64", target_feature = "sse2")) {
        16
    } else if cfg!(all(
        target_arch = "aarch64",
        target_feature = "neon",
        target_endian = "little"
    )) {
        8
    } else {
        return Forecast::Unknown("unsupported control group layout".into());
    };
    let g = i.rows.min(i.domain.unwrap_or(i.rows));
    let n = i.rows.min(i.batch_rows);
    // hashbrown: seven usable slots per eight buckets for q >= 8.
    let q = (8 * g).div_ceil(7).next_power_of_two().max(8);
    let b = q / 2;
    let table = |buckets| 17 * buckets + width;
    let input = 8 * i.rows;
    let indices = 8 * n.max(4).next_power_of_two();
    let result_capacity = 16 * g.max(4).next_power_of_two();
    let stable = table(q) + result_capacity + indices;
    // At doubling, both tables coexist. Key/count capacities are modeled
    // separately from final capacities, which can double later.
    let overlap = table(b) + table(q) + 16 * b + indices;
    let engine_pool = 14 * q + result_capacity + indices;
    let scratch = 8 * n;
    // Hypothesis, not a proof of planner, batch metadata or runtime costs.
    let allowance = 2 << 20;
    let work = input + stable.max(overlap) + scratch + allowance;
    let response_bound = 16 * g;
    let total = work + response_bound;
    Forecast::Estimated(Estimate {
        group_cap: g,
        input,
        stable,
        overlap,
        scratch,
        allowance,
        engine_pool,
        result_capacity,
        work,
        response_bound,
        total,
        budget: total * i.budget_pct / 100,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn input() -> Input {
        Input {
            id: "test".into(),
            shape: "int64_count".into(),
            rows: 2_000_000,
            batch_rows: 8192,
            domain: None,
            budget_pct: 100,
            strict: false,
        }
    }
    fn estimate(i: Input) -> Estimate {
        let Forecast::Estimated(e) = forecast(&i) else {
            panic!("expected estimate")
        };
        e
    }

    #[test]
    fn unknown_cardinality_uses_rows() {
        let e = estimate(input());
        assert_eq!(e.group_cap, 2_000_000);
        assert_eq!(e.response_bound, 32_000_000);
        assert_eq!(e.engine_pool, 92_340_224);
    }

    #[test]
    fn capacity_boundary_is_not_linear() {
        let before = estimate(Input {
            domain: Some(1 << 20),
            ..input()
        });
        let after = estimate(Input {
            domain: Some((1 << 20) + 1),
            ..input()
        });
        assert_eq!(before.result_capacity, 16 << 20);
        assert_eq!(after.result_capacity, 32 << 20);
        assert_eq!(after.response_bound, before.response_bound + 16);
        assert_eq!(before.overlap, after.overlap);
    }

    #[test]
    fn reject_bad_inputs_before_arithmetic() {
        assert!(predict(vec![input(), input()]).is_err());
        assert!(
            predict(vec![Input {
                domain: Some(0),
                ..input()
            }])
            .is_err()
        );
        assert!(matches!(
            forecast(&Input {
                rows: u64::MAX,
                ..input()
            }),
            Forecast::Unknown(_)
        ));
    }
}
