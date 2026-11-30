//! Read-only checker. No query execution or source-dependent value fitting.
use serde_json::{Value, json};
use std::{error::Error, fs, path::Path};
type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn number(v: &Value, key: &str) -> Result<i64> {
    v[key]
        .as_i64()
        .ok_or_else(|| format!("missing integer {key}").into())
}

fn records(path: &Path) -> Result<Vec<Value>> {
    fs::read_to_string(path)?
        .lines()
        .filter(|s| s.starts_with('{'))
        .map(|s| serde_json::from_str(s).map_err(Into::into))
        .collect()
}

fn one<'a>(records: &'a [Value], key: &str, value: &str) -> Result<&'a Value> {
    let found = records
        .iter()
        .filter(|v| v[key] == value)
        .collect::<Vec<_>>();
    if found.len() != 1 {
        return Err(format!("expected one {key}={value}, found {}", found.len()).into());
    }
    Ok(found[0])
}

fn integer_sequence(groups: usize, sum: bool) -> Vec<i64> {
    let (mut buckets, mut keys, mut counts, mut prior) = (256, 128, 0, 0);
    let mut out = vec![];
    for end in (8192..16_000_000 + 8192).step_by(8192) {
        let g = end.min(16_000_000).min(groups);
        while 7 * buckets / 8 < g {
            buckets *= 2;
        }
        while keys < g {
            keys *= 2;
        }
        if counts < g {
            counts = (2 * counts).max(g);
        }
        let r = (14 * buckets + 8 * keys + (if sum { 16 } else { 8 }) * counts + 65536) as i64;
        if r != prior {
            out.push(r);
            prior = r;
        }
    }
    out
}

fn result_capacity(shape: &str, groups: usize) -> Result<i64> {
    let b = groups.next_power_of_two() as i64;
    match shape {
        "Count" => Ok(16 * b),
        "Sum" => Ok(24 * b),
        "Fixed" => Ok(28 * b),
        "Varying" => Ok(44 * b),
        _ => Err("unknown shape".into()),
    }
}

fn check_event(v: &Value, index: usize, previous: Option<i64>) -> Result<()> {
    if number(v, "sequence")? != index as i64 {
        return Err("nonconsecutive pool events".into());
    }
    let before = number(v, "pool_before")?;
    let after = number(v, "pool_after")?;
    let size = number(v, "bytes")?;
    if previous.is_some_and(|p| before != p) {
        return Err("pool event discontinuity".into());
    }
    let expected = match v["operation"].as_str() {
        Some("Grow" | "TryGrow") => before.checked_add(size),
        Some("Shrink") => before.checked_sub(size),
        Some("Refused" | "Register" | "Unregister") => Some(before),
        _ => return Err("unknown pool operation".into()),
    };
    if expected != Some(after) {
        return Err("pool effect differs from operation".into());
    }
    number(v, "allocator_bytes")?;
    number(v, "allocator_error_bound")?;
    Ok(())
}

