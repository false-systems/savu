#![recursion_limit = "256"]
//! Applies only the frozen string predictions; the old selector supplies no numbers to fit.
use serde_json::{Value, json};
use std::{error::Error, fs, process::ExitCode};
type Result<T> = std::result::Result<T, Box<dyn Error>>;
fn n(v: &Value, key: &str) -> Result<i64> {
    v[key]
        .as_i64()
        .ok_or_else(|| format!("missing integer {key}").into())
}
fn verdict(r: i64, expected: i64, h: i64, low: i64, high: i64, u: i64) -> &'static str {
    let (x_low, x_high) = (h - u - high, h + u - low);
    if r != expected || x_high < 0 || x_low > 857_782 {
        "contradicted"
    } else if x_low >= 0 && x_high <= 857_782 {
        "supported"
    } else {
        "undecided"
    }
}
fn string_bytes(g: i64, varying: bool) -> i64 {
    let r = g % 17;
    16 * g
        + if varying {
            136 * (g / 17) + r * (r - 1) / 2
        } else {
            0
        }
}
fn analyze(selection: &str, stdout: &str, groups: i64, case: &str, stderr: &str) -> Result<Value> {
    let b = match groups {
        1_000_000 => 1_048_576,
        2_000_000 => 2_097_152,
        8_000_000 => 8_388_608,
        16_000_000 => 16_777_216,
        _ => return Err("group count outside frozen schedule".into()),
    };
    let control = case == "control" && groups == 1_000_000;
    let varying = match case {
        "control" if control => false,
        "A" => false,
        "B" => true,
        _ => return Err("expected control at 1M or string case A/B".into()),
    };
    let selection: Value = serde_json::from_str(&fs::read_to_string(selection)?)?;
    let p = &selection["primary"];
    let base = &selection["baseline"];
    let (h, r, u) = (n(p, "H")?, n(p, "R")?, n(p, "U")?);
    let (a0, p0, e0) = (
        n(base, "allocator_bytes")?,
        n(base, "pool_reserved")?,
        n(base, "allocator_error_bound")?,
    );
    let line_number = n(p, "line")?;
    let (mut samples, mut matched, mut exit_code, mut end, mut peak_h, mut later) =
        (0, false, None, None, None, None);
    let (mut max_h, mut max_later, mut larger) = (i64::MIN, i64::MIN, 0);
    for (i, line) in fs::read_to_string(stdout)?.lines().enumerate() {
        if !line.starts_with('{') {
            continue;
        }
        let s: Value = serde_json::from_str(line)?;
        if s["kind"] == "process_exit" {
            if exit_code.is_some() {
                return Err("duplicate process exit".into());
            }
            exit_code = Some(n(&s, "code")?);
        }
        if s["kind"] != "memory_sample" {
            continue;
        }
        if s["complete"] != true {
            return Err("incomplete sample".into());
        }
        samples += 1;
        let (sh, sr, su) = (
            n(&s, "allocator_bytes")? - a0,
            n(&s, "pool_reserved")? - p0,
            n(&s, "allocator_error_bound")? + e0,
        );
        let line = (i + 1) as i64;
        if line == line_number {
            if s != p["sample"] || sh != h || sr != r || su != u {
                return Err("selector witness mismatch".into());
            }
            matched = true;
        }
        let point =
            json!({"line":line,"H":sh,"R":sr,"U":su,"H_low":sh-su,"H_high":sh+su,"sample":s});
        if sh > max_h {
            max_h = sh;
            peak_h = Some(point.clone());
        }
        if s["phase"] == "end" {
            end = Some(point);
        }
        if line > line_number {
            let gap = sh - sr;
            if gap > h - r {
                larger += 1;
            }
            if gap > max_later {
                max_later = gap;
                later = Some(
                    json!({"line":line,"H_minus_R":gap,"excess_over_primary":gap-(h-r),
                    "difference_error_bound":n(&s,"allocator_error_bound")?+n(&p["sample"],"allocator_error_bound")?}),
                );
            }
        }
    }
    if !matched || samples != n(&selection, "samples")? {
        return Err("selector coverage mismatch".into());
    }
    let complete =
        selection["ended"] == true && selection["outcome"] == "correct" && exit_code == Some(0);
    let stderr = fs::read_to_string(stderr)?;
    let mut full_peak = None;
    let mut config = None;
    for line in stderr.lines().filter(|line| line.starts_with('{')) {
        let record: Value = serde_json::from_str(line)?;
        match record["kind"].as_str() {
            Some("reservation_peak") => {
                if full_peak.is_some() {
                    return Err("duplicate full pool peak".into());
                }
                full_peak = Some(n(&record, "bytes")?);
            }
            Some("batch_configuration") => config = Some(record),
            _ => {}
        }
    }
    let config = config.ok_or("missing configuration")?;
    if n(&config, "distinct_groups")? != groups
        || n(&config, "rows")? != 16_000_000
        || n(&config, "largest_input_batch_rows")? != 8192
        || config["temporary_files_enabled"] != false
        || config["owned_buffers"] != true
        || config["query_shape"] != "count"
        || n(&config, "cgroup_limit_bytes")? != 4_294_967_296
        || n(&config, "pool_limit_bytes")? != 3_221_225_472
    {
        return Err("run configuration differs from frozen schedule".into());
    }
    if !control
        && (config["key_type"] != "Utf8"
            || config["key_case"]
                != if varying {
                    "string-varying"
                } else {
                    "string-fixed"
                })
    {
        return Err("wrong string key configuration".into());
    }
    if control && !config["key_case"].is_null() {
        return Err("control is not Int64".into());
    }
    let peak_r = n(&selection["peaks"], "pool")? - p0;
    let peak_growth = n(&selection["peaks"], "allocator")? - a0;
    let plan: Vec<_> = stderr
        .lines()
        .filter(|line| {
            let l = line.trim_start();
            l.starts_with("ProjectionExec:")
                || l.starts_with("AggregateExec:")
                || l.starts_with("DataSourceExec:")
        })
        .collect();
    let mut out = json!({"case":case,"groups":groups,"samples":samples,"process_exit":exit_code,
        "outcome":selection["outcome"],"checked_completion":complete,"primary":p,"baseline":base,
        "held_result":end,"peaks":selection["peaks"],"peak_R":peak_r,"peak_H":peak_growth,"peak_H_point":peak_h,
        "first_decrease":selection["first_decrease"],"full_max_H_minus_R":selection["full_max_H_minus_R"],
        "full_pool_peak":full_peak,"plan":plan,"configuration":config,
        "single_stream_logged":stderr.contains("consumer=SingleHashAggregateStream[0]"),
        "largest_later_gap":later,"larger_after_count":larger,
        "coverage":if complete {"completed sampled window; not continuous peaks"}else{"partial or non-successful window; extrema are not full peaks"},
        "witness_allocator_minus_cgroup":n(&p["sample"],"allocator_bytes")?-n(&p["sample"],"memory_current")?});
    if control {
        out["expected_R"] = 31_522_816.into();
        out["primary_verdict"] = if r == 31_522_816 {
            "supported"
        } else {
            "contradicted"
        }
        .into();
        out["control_may_proceed"] = (complete && r == 31_522_816).into();
        return Ok(out);
    }
    let (factor_n, factor_d, peak_factor, output_factor) = if varying {
        (143, 72, 100, 44)
    } else {
        (127, 56, 84, 28)
    };
    let expected = factor_d * b + 124_064;
    let containers = factor_n * b + 131_088;
    let expected_peak_r = peak_factor * b + 124_064;
    let input = (16_000_000 / groups) * string_bytes(groups, varying)
        + string_bytes(16_000_000 % groups, varying);
    let expected_baseline = input + 4 * (16_000_000 + 1954) + (1 << 20);
    if p0 != expected_baseline {
        return Err("baseline pool differs from fixture arithmetic".into());
    }
    let original = input + 4 * 16_000_001 + (1 << 20);
    let expected_full = expected_baseline + (original.max(expected_peak_r));
    let logical = string_bytes(groups, varying) + 12 * groups + 4;
    let x = h - containers;
    let charge_numerator = factor_n * peak_r;
    if peak_growth <= 0 {
        return Err("nonpositive peak process growth".into());
    }
    let charge = charge_numerator as f64 / factor_d as f64;
    let end_verdict = match out["held_result"].as_object() {
        Some(_) if complete => {
            if n(&out["held_result"], "H_low")? >= logical {
                "supported"
            } else if n(&out["held_result"], "H_high")? < logical {
                "contradicted"
            } else {
                "undecided"
            }
        }
        _ => "undecided: missing or partial",
    };
    let extra = json!({"expected_R":expected,"predicted_containers_low":containers,"predicted_containers_high":containers,
        "X":x,"X_low":x-u,"X_high":x+u,"primary_verdict":verdict(r,expected,h,containers,containers,u),
        "expected_peak_R":expected_peak_r,"expected_peak_pool":p0+expected_peak_r,
        "expected_full_pool_peak":expected_full,"full_pool_peak_verdict":match full_peak {
            Some(p) if complete=>if p==expected_full {"supported"}else{"contradicted"}, _=>"undecided: missing or partial"},
        "peak_reservation_verdict":if !complete {"undecided: partial"}else if peak_r==expected_peak_r {"supported"}else{"contradicted"},
        "output_capacity":output_factor*b,"output_logical":logical,"held_result_verdict":end_verdict,
        "factor_numerator":factor_n,"factor_denominator":factor_d,"proposal_charge_numerator":charge_numerator,
        "proposal_charge_bytes":charge,"proposal_charge_minus_peak_H":charge-peak_growth as f64,
        "proposal_over_peak_H_percent":100.0*(charge/peak_growth as f64-1.0)});
    out.as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());
    Ok(out)
}
fn main() -> ExitCode {
    let result = (|| -> Result<Value> {
        let a: Vec<String> = std::env::args().collect();
        if a.len() != 6 {
            return Err("usage: string-key-analysis SELECTION STDOUT GROUPS CASE STDERR".into());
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
    #[test]
    fn interval_and_reservation_checks_can_fail() {
        use super::verdict;
        assert_eq!(verdict(10, 10, 200, 0, 0, 200), "supported");
        assert_eq!(verdict(10, 10, 199, 0, 0, 200), "undecided");
        assert_eq!(verdict(10, 10, -201, 0, 0, 200), "contradicted");
        assert_eq!(verdict(11, 10, 200, 0, 0, 200), "contradicted");
        assert_eq!(verdict(10, 10, 857_782 - 200, 0, 0, 200), "supported");
        assert_eq!(verdict(10, 10, 857_783 - 200, 0, 0, 200), "undecided");
        assert_eq!(verdict(10, 10, 857_783 + 200, 0, 0, 200), "contradicted");
        assert_eq!(verdict(10, 10, 300, 0, 200, 200), "undecided");
    }
}
