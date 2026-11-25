//! Corrected offline reader for the round-1 trace format.
//! The frozen checker remains unchanged for historical reproduction.
#![forbid(unsafe_code)]
use serde_json::{Value, json};
use std::{error::Error, fs, path::Path};
type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn number(v: &Value, key: &str) -> Result<i64> {
    v[key]
        .as_i64()
        .ok_or_else(|| format!("missing integer {key}").into())
}
fn prediction(shape: &str, g: i64) -> Result<Value> {
    let b = match g {
        1_000_000 => 1_048_576,
        2_000_000 => 2_097_152,
        _ => return Err("unfrozen group count".into()),
    };
    let (r, c, max, held) = match shape {
        "anchor" => (30 * b + 65536, 67 * b + 65552, 44 * b + 65536, 16 * b),
        "s1" => (
            67 * b / 2 + 65536,
            67 * b + 65552,
            44 * b + 65536 + 4 * g,
            16 * b,
        ),
        "s2" => (
            30 * b + 65536,
            67 * b + 65552,
            44 * b + 65536,
            16 * b + 64 * ((g + 511) / 512),
        ),
        "s3" => (26 * b + 65536, 63 * b + 65552, 40 * b + 65536, 12 * b),
        "s4" => (
            38 * b + 131072 - 192,
            75 * b + 196624,
            52 * b + 131072 - 192,
            24 * b,
        ),
        "s5" => (
            46 * b + 65536 + 48,
            83 * b + 65552,
            60 * b + 65536 + 48,
            24 * b,
        ),
        "s6" => (
            58 * b + 131072 - 144,
            95 * b + 196624,
            72 * b + 131072 - 144,
            36 * b,
        ),
        _ => return Err("unknown shape".into()),
    };
    Ok(
        json!({"shape":shape,"groups":g,"b":b,"R":r,"containers":c,"largest_R":max,"held":held,"conditional_collision_free":matches!(shape,"s4"|"s6")}),
    )
}
fn verdict(r: i64, expected: i64, x: i64, u: i64) -> &'static str {
    if r != expected || x + u < 0 || x - u > 857782 {
        "contradicted"
    } else if x - u >= 0 && x + u <= 857782 {
        "supported"
    } else {
        "undecided"
    }
}
fn anchor_sequence(g: usize) -> Vec<i64> {
    let (mut q, mut k, mut c, mut prior) = (256, 128, 0, 0);
    let mut out = vec![];
    for end in (8192..16_000_000 + 8192).step_by(8192) {
        let groups = end.min(16_000_000).min(g);
        while 7 * q / 8 < groups {
            q *= 2;
        }
        while k < groups {
            k *= 2;
        }
        if c < groups {
            c = (2 * c).max(groups);
        }
        let r = (14 * q + 8 * k + 8 * c + 65536) as i64;
        if r != prior {
            out.push(r);
            prior = r;
        }
    }
    out
}
fn analyze(dir: &Path, shape: &str, g: i64) -> Result<Value> {
    let body = fs::read_to_string(dir.join("stdout.log"))?;
    let exit = fs::read_to_string(dir.join("exit-code.txt"))?;
    analyze_trace(&body, exit.trim(), shape, g)
}

