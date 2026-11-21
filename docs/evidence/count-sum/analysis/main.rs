#![recursion_limit = "256"]
use serde_json::{Value, json};
use std::{error::Error, fs, process::ExitCode};
type Result<T> = std::result::Result<T, Box<dyn Error>>;
fn n(v: &Value, key: &str) -> Result<i64> {
    v[key]
        .as_i64()
        .ok_or_else(|| format!("missing integer {key}").into())
}
fn verdict(r: i64, expected: i64, x: i64, u: i64) -> &'static str {
    if r != expected || x + u < 0 || x - u > 857_782 {
        "contradicted"
    } else if x - u >= 0 && x + u <= 857_782 {
        "supported"
    } else {
        "undecided"
    }
}
fn analyze(selector: &str, stdout: &str, groups: i64, shape: &str, stderr: &str) -> Result<Value> {
    let b = match groups {
        1_000_000 => 1_048_576,
        2_000_000 => 2_097_152,
        8_000_000 => 8_388_608,
        16_000_000 => 16_777_216,
        _ => return Err("group count is outside frozen predictions".into()),
    };
    let vectors = match shape {
        "count" if groups == 1_000_000 => 2,
        "count-sum" => 3,
        _ => return Err("expected count control or count-sum".into()),
    };
    let factor_numerator = 51 + 8 * vectors;
    let factor_denominator = 14 + 8 * vectors;
    let expected = factor_denominator * b + 65_536;
    let containers = factor_numerator * b + 65_552;
    let expected_peak_r = (28 + 8 * vectors) * b + 65_536;
    // The unchanged, previously committed selector supplies the primary
    // witness. Its old ratio-band verdict is deliberately NOT consumed.
    let selection: Value = serde_json::from_str(&fs::read_to_string(selector)?)?;
    let p = &selection["primary"];
    let base = &selection["baseline"];
    let (h, r, u) = (n(p, "H")?, n(p, "R")?, n(p, "U")?);
    let (a0, p0, e0) = (
        n(base, "allocator_bytes")?,
        n(base, "pool_reserved")?,
        n(base, "allocator_error_bound")?,
    );
    let primary_line = n(p, "line")?;
    let primary_error = n(&p["sample"], "allocator_error_bound")?;
    let x = h - containers;
    let status = verdict(r, expected, x, u);
    let complete = selection["ended"] == true && selection["outcome"] == "correct";
    let mut end = None;
    let mut later = None;
    let mut max_later = i64::MIN;
    let mut samples = 0;
    let mut larger_after_count = 0;
    let mut primary_matched = false;
    let mut peak_h_point = None;
    let mut max_h = i64::MIN;
    for (i, line) in fs::read_to_string(stdout)?.lines().enumerate() {
        if !line.starts_with('{') {
            continue;
        }
        let sample: Value = serde_json::from_str(line)?;
        if sample["kind"] != "memory_sample" {
            continue;
        }
        if sample["complete"] != true {
            return Err("incomplete memory sample".into());
        }
        samples += 1;
        let sh = n(&sample, "allocator_bytes")? - a0;
        let sr = n(&sample, "pool_reserved")? - p0;
        let se = n(&sample, "allocator_error_bound")?;
        let number = (i + 1) as i64;
        if sh > max_h {
            max_h = sh;
            peak_h_point = Some(json!({"line":number,"H":sh,"U":se+e0,
                "H_low":sh-se-e0,"H_high":sh+se+e0,"sample":sample}));
        }
        if number == primary_line {
            if sample != p["sample"] || sh != h || sr != r || se + e0 != u {
                return Err("selector witness differs from raw sample".into());
            }
            primary_matched = true;
        }
        if sample["phase"] == "end" {
            let su = se + e0;
            let threshold = 8 * vectors * groups;
            let status = if sh - su >= threshold {
                "supported"
            } else if sh + su < threshold {
                "contradicted"
            } else {
                "undecided"
            };
            end = Some(json!({"line":number,"sample":sample,"H":sh,"R":sr,"U":su,
                "minimum":threshold,"H_low":sh-su,"H_high":sh+su,
                "verdict":if complete {status} else {"undecided: no checked completion"}}));
        }
        if number > primary_line {
            let gap = sh - sr;
            if gap > h - r {
                larger_after_count += 1;
            }
            if gap > max_later {
                max_later = gap;
                let excess = gap - (h - r);
                later = Some(json!({"line":number,"sample":sample,"H":sh,"R":sr,
                    "H_minus_R":gap,"excess_over_primary":excess,
                    "difference_error_bound":se+primary_error,
                    "counter_interpretation":if excess>se+primary_error {"clear larger later gap"}
                        else if excess>0 {"point increase within counter uncertainty"}
                        else {"no reported increase; counter uncertainty still applies"}}));
            }
        }
    }
    if samples != n(&selection, "samples")? || !primary_matched {
        return Err("selector coverage mismatch".into());
    }
    let peak_r = n(&selection["peaks"], "pool")? - p0;
    let peak_h = n(&selection["peaks"], "allocator")? - a0;
    if peak_h <= 0 {
        return Err("nonpositive peak process growth".into());
    }
    let charge_numerator = factor_numerator * peak_r;
    let charge = charge_numerator as f64 / factor_denominator as f64;
    let stderr = fs::read_to_string(stderr)?;
    let mut full_pool_peak = None;
    for line in stderr.lines().filter(|line| line.starts_with('{')) {
        let record: Value = serde_json::from_str(line)?;
        if record["kind"] == "reservation_peak" {
            if full_pool_peak.is_some() {
                return Err("duplicate reservation peak".into());
            }
            full_pool_peak = Some(n(&record, "bytes")?);
        }
    }
    let expected_full_pool_peak = (2 * p0).max(p0 + expected_peak_r);
    let plan: Vec<_> = stderr
        .lines()
        .filter(|line| {
            let line = line.trim_start();
            line.starts_with("ProjectionExec:")
                || line.starts_with("AggregateExec:")
                || line.starts_with("DataSourceExec:")
        })
        .collect();
    Ok(
        json!({"groups":groups,"samples":samples,"outcome":selection["outcome"],
        "checked_completion":complete,"primary":p,"baseline":base,"expected_R":expected,
        "predicted_containers":containers,"X":x,"X_low":x-u,"X_high":x+u,
        "primary_verdict":status,"verdict_coverage":if complete {"completed sampled window"} else {"partial or non-successful window"},
        "control_may_proceed":complete && status=="supported",
        "held_result":end,"largest_later_gap":later,"larger_after_count":larger_after_count,
        "no_larger_after_point_prediction":if complete {Some(larger_after_count==0)} else {None},
        "peaks":selection["peaks"],"peaks_coverage":if complete {"sampled, not continuous peaks"} else {"partial recorded extrema, not full peaks"},
        "full_max_H_minus_R":selection["full_max_H_minus_R"],"first_decrease":selection["first_decrease"],
        "shape":shape,"expected_peak_R":expected_peak_r,"expected_peak_pool":p0+expected_peak_r,
        "peak_R":peak_r,"peak_H":peak_h,
        "peak_H_point":peak_h_point,"full_pool_peak":full_pool_peak,
        "expected_full_pool_peak":expected_full_pool_peak,
        "full_pool_peak_verdict":match full_pool_peak {
            Some(value) if complete => if value==expected_full_pool_peak {"supported"} else {"contradicted"},
            _ => "undecided: missing or partial",
        },
        "plan":plan,"single_stream_logged":stderr.contains("consumer=SingleHashAggregateStream[0]"),
        "peak_reservation_verdict":if !complete {"undecided: partial"} else if peak_r==expected_peak_r {"supported"} else {"contradicted"},
        "factor_numerator":factor_numerator,"factor_denominator":factor_denominator,
        "proposal_charge_numerator":charge_numerator,"proposal_charge_bytes":charge,
        "proposal_charge_minus_peak_H":charge-peak_h as f64,
        "proposal_over_peak_H_percent":100.0*(charge/peak_h as f64-1.0),
        "residual_minus_200000":x-200_000,
        "residual_minus_200000_low":x-u-200_000,"residual_minus_200000_high":x+u-200_000}),
    )
}
fn main() -> ExitCode {
    let result = (|| -> Result<Value> {
        let a: Vec<String> = std::env::args().collect();
        if a.len() != 6 {
            return Err(
                "usage: count-sum-analysis SELECTION_JSON STDOUT GROUPS SHAPE STDERR".into(),
            );
        }
        analyze(&a[1], &a[2], a[3].parse()?, &a[4], &a[5])
    })();
    match result {
        Ok(v) => {
            println!("{}", serde_json::to_string_pretty(&v).unwrap());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("incomplete analysis: {e}");
            ExitCode::from(4)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::verdict;
    #[test]
    fn interval_edges_and_wrong_reservation_do_not_get_widened() {
        assert_eq!(verdict(10, 10, 196_608, 196_608), "supported");
        assert_eq!(verdict(10, 10, 661_174, 196_608), "supported");
        assert_eq!(verdict(10, 10, 196_607, 196_608), "undecided");
        assert_eq!(verdict(10, 10, 661_175, 196_608), "undecided");
        assert_eq!(verdict(10, 10, -196_609, 196_608), "contradicted");
        assert_eq!(verdict(10, 10, 1_054_391, 196_608), "contradicted");
        assert_eq!(verdict(11, 10, 200_047, 196_608), "contradicted");
    }
}