fn drop_reading(
    rows: &[Value],
    before: &str,
    after: &str,
    settling: &str,
    component: Option<i64>,
) -> Result<Value> {
    let a = one(rows, "phase", before)?;
    let b = one(rows, "phase", after)?;
    let samples = rows
        .iter()
        .filter(|r| r["phase"] == settling)
        .collect::<Vec<_>>();
    if samples.len() != 400 {
        return Err(format!("{settling}: incomplete fixed window").into());
    }
    let delta = number(a, "allocator_bytes")? - number(b, "allocator_bytes")?;
    let error = number(a, "allocator_error_bound")? + number(b, "allocator_error_bound")?;
    let mut stable = None;
    for (i, s) in samples.iter().enumerate() {
        let tail = &samples[i..];
        let duration = number(tail.last().unwrap(), "elapsed_us")? - number(s, "elapsed_us")?;
        let values = tail
            .iter()
            .map(|x| number(x, "memory_current"))
            .collect::<Result<Vec<_>>>()?;
        if duration >= 200_000
            && values.iter().max().unwrap() - values.iter().min().unwrap() <= 65536
        {
            stable = Some(number(s, "elapsed_us")? - number(b, "elapsed_us")?);
            break;
        }
    }
    let last = samples.last().unwrap();
    let component_verdict = component.map(|expected| {
        if delta + error < expected {
            "contradicted (whole-process drop below named component)"
        } else if delta - error >= expected {
            "supported (whole-process lower bound only)"
        } else {
            "undecided"
        }
    });
    Ok(
        json!({"before":a,"after":b,"allocator_freed":delta,"allocator_freed_low":delta-error,
        "allocator_freed_high":delta+error,"predicted_named_buffer_release":component,
        "whole_process_lower_bound_verdict":component_verdict,
        "cgroup_immediate_fall":number(a,"memory_current")?-number(b,"memory_current")?,
        "cgroup_fall_at_window_end":number(a,"memory_current")?-number(last,"memory_current")?,
        "settled_after_us":stable,"settlement_right_censored":stable.is_none(),
        "window_elapsed_us":number(last,"elapsed_us")?-number(b,"elapsed_us")?,
        "window_last":last,"settlement_definition":"remaining observed window spans >=200ms and stays within 65536 bytes; no claim beyond window"}),
    )
}

