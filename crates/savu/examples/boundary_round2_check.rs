//! Frozen prospective check for the flat-pool round.
#![forbid(unsafe_code)]
#[path = "support/boundary_round2_case.rs"]
mod fixture;

use fixture::{CASES, Case, RESIDUAL_MAX, SIZES};
use serde_json::{Value, json};
use std::{error::Error, fs, path::Path};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn number(v: &Value, k: &str) -> Result<i64> {
    v[k].as_i64()
        .ok_or_else(|| format!("missing integer {k}").into())
}

fn prediction(case: Case) -> Value {
    json!({"case":case.name,"N":case.n,"B":case.backing_per_batch(),"M":case.m,"T":case.t,
        "input_unique":case.input_bytes(),"input_grant":case.input_bytes()+fixture::PADDING,
        "query_growth":0,"zero_grows":case.count_updates(),"named_query":case.named_query(),
        "expected_undecided":case.expected_undecided(),"held_bytes":case.held_bytes(),
        "held_input_buffers":case.held_input_buffers(),"held_batches":if case.count(){1}else{case.m}})
}

fn residual_verdict(x: i64, u: i64, small: bool) -> &'static str {
    if x - u > RESIDUAL_MAX {
        "contradicted"
    } else if !small && x - u >= 0 && x + u <= RESIDUAL_MAX {
        "supported"
    } else {
        "undecided"
    }
}

