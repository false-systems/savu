//! Offline evaluation. Exit unsuccessfully on model misses, execution errors,
//! malformed evidence, partial schedules and unexpected admission outcomes.
use crate::{
    Result, digest,
    predictor::{Forecast, Input, Predictions},
    runner::{Fixture, Outcome},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Observations {
    pub predictions_sha256: String,
    pub fixtures_sha256: String,
    pub fixtures: Vec<Fixture>,
    pub isolated: bool,
    pub outcomes: Vec<crate::runner::Trial>,
}

fn evaluate(i: &Input, prediction: &Forecast, f: &Fixture, o: &Outcome) -> (bool, Value) {
    let expected = match prediction {
        Forecast::Unknown(_) => "unsupported",
        Forecast::Estimated(_) if i.strict => "strict_refusal",
        Forecast::Estimated(e) if e.budget < e.total => "budget_refusal",
        _ => "complete",
    };
    let mut failures = Vec::new();
    let mut summary = json!({"id":i.id,"expected":expected});
    let actual = match o {
        Outcome::Unsupported => "unsupported",
        Outcome::StrictRefusal => "strict_refusal",
        Outcome::BudgetRefusal => "budget_refusal",
        Outcome::Failed(reason) => {
            summary["reason"] = json!(reason);
            "failed"
        }
        Outcome::Complete(m) => {
            if let Forecast::Estimated(e) = prediction {
                if m.work_peak == 0
                    || m.allocator_peak < m.work_peak
                    || m.engine_peak == 0
                    || m.elapsed_us == 0
                    || m.result_capacity < 16 * f.groups
                    || m.verified_groups != f.groups
                    || m.response_bytes != 16 * f.groups
                    || m.final_reserved != 0
                    || m.kernel
                        .as_ref()
                        .is_some_and(|k| k.samples < 2 || k.sampled_max < k.baseline)
                    || [m.result_held, m.response_held, m.after_drop]
                        .iter()
                        .any(|&v| i128::from(v) > i128::from(m.allocator_peak))
                {
                    failures.push("inconsistent observation");
                }
                for (field, observed, predicted) in [
                    ("work", m.work_peak, e.work),
                    ("total", m.allocator_peak, e.total),
                    ("engine_pool", m.engine_peak, e.engine_pool),
                    ("result_capacity", m.result_capacity, e.result_capacity),
                    ("response_bound", m.response_bytes, e.response_bound),
                ] {
                    if observed > predicted {
                        failures.push(field);
                    }
                }
                summary["estimated_bytes"] = json!(e.total);
                summary["observed_bytes"] = json!(m.allocator_peak);
                if m.allocator_peak > 0 {
                    summary["excess_pct"] = json!(
                        ((e.total as f64 / m.allocator_peak as f64 - 1.) * 10000.).round() / 100.
                    );
                }
            }
            "complete"
        }
    };
    if actual != expected {
        failures.push("unexpected outcome");
    }
    summary["actual"] = json!(actual);
    summary["failures"] = json!(failures);
    (failures.is_empty(), summary)
}

pub fn check(p: &Predictions, hash: &str, obs: &Observations) -> Result<(bool, Value)> {
    if obs.predictions_sha256 != hash
        || obs.fixtures_sha256 != digest(&serde_json::to_vec(&obs.fixtures)?)
        || p.cases.len() != obs.outcomes.len()
        || p.cases.len() != obs.fixtures.len()
    {
        return Err("prediction/fixture digest or schedule length mismatch".into());
    }
    let mut failed = 0;
    let mut complete = 0;
    let mut cases = Vec::new();
    for (((input, forecast), fixture), outcome) in
        p.cases.iter().zip(&obs.fixtures).zip(&obs.outcomes)
    {
        fixture.validate(input)?;
        if outcome.id != input.id {
            return Err("trial out of order".into());
        }
        match (&outcome.isolation, obs.isolated) {
            (Some(k), true) if k.valid(forecast.physical_limit()) => (),
            (None, false) => (),
            (None, true) if matches!(outcome.outcome, Outcome::Failed(_)) => (),
            _ => return Err(format!("invalid cgroup evidence: {}", input.id).into()),
        }
        let outcome = &outcome.outcome;
        let (pass, row) = evaluate(input, forecast, fixture, outcome);
        failed += usize::from(!pass);
        complete += usize::from(matches!(outcome, Outcome::Complete(_)));
        cases.push(row);
    }
    Ok((
        failed == 0,
        json!({"completed":complete,"failed":failed,"cases":cases}),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        predictor::{forecast, predict},
        runner::{Metrics, Order},
    };

    #[test]
    fn detect_misses_and_missing_or_unexpected_results() {
        let i = Input {
            id: "a".into(),
            shape: "int64_count".into(),
            rows: 1024,
            batch_rows: 1024,
            domain: None,
            budget_pct: 100,
            strict: false,
        };
        let f = Fixture {
            id: i.id.clone(),
            groups: 1024,
            order: Order::Cyclic,
        };
        let predictions = predict(vec![i.clone()]).unwrap();
        let forecast = forecast(&i);
        let Forecast::Estimated(e) = &forecast else {
            panic!()
        };
        let mut m = Metrics {
            work_peak: e.work,
            allocator_peak: e.total,
            engine_peak: e.engine_pool,
            result_capacity: e.result_capacity,
            response_bytes: e.response_bound,
            result_held: 0,
            response_held: 0,
            after_drop: 0,
            kernel: None,
            elapsed_us: 10,
            verified_groups: f.groups,
            final_reserved: 0,
        };
        assert!(evaluate(&i, &forecast, &f, &Outcome::Complete(m.clone())).0);
        m.work_peak += 1;
        assert!(!evaluate(&i, &forecast, &f, &Outcome::Complete(m)).0);
        assert!(!evaluate(&i, &forecast, &f, &Outcome::BudgetRefusal).0);
        let fixtures = vec![f];
        let obs = Observations {
            predictions_sha256: "a".into(),
            fixtures_sha256: digest(&serde_json::to_vec(&fixtures).unwrap()),
            fixtures,
            isolated: false,
            outcomes: vec![],
        };
        assert!(check(&predictions, "a", &obs).is_err());
    }
}