fn analyze(dir: &Path, control: bool) -> Result<Value> {
    let stdout = records(&dir.join("stdout.log"))?;
    let stderr = records(&dir.join("stderr.log"))?;
    let config = one(&stderr, "kind", "program_configuration")?;
    let shape = config["shape"].as_str().ok_or("missing shape")?;
    let groups = usize::try_from(number(config, "groups")?)?;
    let cancelled = config["cancel"].as_bool().ok_or("missing cancel flag")?;
    if number(config, "rows")? != 16_000_000
        || number(config, "batch_rows")? != 8192
        || number(config, "execution_batch_rows")? != 16_000_000
        || number(config, "partitions")? != 1
        || number(config, "cgroup_limit")? != 4_294_967_296
        || number(config, "pool_limit")? != 3_221_225_472
        || number(config, "guard_margin")? != 67_108_864
        || config["temporary_files"] != false
        || config["measured"] != true
        || config["original_dropped"] != true
        || config["owned_buffers_checked"] != true
    {
        return Err("configuration differs from frozen program".into());
    }
    let base = one(&stdout, "phase", "baseline")?;
    let a0 = number(base, "allocator_bytes")?;
    let p0 = number(base, "pool_reserved")?;
    let u0 = number(base, "allocator_error_bound")?;
    let exit = fs::read_to_string(dir.join("exit-code.txt"))?
        .trim()
        .parse::<i32>()?;
    let result = one(&stdout, "kind", "program_result").ok();
    let expected_outcome = if cancelled {
        "cancelled_at_target"
    } else {
        "correct"
    };
    let complete = exit == 0 && result.is_some_and(|r| r["outcome"] == expected_outcome);
    let mut prior = None;
    let mut events = vec![];
    for e in stdout.iter().filter(|v| v["kind"] == "pool_effect_reading") {
        check_event(e, events.len(), prior)?;
        prior = Some(number(e, "pool_after")?);
        events.push(e);
    }
    if events.is_empty() {
        return Err("no pool events".into());
    }
    let query = events
        .iter()
        .copied()
        .filter(|e| e["consumer"] == "SingleHashAggregateStream[0]")
        .collect::<Vec<_>>();
    if query.is_empty() {
        return Err("missing expected aggregate consumer".into());
    }
    let grants = query
        .iter()
        .filter(|e| e["operation"] == "TryGrow" || e["operation"] == "Grow")
        .map(|e| Ok(number(e, "reservation_visible_at_callback")? + number(e, "bytes")?))
        .collect::<Result<Vec<_>>>()?;
    let expected_sequence = if shape == "Count" || shape == "Sum" {
        Some(integer_sequence(groups, shape == "Sum"))
    } else {
        None
    };
    let sequence_matches = expected_sequence.as_ref().map(|e| {
        if cancelled {
            e.starts_with(&grants)
        } else {
            *e == grants
        }
    });
    let target = if cancelled {
        Some(match shape {
            "Count" => 44 * 8_388_608 + 65_536,
            "Varying" => 100 * 8_388_608 + 124_064,
            _ => return Err("unsupported cancellation".into()),
        })
    } else {
        None
    };
    let mut out = json!({"configuration":config,"process_exit":exit,"outcome":result,
        "coverage":if complete {"completed diagnostic window; sampled extrema, not continuous peaks"} else {"partial trace; extrema are not full peaks"},
        "completed":complete,"baseline":base,"pool_effect_reading_count":events.len(),
        "zero_byte_free":"not observable", "nonzero_free":"reported as shrink",
        "caller_identity":"not observable", "release_path":result.map(|r| &r["release_path"]),
        "release_path_attribution":"experiment design/outcome, not callback",
        "registration_readings":events.iter().filter(|e|e["operation"]=="Register").collect::<Vec<_>>(),
        "unregistration_readings":events.iter().filter(|e|e["operation"]=="Unregister").collect::<Vec<_>>(),
        "query_reservation_sequence":grants,"expected_query_sequence":expected_sequence,"sequence_matches":sequence_matches,
        "control":control,"control_passed":false,"drops":[],"query_release_events":[]});
    let mut sample_h = None;
    let mut sample_current = None;
    for s in stdout.iter().filter(|v| v["kind"] == "memory_sample") {
        if s["complete"] != true {
            return Err("incomplete sampled telemetry".into());
        }
        let h = number(s, "allocator_bytes")? - a0;
        let cur = number(s, "memory_current")?;
        sample_h = Some(sample_h.map_or(h, |p: i64| p.max(h)));
        sample_current = Some(sample_current.map_or(cur, |p: i64| p.max(cur)));
    }
    out["observed_max_H_whole_process"] = json!(sample_h);
    out["observed_max_memory_current"] = json!(sample_current);
    for e in query.iter().filter(|e| e["operation"] == "Shrink") {
        let h = number(e, "allocator_bytes")? - a0;
        let u = number(e, "allocator_error_bound")? + u0;
        out["query_release_events"]
            .as_array_mut()
            .unwrap()
            .push(json!({"event":e,
            "H_whole_process":h,"H_low":h-u,"H_high":h+u,"R":number(e,"pool_after")?-p0}));
    }
    if !complete {
        if control {
            out["control_stop_reason"] = "control did not complete".into();
        }
        return Ok(out);
    }
    if config["instrument"] != "pool-effect readings"
        || config["zero_byte_free"] != "not observable"
        || config["registration_callbacks"] != true
        || config["unregistration_callbacks"] != true
        || config["intended_release_path"]
            != if cancelled {
                "cancellation"
            } else {
                "completion"
            }
        || result.unwrap()["release_path"] != config["intended_release_path"]
    {
        return Err("pool-effect coverage or release-path label missing".into());
    }
    for e in events.iter().filter(|e| e["operation"] == "Register") {
        if events
            .iter()
            .filter(|u| u["operation"] == "Unregister" && u["consumer_id"] == e["consumer_id"])
            .count()
            != 1
        {
            return Err("completed run lacks one unregistration per registered consumer".into());
        }
    }
    one(&stdout, "phase", "end")?;
    if cancelled {
        let last = grants.last().copied().ok_or("cancellation without grant")?;
        out["cancel_target"] = json!(target);
        out["cancel_target_matches"] = json!(Some(last) == target);
        let buffers = if shape == "Count" {
            50 * 8_388_608 + 65_544
        } else {
            110 * 8_388_608 + 131_080
        };
        out["predicted_named_state_at_release"] = json!(buffers);
        out["drops"].as_array_mut().unwrap().push(drop_reading(
            &stdout,
            "before_cancel_drop",
            "cancelled_future_dropped",
            "settle_cancel",
            Some(buffers),
        )?);
    } else {
        let expected = result_capacity(shape, groups)?;
        let buffers = one(&stdout, "kind", "output_buffers")?;
        out["output_buffer_bytes"] = json!(number(buffers, "bytes")?);
        out["expected_output_buffer_bytes"] = json!(expected);
        out["output_capacity_verdict"] = (if number(buffers, "bytes")? == expected {
            "supported"
        } else {
            "contradicted"
        })
        .into();
        out["drops"].as_array_mut().unwrap().push(drop_reading(
            &stdout,
            "result_held",
            "result_dropped",
            "settle_result",
            Some(expected),
        )?);
    }
    out["drops"].as_array_mut().unwrap().push(drop_reading(
        &stdout,
        "before_input_drop",
        "input_dropped",
        "settle_input",
        Some(number(config, "input_owned_buffer_bytes")?),
    )?);
    out["drops"].as_array_mut().unwrap().push(drop_reading(
        &stdout,
        "before_scope_drop",
        "scope_ended",
        "settle_scope",
        None,
    )?);
    let source_plan = fs::read_to_string(dir.join("stderr.log"))?;
    let single = source_plan
        .lines()
        .filter(|s| s.trim_start().starts_with("AggregateExec:"))
        .collect::<Vec<_>>();
    let plan_ok = single.len() == 1 && single[0].contains("mode=Single");
    out["single_aggregate_plan"] = json!(plan_ok);
    if control {
        let known = query.iter().any(|e| {
            e["operation"] == "TryGrow" && e["reservation_visible_at_callback"] == 31_522_816
        });
        out["known_pre_growth_R_seen"] = json!(known);
        out["control_passed"] = json!(
            shape == "Count"
                && groups == 1_000_000
                && !cancelled
                && sequence_matches == Some(true)
                && known
                && plan_ok
                && out["output_capacity_verdict"] == "supported"
        );
    }
    Ok(out)
}