fn analyze(body: &str, exit: &str, case: Case) -> Result<Value> {
    let p = prediction(case);
    let mut rows = Vec::new();
    let mut torn_tail = None;
    for (i, line) in body.split_inclusive('\n').enumerate() {
        if !line.starts_with('{') {
            continue;
        }
        match serde_json::from_str::<Value>(line) {
            Ok(value) => rows.push((i + 1, value)),
            Err(error) if exit != "0" && !line.ends_with('\n') && error.is_eof() => {
                torn_tail = Some(i + 1)
            }
            Err(error) => return Err(format!("trace line {}: {error}", i + 1).into()),
        }
    }
    let one = |kind: &str, phase: Option<&str>| -> Result<Option<&(usize, Value)>> {
        let mut matches = rows
            .iter()
            .filter(|(_, r)| r["kind"] == kind && phase.is_none_or(|phase| r["phase"] == phase));
        let first = matches.next();
        if matches.next().is_some() {
            return Err(format!("duplicate {kind} marker").into());
        }
        Ok(first)
    };
    let base = one("memory_sample", Some("baseline"))?;
    let start = one("query_start", None)?.map(|(i, _)| *i);
    let end = one("query_end", None)?.map(|(i, _)| *i);
    let held = one("result_held", None)?;
    let buffers = one("held_buffers", None)?;
    let dropped = one("result_dropped", None)?.map(|(i, _)| *i);
    let config = one("round2_config", None)?;
    let complete_marker = one("round2_correct", None)?.map(|(i, _)| *i);
    let stopped_sampler = one("memory_sample", Some("end"))?;
    let refusal = rows
        .iter()
        .any(|(_, r)| r["kind"] == "pool_effect_reading" && r["operation"] == "Refused");
    let completed = exit == "0" && !refusal && complete_marker.is_some();
    if exit == "0" && !refusal && !completed {
        return Err("zero process exit without final marker".into());
    }
    let mut prior = 0;
    let mut seq = 0;
    let mut pool_max = None;
    let mut input_release = None;
    let (mut granted, mut zero, mut register, mut unregister) = (0, 0, 0, 0);
    let mut operator_ok = true;
    let mut witness = None;
    let mut sample_max = None;
    let mut cgroup_max = None;
    for (line, r) in &rows {
        if r["kind"] == "pool_effect_reading" {
            let (bytes, before, after) = (
                number(r, "bytes")?,
                number(r, "pool_before")?,
                number(r, "pool_after")?,
            );
            let op = r["operation"].as_str().ok_or("missing operation")?;
            let expected = match op {
                "Grow" | "TryGrow" => before.checked_add(bytes),
                "Shrink" => before.checked_sub(bytes),
                "Register" | "Unregister" | "Refused" => Some(before),
                _ => None,
            };
            if number(r, "sequence")? != seq
                || before != prior
                || expected != Some(after)
                || bytes < 0
            {
                return Err("invalid pool effect or sequence".into());
            }
            seq += 1;
            prior = after;
            pool_max = Some(pool_max.map_or(after, |m: i64| m.max(after)));
            if r["consumer"] == "round-2-input" {
                if op == "Shrink" {
                    input_release = Some(*line);
                }
            } else {
                if r["consumer"] != "AggregateStream[0]"
                    || !matches!(op, "Register" | "TryGrow" | "Unregister" | "Refused")
                {
                    operator_ok = false;
                }
                match op {
                    "Grow" | "TryGrow" if bytes > 0 => granted += bytes,
                    "TryGrow" if bytes == 0 => zero += 1,
                    "Register" => register += 1,
                    "Unregister" => unregister += 1,
                    _ => {}
                }
            }
        }
        if r["kind"] == "memory_sample" {
            if r["complete"] != true {
                if completed {
                    return Err("incomplete sampler record in completed run".into());
                }
                continue;
            }
            let Some((_, base)) = base else { continue };
            let h = number(r, "allocator_bytes")? - number(base, "allocator_bytes")?;
            let u = number(r, "allocator_error_bound")? + number(base, "allocator_error_bound")?;
            let c = number(r, "memory_current")?;
            if r["phase"] == "sample" {
                sample_max = Some(sample_max.map_or(h, |m: i64| m.max(h)));
                cgroup_max = Some(cgroup_max.map_or(c, |m: i64| m.max(c)));
                if start.is_some_and(|s| *line > s)
                    && end.is_none_or(|e| *line < e)
                    && witness.as_ref().is_none_or(|(best, _, _, _)| h > *best)
                {
                    witness = Some((h, u, *line, r));
                }
            }
        }
    }
    if !completed {
        return Ok(
            json!({"prediction":p,"completed":false,"refusal":refusal,"exit":exit,
            "verdict":"undecided","torn_tail_line":torn_tail,"recorded_pool_max":pool_max,
            "recorded_H_max":sample_max,"recorded_cgroup_max":cgroup_max,"coverage":"partial prefix, not peaks"}),
        );
    }
    let (base_line, base) = base.ok_or("missing baseline")?;
    let (config_line, config) = config.ok_or("missing configuration")?;
    let start = start.ok_or("missing query start")?;
    let end = end.ok_or("missing query end")?;
    let (held_line, held) = held.ok_or("missing held marker")?;
    let (buffers_line, buffers) = buffers.ok_or("missing validated output")?;
    let (sampler_end, _) = stopped_sampler.ok_or("missing sampler end")?;
    let dropped = dropped.ok_or("missing drop marker")?;
    let release = input_release.ok_or("missing input grant release")?;
    if !(config_line < base_line
        && *base_line < start
        && start < end
        && end < *held_line
        && held_line < sampler_end
        && sampler_end < buffers_line
        && *buffers_line < dropped
        && dropped < release
        && release < complete_marker.unwrap())
        || config["name"] != case.name
        || config["n"] != case.n
        || config["m"] != case.m
        || config["t"] != case.t
        || config["tiny"] != false
        || config["input_backing_per_batch"] != case.backing_per_batch()
        || config["unique_input_bytes"] != case.input_bytes()
        || prior != 0
        || base["complete"] != true
    {
        return Err("invalid attempt identity, marker order, or teardown".into());
    }
    let input_grant = number(&p, "input_grant")?;
    let r0 = number(base, "pool_reserved")?;
    let query_flat = operator_ok
        && granted == 0
        && zero == case.count_updates()
        && register == usize::from(case.count())
        && unregister == usize::from(case.count())
        && r0 == input_grant
        && pool_max == Some(r0)
        && number(held, "pool_reserved")? == r0
        && rows
            .iter()
            .filter(|(line, r)| {
                *line > *base_line && *line <= *sampler_end && r["kind"] == "memory_sample"
            })
            .all(|(_, r)| r["pool_reserved"] == r0);
    let held_matches = buffers["bytes"] == case.held_bytes()
        && buffers["buffers"] == case.held_input_buffers().max(1)
        && buffers["alias_batches"] == if case.count() { 0 } else { case.m }
        && buffers["batches"] == if case.count() { 1 } else { case.m };
    let comparison = witness.map(|(h, u, line, row)| {
        let x = h - case.named_query() as i64;
        json!({"H":h,"U":u,"X":x,"low":x-u,"high":x+u,"line":line,"sample":row,
            "verdict":residual_verdict(x,u,case.expected_undecided())})
    });
    let verdict = if !query_flat || !held_matches {
        "contradicted"
    } else {
        comparison
            .as_ref()
            .and_then(|v| v["verdict"].as_str())
            .unwrap_or("undecided")
    };
    Ok(
        json!({"prediction":p,"completed":true,"verdict":verdict,"pool_matches":query_flat,
        "held_matches":held_matches,"query_granted":granted,"zero_grows":zero,
        "pool_max":pool_max,"baseline":base,"witness":comparison,"held":held,"held_buffers":buffers,
        "held_H":number(held,"allocator_bytes")?-number(base,"allocator_bytes")?,
        "ordinary_H_max":sample_max,"ordinary_cgroup_max":cgroup_max,
        "coverage":"sampled readings, not a continuous peak"}),
    )
}

