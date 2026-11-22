#![forbid(unsafe_code)]
use serde_json::{Value, json};
use std::{env, fs};
const S: u64 = 2 << 20;
const L: u64 = 4 << 30;
const M: u64 = 64 << 20;
fn charge(p: u64, n: u64, d: u64) -> u64 {
    (p * n).div_ceil(d) + S
}
fn prediction(shape: &str, groups: u64, mode: &str) -> Result<Value, String> {
    let (p, q, buffers) = if mode == "single-batch" {
        if shape != "Count" || groups != 16_000_000 {
            return Err("unscheduled oversized case".into());
        }
        (0, S, 0)
    } else if shape == "Varying" && groups == 16_000_000 && mode == "complete" {
        let b = 16_777_216;
        let p = 449_056_356 + 100 * b + 124_064;
        (p, charge(p, 143, 72), 44 * b)
    } else if shape == "Count" && groups == 8_000_000 && mode == "cancel" {
        let p = 129_048_576 + 44 * 8_388_608 + 65_536;
        (p, charge(p, 67, 30), 0)
    } else if shape == "Count" && [1_048_576, 1_048_577].contains(&groups) && mode == "complete" {
        let p = 2 * 129_048_576;
        (
            p,
            charge(p, 67, 30),
            if groups == 1_048_576 {
                16_777_216
            } else {
                33_554_432
            },
        )
    } else {
        return Err("unscheduled configuration".into());
    };
    Ok(
        json!({"shape":shape,"groups":groups,"mode":mode,"peak":p,"charge":q,
        "margin":M,"slack":S,"limit":L,"ledger_with_margin":q+M,"room":L-(q+M),
        "output_buffer_bytes":buffers,"outcome":if mode=="single-batch" {"input_refusal"}else if mode=="cancel" {"cancelled_at_target"}else{"correct"},
        "retirement_nominal_delta_range":[-(S as i64),S as i64],"permitted_above_charge_readings":0}),
    )
}
fn n(v: &Value, k: &str) -> Result<u64, String> {
    v[k].as_u64().ok_or_else(|| format!("missing unsigned {k}"))
}
fn analyze(path: &str) -> Result<Value, String> {
    let raw = fs::read_to_string(path).map_err(|e| e.to_string())?;
    analyze_text(path, &raw)
}
fn analyze_text(path: &str, raw: &str) -> Result<Value, String> {
    let records: Vec<(usize, Value)> = raw
        .lines()
        .enumerate()
        .filter(|(_, l)| l.starts_with('{'))
        .map(|(i, l)| {
            serde_json::from_str(l)
                .map(|v| (i + 1, v))
                .map_err(|e| format!("line {}: {e}", i + 1))
        })
        .collect::<Result<_, _>>()?;
    let configs: Vec<_> = records
        .iter()
        .filter(|(_, v)| v["kind"] == "experimental_configuration")
        .collect();
    if configs.len() != 1 {
        return Err("one configuration required".into());
    }
    let c = &configs[0].1;
    let mode = match c["release_path"].as_str() {
        Some("cancellation") => "cancel",
        Some("input refusal") => "single-batch",
        Some("completion") => "complete",
        _ => return Err("unknown path".into()),
    };
    let expected = prediction(
        c["shape"].as_str().ok_or("missing shape")?,
        n(c, "groups")?,
        mode,
    )?;
    if n(c, "limit")? != L
        || n(c, "margin")? != M
        || n(c, "slack")? != S
        || n(c, "rows")? != 16_000_000
        || n(c, "pool_limit")? != 3 << 30
    {
        return Err("configuration differs from freeze".into());
    }
    let effects: Vec<_> = records
        .iter()
        .filter(|(_, v)| v["kind"] == "experimental_pool_effect")
        .collect();
    let bases: Vec<_> = effects
        .iter()
        .filter(|(_, v)| v["operation"] == "Baseline")
        .collect();
    if bases.len() != 1 {
        return Err("one baseline required".into());
    }
    let base = &bases[0].1;
    let a0 = n(base, "allocator_bytes")?;
    let e0 = n(base, "allocator_error_bound")?;
    if n(base, "pool_reserved")? != 0 || base["live"] != false {
        return Err("baseline must precede query/input".into());
    }
    let mut violations = Vec::new();
    let mut max_charge = 0;
    let mut max_pool = 0;
    let mut max_h = i128::MIN;
    let mut retire = Vec::new();
    let mut previous_peak = 0;
    let mut previous_charge = 0;
    let mut previous_current = 0_u64;
    for (i, (line, v)) in effects.iter().enumerate() {
        if n(v, "sequence")? != i as u64 {
            return Err("missing/reordered pool effect".into());
        }
        let h = i128::from(n(v, "allocator_bytes")?) - i128::from(a0);
        let uncertainty = e0
            .checked_add(n(v, "allocator_error_bound")?)
            .ok_or("counter bound overflow")?;
        let q = n(v, "charge")?;
        let p = n(v, "peak")?;
        let current = n(v, "pool_reserved")?;
        let op = v["operation"].as_str().ok_or("missing operation")?;
        if v["live"] == true {
            let (numerator, denominator) = if c["shape"] == "Varying" {
                (143, 72)
            } else {
                (67, 30)
            };
            if current > p || q != charge(p, numerator, denominator) {
                return Err("charge does not match peak/factor".into());
            }
            if p < previous_peak || q < previous_charge {
                return Err("kept peak/charge decreased".into());
            }
            if q.checked_add(M).is_none_or(|v| v > L) {
                violations.push(json!({"line":line,"reason":"ledger exceeds limit"}));
            }
            if h > i128::from(q) {
                violations.push(json!({"line":line,"reason":"reading above charge","H":h,"charge":q,"error":uncertainty}));
            }
            previous_peak = p;
            previous_charge = q;
        }
        if op == "TryGrow" && previous_current.checked_add(n(v, "bytes")?) != Some(current) {
            return Err("grow count mismatch".into());
        }
        if op == "Shrink" && previous_current.checked_sub(n(v, "bytes")?) != Some(current) {
            return Err("shrink count mismatch".into());
        }
        previous_current = current;
        max_charge = max_charge.max(q);
        max_pool = max_pool.max(current);
        max_h = max_h.max(h);
        if op == "RetirementBlocked" {
            violations.push(json!({"line":line,"reason":"retirement still owns memory"}));
        }
        if op == "Retirement" {
            let low = h - i128::from(uncertainty);
            let high = h + i128::from(uncertainty);
            let verdict = if low >= -i128::from(S) && high <= i128::from(S) {
                "supported"
            } else if low > i128::from(S) || high < -i128::from(S) {
                "contradicted"
            } else {
                "undecided"
            };
            retire.push(json!({"line":line,"allocator_bytes":n(v,"allocator_bytes")?,"baseline_allocator":a0,
                "delta":h,"interval":[low,high],"nominal_range":[-(S as i64),S as i64],"verdict":verdict}));
            if current != 0 {
                violations.push(json!({"line":line,"reason":"reservation alive at retirement"}));
            }
        }
    }
    let outcome = records
        .iter()
        .find(|(_, v)| v["kind"] == "experimental_result")
        .map(|(_, v)| v);
    let ownership: Vec<_> = records
        .iter()
        .filter(|(_, v)| v["kind"] == "retirement_ownership")
        .collect();
    let output = records
        .iter()
        .find(|(_, v)| v["kind"] == "opaque_result")
        .map(|(_, v)| v);
    let mut complete = outcome.is_some() && retire.len() == 1 && ownership.len() == 1;
    if let Some((_, v)) = ownership.first()
        && n(v, "live_arrays")? != 0
    {
        violations.push(json!({"reason":"array owner alive at retirement"}));
    }
    let mut kernel_max = None;
    let mut allocator_max = None;
    for (_, v) in records.iter().filter(|(_, v)| v["kind"] == "memory_sample") {
        if v["complete"] != true {
            complete = false;
            continue;
        }
        let k = n(v, "memory_current")?;
        let a = n(v, "allocator_bytes")?;
        kernel_max = Some(kernel_max.map_or(k, |old: u64| old.max(k)));
        allocator_max = Some(allocator_max.map_or(a, |old: u64| old.max(a)));
    }
    if kernel_max.is_none() || allocator_max.is_none() {
        complete = false;
    }
    if let Some(o) = outcome {
        if o["outcome"] != expected["outcome"] {
            violations.push(json!({"reason":"outcome differs","observed":o["outcome"]}));
        }
        if max_pool != n(&expected, "peak")? || max_charge != n(&expected, "charge")? {
            violations.push(json!({"reason":"peak arithmetic differs"}));
        }
        if mode == "complete" {
            if let Some(o) = output {
                if n(o, "rows")? != n(c, "groups")?
                    || n(o, "buffer_bytes")? != n(&expected, "output_buffer_bytes")?
                {
                    violations.push(json!({"reason":"output capacity differs"}));
                }
            } else {
                complete = false;
            }
        }
    }
    let retirement_verdict = retire
        .first()
        .map(|v| v["verdict"].as_str().unwrap())
        .unwrap_or("unknown");
    let verdict = if !violations.is_empty() || retirement_verdict == "contradicted" {
        "contradicted"
    } else if !complete || retirement_verdict != "supported" {
        "undecided"
    } else {
        "supported"
    };
    Ok(
        json!({"input":path,"expected":expected,"observed_outcome":outcome.map(|v|&v["outcome"]),
        "baseline":base,"peak_charge":max_charge,"observed_pool_max":max_pool,"max_pool_effect_H":max_h,
        "sampled_allocator_max":allocator_max,"sampled_cgroup_max":kernel_max,"full_observed_path":complete,
        "retirement":retire,"ownership":ownership,"violations":violations,"verdict":verdict}),
    )
}
fn main() {
    let args: Vec<_> = env::args().collect();
    if args.get(1).map(String::as_str) == Some("--predictions") {
        let p = [
            ("Varying", 16_000_000, "complete"),
            ("Count", 16_000_000, "single-batch"),
            ("Count", 1_048_576, "complete"),
            ("Count", 1_048_577, "complete"),
            ("Count", 8_000_000, "cancel"),
        ]
        .into_iter()
        .map(|(s, g, m)| prediction(s, g, m).unwrap())
        .collect::<Vec<_>>();
        println!("{}", serde_json::to_string_pretty(&p).unwrap());
        return;
    }
    match args
        .get(1)
        .ok_or("missing stdout path".into())
        .and_then(|p| analyze(p))
    {
        Ok(v) => {
            println!("{}", serde_json::to_string_pretty(&v).unwrap());
            if v["verdict"] != "supported" {
                std::process::exit(4);
            }
        }
        Err(e) => {
            eprintln!("partial or invalid evidence: {e}");
            std::process::exit(4);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frozen_arithmetic() {
        let p = prediction("Varying", 16_000_000, "complete").unwrap();
        assert_eq!(p["peak"], 2_126_902_020_u64);
        assert_eq!(p["charge"], 4_226_360_887_u64);
        assert_eq!(p["room"], 1_497_545);
        assert_eq!(
            prediction("Count", 1_048_576, "complete").unwrap()["charge"],
            578_514_125_u64
        );
        assert!(prediction("Join", 1, "complete").is_err());
    }
    #[test]
    fn missing_not_zero() {
        assert!(n(&json!({"x":null}), "x").is_err());
    }
    #[test]
    fn synthetic_refusal_checks_excess_and_retirement() {
        let mut rows = vec![
            json!({"kind":"experimental_configuration","shape":"Count","groups":16_000_000,
            "release_path":"input refusal","limit":L,"margin":M,"slack":S,"rows":16_000_000,"pool_limit":3_u64<<30}),
        ];
        for (sequence, operation, q, live) in [
            (0, "Baseline", 0, false),
            (1, "QueryRegister", S, true),
            (2, "Retirement", S, true),
        ] {
            rows.push(json!({"kind":"experimental_pool_effect","sequence":sequence,"operation":operation,
                "charge":q,"peak":0,"pool_reserved":0,"live":live,"allocator_bytes":1000,"allocator_error_bound":10,"bytes":0}));
        }
        rows.push(json!({"kind":"retirement_ownership","live_arrays":0}));
        rows.push(json!({"kind":"experimental_result","outcome":"input_refusal"}));
        rows.push(json!({"kind":"memory_sample","complete":true,"memory_current":1000,"allocator_bytes":1000}));
        let render = |rows: &Vec<Value>| {
            rows.iter()
                .map(Value::to_string)
                .collect::<Vec<_>>()
                .join("\n")
        };
        assert_eq!(
            analyze_text("synthetic", &render(&rows)).unwrap()["verdict"],
            "supported"
        );
        let sample = rows.pop().unwrap();
        assert_eq!(
            analyze_text("synthetic", &render(&rows)).unwrap()["verdict"],
            "undecided"
        );
        rows.push(sample);
        rows[2]["allocator_bytes"] = (1000 + S + 1).into();
        assert_eq!(
            analyze_text("synthetic", &render(&rows)).unwrap()["verdict"],
            "contradicted"
        );
        rows[2]["allocator_bytes"] = 1000.into();
        rows[4]["live_arrays"] = 1.into();
        assert_eq!(
            analyze_text("synthetic", &render(&rows)).unwrap()["verdict"],
            "contradicted"
        );
        rows[4]["live_arrays"] = 0.into();
        rows[2]["allocator_error_bound"] = Value::Null;
        // Missing uncertainty is not made into a zero-width retirement interval.
        rows[3]["allocator_error_bound"] = Value::Null;
        assert!(analyze_text("synthetic", &render(&rows)).is_err());
    }
}
