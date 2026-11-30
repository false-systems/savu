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
fn analyze(selector: &str, stdout: &str, groups: i64) -> Result<Value> {
    let (expected, containers) = match groups {
        1_000_000 => (31_522_816, 70_320_144),
        2_000_000 => (62_980_096, 140_574_736),
        4_000_000 => (125_894_656, 281_083_920),
        8_000_000 => (251_723_776, 562_102_288),
        16_000_000 => (503_382_016, 1_124_139_024),
        _ => return Err("group count is outside frozen predictions".into()),
    };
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
        if number == primary_line {
            if sample != p["sample"] || sh != h || sr != r || se + e0 != u {
                return Err("selector witness differs from raw sample".into());
            }
            primary_matched = true;
        }
        if sample["phase"] == "end" {
            let su = se + e0;
            let threshold = 16 * groups;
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
    Ok(
        json!({"groups":groups,"samples":samples,"outcome":selection["outcome"],
        "checked_completion":complete,"primary":p,"baseline":base,"expected_R":expected,
        "predicted_containers":containers,"X":x,"X_low":x-u,"X_high":x+u,
        "primary_verdict":status,"verdict_coverage":if complete {"completed sampled window"} else {"partial or non-successful window"},
        "control_may_proceed":complete && status=="supported",
        "held_result":end,"largest_later_gap":later,"larger_after_count":larger_after_count,
        "no_larger_after_point_prediction":if complete {Some(larger_after_count==0)} else {None},
        "peaks":selection["peaks"],"peaks_coverage":if complete {"sampled, not continuous peaks"} else {"partial recorded extrema, not full peaks"},
        "full_max_H_minus_R":selection["full_max_H_minus_R"],"first_decrease":selection["first_decrease"]}),
    )
}
fn main() -> ExitCode {
    let result = (|| -> Result<Value> {
        let a: Vec<String> = std::env::args().collect();
        if a.len() != 4 {
            return Err("usage: scale-analysis SELECTION_JSON STDOUT GROUPS".into());
        }
        analyze(&a[1], &a[2], a[3].parse()?)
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