fn run() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args == ["--predictions"] {
        for name in CASES {
            for n in SIZES {
                println!("{}", prediction(Case::parse(name, n, false).unwrap()));
            }
        }
        return Ok(());
    }
    let [dir, name, n] = args.as_slice() else {
        return Err("usage: boundary_round2_check DIR CASE N".into());
    };
    let case = Case::parse(name, n.parse()?, false).ok_or("outside fixture")?;
    let dir = Path::new(dir);
    let exit = fs::read_to_string(dir.join("exit-code.txt"))?;
    let v = analyze(
        &fs::read_to_string(dir.join("stdout.log"))?,
        exit.trim(),
        case,
    )?;
    println!("{}", serde_json::to_string_pretty(&v)?);
    Ok(())
}

fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("round 2 checker: {e}");
            std::process::ExitCode::from(4)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interval_and_resolution_do_not_promote_unknowns() {
        assert_eq!(residual_verdict(350_000, 196_608, false), "supported");
        assert_eq!(residual_verdict(350_000, 196_608, true), "undecided");
        assert_eq!(residual_verdict(-280_000, 196_608, false), "undecided");
        assert_eq!(residual_verdict(1_100_000, 196_608, false), "contradicted");
    }

    #[test]
    fn kill_is_partial_and_torn_success_is_invalid() {
        let case = Case::parse("t4", SIZES[0], false).unwrap();
        let tail = "{\"kind\":";
        let v = analyze(tail, "137", case).unwrap();
        assert_eq!(v["completed"], false);
        assert_eq!(v["verdict"], "undecided");
        assert_eq!(v["torn_tail_line"], 1);
        assert!(analyze(tail, "0", case).is_err());
        assert!(analyze("{\"kind\":\n", "137", case).is_err());
    }

    #[test]
    fn exact_checks_are_not_hidden_by_counter_uncertainty() {
        let c = Case::parse("t4", SIZES[0], false).unwrap();
        let grant = c.input_bytes() + fixture::PADDING;
        let effect = |seq, op, bytes, before, after| {
            json!({"kind":"pool_effect_reading","sequence":seq,"consumer":"round-2-input",
                "operation":op,"bytes":bytes,"pool_before":before,"pool_after":after})
        };
        let sample = |phase| {
            json!({"kind":"memory_sample","phase":phase,"complete":true,
                "allocator_bytes":1000,"allocator_error_bound":196608,"memory_current":5000,
                "pool_reserved":grant})
        };
        let mut rows = [
            effect(0, "Register", 0, 0, 0),
            effect(1, "TryGrow", grant, 0, grant),
            json!({"kind":"round2_config","name":c.name,"n":c.n,"m":c.m,"t":c.t,"tiny":false,
                "input_backing_per_batch":c.backing_per_batch(),"unique_input_bytes":c.input_bytes()}),
            sample("baseline"),
            json!({"kind":"query_start"}),
            sample("sample"),
            json!({"kind":"query_end"}),
            json!({"kind":"result_held","allocator_bytes":1000,"pool_reserved":grant}),
            sample("end"),
            json!({"kind":"held_buffers","bytes":c.held_bytes(),"buffers":1,"alias_batches":c.m,"batches":c.m}),
            json!({"kind":"result_dropped"}),
            effect(2, "Shrink", grant, grant, 0),
            effect(3, "Unregister", 0, 0, 0),
            json!({"kind":"round2_correct"}),
        ];
        let check = |r: &[Value]| {
            analyze(
                &r.iter()
                    .map(Value::to_string)
                    .collect::<Vec<_>>()
                    .join("\n"),
                "0",
                c,
            )
            .unwrap()
        };
        let good = check(&rows);
        assert_eq!(good["verdict"], "undecided");
        assert_eq!(good["pool_matches"], true);
        assert_eq!(good["held_matches"], true);
        rows[9]["buffers"] = json!(2);
        assert_eq!(check(&rows)["verdict"], "contradicted");
        rows[9]["buffers"] = json!(1);
        rows[5]["pool_reserved"] = json!(grant + 1);
        assert_eq!(check(&rows)["verdict"], "contradicted");
    }
}