fn analyze_trace(body: &str, exit: &str, shape: &str, g: i64) -> Result<Value> {
    let p = prediction(shape, g)?;
    let mut rows = Vec::new();
    let mut truncated_tail = None;
    for (i, line) in body.split_inclusive('\n').enumerate() {
        if !line.starts_with('{') {
            continue;
        }
        match serde_json::from_str::<Value>(line) {
            Ok(value) => rows.push((i + 1, value)),
            // A killed writer can leave an unfinished last record. Never
            // skip a malformed complete line or excuse a successful writer.
            Err(e) if exit != "0" && !line.ends_with('\n') && e.is_eof() => {
                truncated_tail = Some(i + 1);
            }
            Err(e) => return Err(format!("stdout.log line {}: {e}", i + 1).into()),
        }
    }
    let refused = rows
        .iter()
        .filter(|(_, v)| v["kind"] == "pool_effect_reading" && v["operation"] == "Refused")
        .count();
    let annotate = |mut verdict: Value| {
        if refused > 0 {
            verdict["refused_events"] = json!(refused);
        }
        if let Some(line) = truncated_tail {
            verdict["truncated_tail_line"] = json!(line);
        }
        verdict
    };
    let bases = rows
        .iter()
        .filter(|(_, v)| v["kind"] == "memory_sample" && v["phase"] == "baseline")
        .collect::<Vec<_>>();
    if bases.is_empty() && exit != "0" {
        return Ok(annotate(json!({"shape":shape,"groups":g,"prediction":p,
            "primary_verdict":"undecided","completed":false,"exit":exit,
            "reason":"process failed before a baseline; quantities unknown",
            "extrema_coverage":"partial trace, not peaks","control_may_proceed":false})));
    }
    if bases.len() != 1 {
        return Err("expected exactly one baseline".into());
    }
    let (base_line, base) = bases[0];
    let (a0, p0, u0) = (
        number(base, "allocator_bytes")?,
        number(base, "pool_reserved")?,
        number(base, "allocator_error_bound")?,
    );
    let mut sequence = Vec::new();
    let mut previous = None;
    let mut event_index = 0;
    let mut ordinary = 0;
    let mut prior_pool = p0;
    let mut decrease = None;
    let mut best: Option<Value> = None;
    let mut max_h = None;
    let mut max_cgroup = None;
    let mut max_effect_h = None;
    let mut max_query = None;
    let mut result = None;
    let mut ended = false;
    let mut correct = false;
    let mut spill = None;
    for (line, v) in &rows {
        if v["kind"] == "pool_effect_reading" {
            let (before, after, size) = (
                number(v, "pool_before")?,
                number(v, "pool_after")?,
                number(v, "bytes")?,
            );
            if number(v, "sequence")? != event_index || previous.is_some_and(|x| x != before) {
                return Err("pool sequence discontinuity".into());
            }
            let expected = match v["operation"].as_str() {
                Some("Grow" | "TryGrow") => before.checked_add(size),
                Some("Shrink") => before.checked_sub(size),
                Some("Register" | "Unregister" | "Refused") => Some(before),
                _ => None,
            };
            if expected != Some(after) {
                return Err("invalid pool effect".into());
            }
            event_index += 1;
            previous = Some(after);
            let a = number(v, "allocator_bytes")?;
            number(v, "allocator_error_bound")?;
            if v["consumer"] == "SingleHashAggregateStream[0]"
                && matches!(v["operation"].as_str(), Some("Grow" | "TryGrow"))
            {
                let value = number(v, "reservation_visible_at_callback")? + size;
                sequence.push(value);
                max_query = Some(max_query.map_or(value, |x: i64| x.max(value)));
            }
            if line > base_line {
                let h = a - a0;
                max_effect_h = Some(max_effect_h.map_or(h, |x: i64| x.max(h)));
            }
        }
        if v["kind"] == "memory_sample" {
            if v["complete"] != true {
                return Err("incomplete sample".into());
            }
            let (h, r, u) = (
                number(v, "allocator_bytes")? - a0,
                number(v, "pool_reserved")? - p0,
                number(v, "allocator_error_bound")? + u0,
            );
            let c = number(v, "memory_current")?;
            max_h = Some(max_h.map_or(h, |x: i64| x.max(h)));
            max_cgroup = Some(max_cgroup.map_or(c, |x: i64| x.max(c)));
            if v["phase"] == "end" {
                ended = true;
            }
            if v["phase"] == "sample" {
                ordinary += 1;
                let pool = number(v, "pool_reserved")?;
                if decrease.is_none() && pool < prior_pool {
                    decrease = Some(*line);
                }
                prior_pool = pool;
                if decrease.is_none()
                    && best
                        .as_ref()
                        .is_none_or(|b| h - r > b["gap"].as_i64().unwrap())
                {
                    best = Some(json!({"line":line,"H":h,"R":r,"U":u,"gap":h-r,"sample":v}));
                }
            }
        }
        if v["kind"] == "result_held" {
            if result.is_some() {
                return Err("duplicate held reading".into());
            }
            result = Some(v.clone());
        }
        if v["kind"] == "boundary_result" {
            correct = v["outcome"] == "correct" && v["shape"] == shape && v["groups"] == g;
        }
        if v["kind"] == "operator_metrics" {
            let mut total = 0;
            let mut found = false;
            for op in v["operators"].as_array().ok_or("missing operators")? {
                for m in op["metrics"].as_array().ok_or("missing metrics")? {
                    if m["name"] == "spill_count" {
                        total += number(m, "value")?;
                        found = true;
                    }
                }
            }
            if found {
                spill = Some(total);
            }
        }
    }
    if best.is_none() && (exit != "0" || refused > 0) {
        return Ok(annotate(
            json!({"shape":shape,"groups":g,"prediction":p,"baseline":base,
            "primary_verdict":"undecided","completed":false,"exit":exit,
            "reason":"incomplete trace without an ordinary pre-decrease witness",
            "sampled_H_max":max_h,"sampled_cgroup_max":max_cgroup,"pool_effect_H_max":max_effect_h,
            "extrema_coverage":"partial recorded extrema, not peaks","control_may_proceed":false}),
        ));
    }
    let witness = best.ok_or("no ordinary pre-decrease witness")?;
    let x = number(&witness, "H")? - number(&p, "containers")?;
    let u = number(&witness, "U")?;
    let primary = verdict(number(&witness, "R")?, number(&p, "R")?, x, u);
    let completed = exit == "0" && refused == 0 && correct && ended && previous == Some(0);
    let no_spill = spill == Some(0);
    let anchor_calls = shape != "anchor" || sequence == anchor_sequence(g as usize);
    let secondary_peak = if completed {
        Some(max_query == Some(number(&p, "largest_R")?))
    } else {
        None
    };
    let secondary_held = if completed {
        Some(
            result
                .as_ref()
                .and_then(|v| v["output_buffer_bytes"].as_i64())
                == Some(number(&p, "held")?),
        )
    } else {
        None
    };
    let status = if refused == 0 && truncated_tail.is_none() && spill.is_some_and(|v| v > 0) {
        "outside step: spill"
    } else if !completed || !no_spill {
        "undecided"
    } else {
        primary
    };
    let control_ok = completed
        && no_spill
        && anchor_calls
        && primary == "supported"
        && secondary_peak == Some(true)
        && secondary_held == Some(true);
    Ok(annotate(
        json!({"shape":shape,"groups":g,"prediction":p,"baseline":base,"witness":witness,"X":x,"X_low":x-u,"X_high":x+u,"primary_verdict":status,"completed":completed,"exit":exit,"spill_count":spill,"ordinary_samples":ordinary,"first_sampled_decrease":decrease,"sampled_H_max":max_h,"sampled_cgroup_max":max_cgroup,"pool_effect_H_max":max_effect_h,"query_reservation_max":max_query,"extrema_coverage":if completed{"completed sampled window, not continuous peaks"}else{"partial recorded extrema, not peaks"},"held_reading":result,"peak_reservation_matches":secondary_peak,"held_matches":secondary_held,"aggregate_reservations":sequence,"anchor_sequence_matches":anchor_calls,"control_may_proceed":control_ok}),
    ))
}
fn run() -> Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args == ["--predictions"] {
        for shape in ["anchor", "s1", "s2", "s3", "s4", "s5", "s6"] {
            for g in [1_000_000, 2_000_000] {
                println!("{}", prediction(shape, g)?);
            }
        }
        return Ok(());
    }
    if args.len() != 3 {
        return Err("usage: boundary_round1_check_v2 DIR SHAPE GROUPS".into());
    }
    let v = analyze(Path::new(&args[0]), &args[1], args[2].parse()?)?;
    println!("{}", serde_json::to_string_pretty(&v)?);
    if args[1] == "anchor" && v["control_may_proceed"] != true {
        return Err("CONTROL FAILED: stop schedule".into());
    }
    Ok(())
}
fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("check failed: {e}");
            std::process::ExitCode::from(4)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn trace(refused: bool) -> String {
        let sample = |phase, pool, bytes| {
            json!({"kind":"memory_sample","phase":phase,"complete":true,
                "allocator_bytes":bytes,"allocator_error_bound":1,"pool_reserved":pool,
                "memory_current":1})
        };
        let effect = |sequence, operation, before, after, bytes, visible| {
            json!({"kind":"pool_effect_reading","sequence":sequence,"operation":operation,
                "consumer":"SingleHashAggregateStream[0]","pool_before":before,
                "pool_after":after,"bytes":bytes,"reservation_visible_at_callback":visible,
                "allocator_bytes":1,"allocator_error_bound":1})
        };
        let mut rows = vec![sample("baseline", 0, 0)];
        let mut before = 0;
        let mut seq = 0;
        for after in anchor_sequence(1_000_000) {
            if refused && seq == 0 {
                rows.push(effect(
                    seq,
                    "Refused",
                    before,
                    before,
                    after - before,
                    before,
                ));
                seq += 1;
            }
            rows.push(effect(
                seq,
                "TryGrow",
                before,
                after,
                after - before,
                before,
            ));
            before = after;
            seq += 1;
        }
        rows.extend([
            sample("sample", 31_522_816, 70_720_144),
            effect(seq, "Shrink", before, 0, before, before),
            json!({"kind":"result_held","output_buffer_bytes":16_777_216}),
            json!({"kind":"operator_metrics","operators":[{"metrics":[{"name":"spill_count","value":0}]}]}),
            sample("end", 0, 0),
            json!({"kind":"boundary_result","outcome":"correct","shape":"anchor","groups":1_000_000}),
        ]);
        rows.iter().map(|row| format!("{row}\n")).collect()
    }

    #[test]
    fn recovered_refusal_cannot_pass_control() {
        let clean = analyze_trace(&trace(false), "0", "anchor", 1_000_000).unwrap();
        assert_eq!(clean["control_may_proceed"], true);
        let refused = analyze_trace(&trace(true), "0", "anchor", 1_000_000).unwrap();
        assert_eq!(refused["primary_verdict"], "undecided");
        assert_eq!(refused["completed"], false);
        assert_eq!(refused["control_may_proceed"], false);
        assert_eq!(refused["refused_events"], 1);
    }

    #[test]
    fn failed_process_can_leave_one_unterminated_json_record() {
        let tail = "{\"kind\":\"pool_effect_reading\",\"sequence\":";
        let mut body = trace(false);
        body.push_str(tail);
        let partial = analyze_trace(&body, "137", "anchor", 1_000_000).unwrap();
        assert_eq!(partial["primary_verdict"], "undecided");
        assert_eq!(partial["ordinary_samples"], 1);
        assert_eq!(partial["truncated_tail_line"], body.lines().count());
        assert_eq!(partial["control_may_proceed"], false);
        assert!(analyze_trace(&body, "0", "anchor", 1_000_000).is_err());
        body.push('\n');
        assert!(analyze_trace(&body, "137", "anchor", 1_000_000).is_err());
        body.push_str("{\"kind\":\"other\"}\n");
        assert!(analyze_trace(&body, "137", "anchor", 1_000_000).is_err());
        let invalid = format!("{}{{invalid", trace(false));
        assert!(analyze_trace(&invalid, "137", "anchor", 1_000_000).is_err());
    }
    #[test]
    fn counter_interval_acceptance_and_negative_controls() {
        assert_eq!(verdict(10, 10, 400000, 100000), "supported");
        assert_eq!(verdict(11, 10, 400000, 100000), "contradicted");
        assert_eq!(verdict(10, 10, -100001, 100000), "contradicted");
        assert_eq!(verdict(10, 10, 957783, 100000), "contradicted");
        assert_eq!(verdict(10, 10, 1, 100000), "undecided");
        assert_eq!(verdict(10, 10, 857782, 100000), "undecided");
    }
    #[test]
    fn missing_data_is_not_zero() {
        assert!(number(&json!({}), "missing").is_err());
    }
    #[test]
    fn source_formula_matches_anchor() {
        let p = prediction("anchor", 1_000_000).unwrap();
        assert_eq!(p["R"], 31_522_816);
        assert_eq!(p["containers"], 70_320_144);
    }
    #[test]
    fn unknown_shape_and_size_are_rejected() {
        assert!(prediction("other", 1_000_000).is_err());
        assert!(prediction("s1", 123).is_err());
    }
}