fn main() -> std::process::ExitCode {
    let args = std::env::args().collect::<Vec<_>>();
    let result = (|| {
        let dir = args
            .get(1)
            .ok_or("usage: program-stage1-analysis DIR [control]")?;
        analyze(Path::new(dir), args.get(2).is_some_and(|x| x == "control"))
    })();
    match result {
        Ok(v) => {
            println!("{}", serde_json::to_string_pretty(&v).unwrap());
            if v["control"] == true && v["control_passed"] != true {
                std::process::ExitCode::from(3)
            } else if v["completed"] != true {
                std::process::ExitCode::from(4)
            } else {
                std::process::ExitCode::SUCCESS
            }
        }
        Err(e) => {
            eprintln!("incomplete evidence: {e}");
            std::process::ExitCode::from(4)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn source_integer_sequence_has_known_growth_and_capacity_boundary() {
        let seq = integer_sequence(1_000_000, false);
        assert_eq!(seq[0], 425984);
        assert!(seq.contains(&31_522_816));
        assert_eq!(seq.last(), Some(&46_202_880));
        assert_eq!(result_capacity("Count", 1_048_576).unwrap(), 16_777_216);
        assert_eq!(result_capacity("Count", 1_048_577).unwrap(), 33_554_432);
    }
    #[test]
    fn missing_and_duplicate_readings_are_not_zero() {
        assert!(number(&json!({}), "allocator_bytes").is_err());
        assert!(one(&[], "phase", "baseline").is_err());
        assert!(
            one(
                &[json!({"phase":"baseline"}), json!({"phase":"baseline"})],
                "phase",
                "baseline"
            )
            .is_err()
        );
    }
    #[test]
    fn checker_rejects_broken_pool_effect_and_order() {
        let mut e = json!({"sequence":0,"operation":"TryGrow","bytes":40,"pool_before":0,"pool_after":40,"allocator_bytes":100,"allocator_error_bound":0});
        assert!(check_event(&e, 0, None).is_ok());
        e["pool_after"] = 41.into();
        assert!(check_event(&e, 0, None).is_err());
        e["pool_after"] = 40.into();
        assert!(check_event(&e, 1, None).is_err());
        assert!(check_event(&e, 0, Some(2)).is_err());
    }
}
