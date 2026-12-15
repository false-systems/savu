#![deny(unsafe_code)]
mod check;
mod observer;
mod predictor;
mod runner;

use check::Observations;
use predictor::{Input, Predictions, predict};
use runner::{Fixture, Outcome, Trial};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    process::{Command, ExitCode},
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn frozen(path: &str) -> Result<(Predictions, String)> {
    let bytes = fs::read(path)?;
    let p: Predictions = serde_json::from_slice(&bytes)?;
    let inputs = p.cases.iter().map(|(i, _)| i.clone()).collect();
    if p != predict(inputs)? {
        return Err("stale, modified or incompatible forecast".into());
    }
    Ok((p, digest(&bytes)))
}

// Isolate allocator state and runtime initialization across cases. No retries.
fn worker(i: &Input, f: &Fixture, limit: Option<u64>) -> Result<Trial> {
    let binary = env::current_exe()?;
    let mut command = if let Some(max) = limit {
        let mut service = Command::new("systemd-run");
        service
            .args([
                "--user",
                "--quiet",
                "--pipe",
                "--wait",
                "--collect",
                "-p",
                "MemorySwapMax=0",
                "-p",
                "RuntimeMaxSec=300",
                "-p",
                &format!("MemoryMax={max}"),
            ])
            .arg(binary);
        service
    } else {
        Command::new(binary)
    };
    let out = command
        .arg("--worker")
        .arg(serde_json::to_string(&(i, f, limit))?)
        .output()?;
    if !out.status.success() {
        return Err(format!(
            "worker {}: {}",
            out.status,
            String::from_utf8_lossy(&out.stderr)
        )
        .into());
    }
    Ok(serde_json::from_slice(&out.stdout)?)
}

fn run(
    p: Predictions,
    hash: String,
    fixtures: Vec<Fixture>,
    isolated: bool,
) -> Result<Observations> {
    if fixtures.len() != p.cases.len() {
        return Err("fixture count mismatch".into());
    }
    for ((i, _), f) in p.cases.iter().zip(&fixtures) {
        f.validate(i)?;
    }
    let fixtures_sha256 = digest(&serde_json::to_vec(&fixtures)?);
    let outcomes = p
        .cases
        .iter()
        .zip(&fixtures)
        .map(|((i, pred), f)| {
            eprintln!("running {}", i.id);
            worker(i, f, isolated.then(|| pred.physical_limit())).unwrap_or_else(|e| Trial {
                id: i.id.clone(),
                isolation: None,
                outcome: Outcome::Failed(e.to_string()),
            })
        })
        .collect();
    Ok(Observations {
        predictions_sha256: hash,
        isolated,
        fixtures_sha256,
        fixtures,
        outcomes,
    })
}

const USAGE: &str = "usage: savu-predict predict WORKLOAD | run PREDICTIONS FIXTURES [--isolated] | check PREDICTIONS OBSERVATIONS";

fn main() -> Result<ExitCode> {
    let args: Vec<_> = env::args().skip(1).collect();
    let mut pass = true;
    let value = match args.as_slice() {
        [cmd, input] if cmd == "predict" => {
            serde_json::to_value(predict(serde_json::from_slice(&fs::read(input)?)?)?)?
        }
        [cmd, p, fixtures, flags @ ..]
            if cmd == "run" && (flags.is_empty() || flags == ["--isolated"]) =>
        {
            let (p, hash) = frozen(p)?;
            let obs = run(
                p,
                hash,
                serde_json::from_slice(&fs::read(fixtures)?)?,
                !flags.is_empty(),
            )?;
            pass = !obs
                .outcomes
                .iter()
                .any(|o| matches!(o.outcome, Outcome::Failed(_)));
            serde_json::to_value(obs)?
        }
        [cmd, p, observations] if cmd == "check" => {
            let (p, hash) = frozen(p)?;
            let obs = serde_json::from_slice(&fs::read(observations)?)?;
            let (ok, report) = check::check(&p, &hash, &obs)?;
            pass = ok;
            report
        }
        [cmd, job] if cmd == "--worker" => {
            let (i, f, limit): (Input, Fixture, Option<u64>) = serde_json::from_str(job)?;
            let p = predict(vec![i])?;
            let (i, forecast) = &p.cases[0];
            if let Some(max) = limit
                && (max != forecast.physical_limit() || !observer::Isolation::read()?.valid(max))
            {
                return Err("wrong worker cgroup".into());
            }
            let outcome = runner::run(i, &f)?;
            let isolation = limit.map(|_| observer::Isolation::read()).transpose()?;
            serde_json::to_value(Trial {
                id: i.id.clone(),
                isolation,
                outcome,
            })?
        }
        _ => return Err(USAGE.into()),
    };
    println!("{}", serde_json::to_string_pretty(&value)?);
    Ok(if pass {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

#[test]
fn schedules_match_and_prediction_inputs_exclude_realized_groups() {
    for (workload, fixtures) in [
        (
            include_str!("../workload.json"),
            include_str!("../fixtures.json"),
        ),
        (
            include_str!("../holdout-workload.json"),
            include_str!("../holdout-fixtures.json"),
        ),
    ] {
        let cases = predict(serde_json::from_str(workload).unwrap())
            .unwrap()
            .cases;
        let fixtures: Vec<Fixture> = serde_json::from_str(fixtures).unwrap();
        assert_eq!(cases.len(), fixtures.len());
        for ((input, _), fixture) in cases.iter().zip(fixtures) {
            fixture.validate(input).unwrap();
            let mut leaked = serde_json::to_value(input).unwrap();
            leaked["groups"] = fixture.groups.into();
            assert!(serde_json::from_value::<Input>(leaked).is_err());
        }
    }
}
