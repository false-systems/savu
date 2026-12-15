//! Each invocation measures one case. No shared allocator baseline across queries.
#![deny(unsafe_code)]
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::env;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[allow(dead_code)]
#[path = "../../query-predictor/src/observer.rs"]
mod observer;
#[allow(dead_code)]
#[path = "../../query-predictor/src/predictor.rs"]
mod predictor;

#[allow(dead_code)]
mod runner {
    // Reuse the pinned plan checks, host, fixtures and output oracle verbatim.
    include!("../../query-predictor/src/runner.rs");
    include!("trace.rs");

    pub(super) fn untraced(job: &Job, grant: &Estimate) -> Result<Outcome> {
        if job.mode != Mode::Push {
            return Err("only original input construction".into());
        }
        measure(&job.input, &job.fixture, grant)
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Mode {
    Push,
    Exact,
    Hold,
    Early,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Job {
    input: predictor::Input,
    fixture: runner::Fixture,
    mode: Mode,
}

fn estimate(i: &predictor::Input) -> Result<predictor::Estimate> {
    predictor::predict(vec![i.clone()])?;
    if i.strict || i.budget_pct != 100 {
        return Err("only experimental 100% budgets".into());
    }
    match predictor::forecast(i) {
        predictor::Forecast::Estimated(e) => Ok(e),
        _ => Err("unsupported".into()),
    }
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let result = match args.as_slice() {
        [cmd, input] if cmd == "forecast" => {
            json!(estimate(&serde_json::from_str(input)?)?)
        }
        [cmd, job, additional] if cmd == "measure" => {
            let job: Job = serde_json::from_str(job)?;
            let mut e = estimate(&job.input)?;
            job.fixture.validate(&job.input)?;
            let extra: u64 = additional.parse()?;
            if extra > 64 << 20 {
                return Err("extra grant outside experiment".into());
            }
            e.work += extra;
            e.total += extra;
            e.budget += extra;
            let limit = predictor::Forecast::Estimated(e.clone()).physical_limit();
            if !observer::Isolation::read()?.valid(limit) {
                return Err("wrong worker cgroup".into());
            }
            let outcome = runner::untraced(&job, &e)?;
            json!({"grant":e,"outcome":outcome,"isolation":observer::Isolation::read()?})
        }
        [cmd, job] if cmd == "trace" => {
            let job: Job = serde_json::from_str(job)?;
            let e = estimate(&job.input)?;
            job.fixture.validate(&job.input)?;
            if job.input.rows.div_ceil(job.input.batch_rows) < 3 {
                return Err("need three batches".into());
            }
            let limit = predictor::Forecast::Estimated(e.clone()).physical_limit();
            if !observer::Isolation::read()?.valid(limit) {
                return Err("wrong worker cgroup".into());
            }
            let trace = runner::trace(&job, &e)?;
            json!({"trace":trace,"isolation":observer::Isolation::read()?})
        }
        _ => return Err("expected forecast INPUT or trace JOB or measure JOB EXTRA_WORK".into()),
    };
    println!("{result}");
    Ok(())
}
