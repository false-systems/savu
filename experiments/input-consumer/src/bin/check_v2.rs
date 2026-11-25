//! Corrected offline reader for Stage 6 traces.
//! The frozen checker remains unchanged for historical reproduction.
#![forbid(unsafe_code)]
use serde_json::{Value, json};
use std::{collections::BTreeMap, env, fs};
const S: u64 = 2 << 20;
const SI: u64 = 196608;
const M: u64 = 64 << 20;
fn q(p: u64, n: u64, d: u64) -> u64 {
    (p * n).div_ceil(d) + S
}
fn num(v: &Value, k: &str) -> Result<u64, String> {
    v[k].as_u64().ok_or_else(|| format!("missing unsigned {k}"))
}
fn text<'a>(v: &'a Value, k: &str) -> Result<&'a str, String> {
    v[k].as_str().ok_or_else(|| format!("missing text {k}"))
}
fn prediction(
    variant: &str,
    shape: &str,
    groups: u64,
    limit: u64,
    cancel: bool,
) -> Result<Value, String> {
    let split = match variant {
        "Split" => true,
        "Unified" => false,
        _ => return Err("unknown variant".into()),
    };
    if ![3 << 30, 4 << 30].contains(&limit) {
        return Err("unscheduled limit".into());
    }
    let (original, input, r, n, d, refused, output) = match (shape, groups, cancel, limit) {
        ("Varying", 16_000_000, false, l) => {
            let (r, refused) = if l == 3 << 30 {
                (56 * 16_777_216 + 124064, Some(16 * 16_777_216))
            } else if split {
                (72 * 16_777_216 + 124064, Some(28 * 16_777_216))
            } else {
                (100 * 16_777_216 + 124064, None)
            };
            (
                449048544,
                449056356,
                r,
                143,
                72,
                refused,
                if refused.is_none() {
                    44 * 16_777_216
                } else {
                    0
                },
            )
        }
        ("Count", g, false, l) if l == 4 << 30 && [1_048_576, 1_048_577].contains(&g) => (
            129048576,
            129048576,
            if g == 1_048_576 { 46202880 } else { 62980096 },
            67,
            30,
            None,
            if g == 1_048_576 { 16777216 } else { 33554432 },
        ),
        ("Count", 8_000_000, true, l) if l == 4 << 30 => {
            (129048576, 129048576, 369164288, 67, 30, None, 0)
        }
        _ => return Err("unscheduled shape/path".into()),
    };
    let ip = if split { original + input } else { 0 };
    let qp = if split {
        r
    } else {
        (original + input).max(input + r)
    };
    let ic = if split { ip + SI } else { 0 };
    let qc = q(qp, n, d);
    let outcome = if refused.is_some() {
        "cooperative_refusal"
    } else if cancel {
        "cancelled_at_target"
    } else {
        "correct"
    };
    Ok(
        json!({"variant":variant,"shape":shape,"groups":groups,"limit":limit,"cancel":cancel,
        "input_peak":ip,"input_charge":ic,"query_peak":qp,"query_charge":qc,"charge":ic+qc,
        "aggregate_last_grant":r,"ledger_with_margin":ic+qc+M,"room":limit as i64-(ic+qc+M) as i64,
        "refused_request":refused,"outcome":outcome,"output_buffers":output,
        "retirement_delta_interval":[-(S as i64),S as i64],"allowed_nominal_excess":0}),
    )
}
fn predictions() -> Vec<Value> {
    let mut all = Vec::new();
    for (shape, g, l, cancel) in [
        ("Varying", 16000000, 4 << 30, false),
        ("Varying", 16000000, 3 << 30, false),
        ("Count", 1048576, 4 << 30, false),
        ("Count", 1048577, 4 << 30, false),
        ("Count", 8000000, 4 << 30, true),
    ] {
        for v in ["Unified", "Split"] {
            all.push(prediction(v, shape, g, l, cancel).unwrap());
        }
    }
    all
}
#[derive(Clone, Copy, Default)]
struct LedgerAccount {
    seen: bool,
    live: bool,
    current: u64,
    peak: u64,
    charge: u64,
}
#[derive(Default)]
struct Replay {
    accounts: [LedgerAccount; 2],
    peak: u64,
}
impl Replay {
    fn check(&mut self, r: &Value, split: bool, n: u64, d: u64) -> Result<(), String> {
        let op = text(r, "operation")?;
        let role = text(r, "role")?;
        let i = if split && role == "input" { 0 } else { 1 };
        let a = &mut self.accounts[i];
        let amount = num(r, "bytes")?;
        match op {
            "InputRegister" | "QueryRegister" => {
                if a.seen {
                    return Err("account registered twice".into());
                }
                a.seen = true;
                a.live = true;
                a.charge = if i == 0 { SI } else { S };
            }
            "TryGrow" => {
                if !a.live {
                    return Err("grant to unregistered account".into());
                }
                a.current = a
                    .current
                    .checked_add(amount)
                    .ok_or("replay current overflow")?;
                a.peak = a.peak.max(a.current);
                a.charge = if i == 0 { a.peak + SI } else { q(a.peak, n, d) };
            }
            "Shrink" => {
                a.current = a.current.checked_sub(amount).ok_or("replay underflow")?;
            }
            _ => {}
        }
        let current = self.accounts.iter().map(|a| a.current).sum::<u64>();
        self.peak = self.peak.max(current);
        if num(r, "peak")? != self.peak {
            return Err("combined peak differs from replay".into());
        }
        if r["live"].as_bool() != Some(self.accounts.iter().any(|a| a.live)) {
            return Err("session lifetime differs from replay".into());
        }
        for (prefix, a) in ["input", "query"].into_iter().zip(self.accounts) {
            if r[format!("{prefix}_live")].as_bool() != Some(a.live) {
                return Err(format!("{prefix} lifetime differs from replay"));
            }
            for (suffix, want) in [
                ("current", a.current),
                ("peak", a.peak),
                ("charge", a.charge),
            ] {
                if num(r, &format!("{prefix}_{suffix}"))? != want {
                    return Err(format!("{prefix} {suffix} differs from replay"));
                }
            }
        }
        if op == "Retirement" {
            let a = &mut self.accounts[i];
            if !a.live || a.current != 0 {
                return Err("invalid retirement".into());
            }
            a.live = false;
            a.charge = 0;
        }
        Ok(())
    }
}

fn marker<'a>(effects: &[&'a Value], operation: &str) -> Result<(usize, &'a Value), String> {
    let mut matching = effects
        .iter()
        .copied()
        .enumerate()
        .filter(|(_, r)| r["operation"] == operation);
    let (index, reading) = matching
        .next()
        .ok_or_else(|| format!("missing {operation}"))?;
    if matching.next().is_some() || reading["role"] != "session" {
        return Err(format!("invalid or duplicate {operation}"));
    }
    Ok((index, reading))
}

fn check_lifecycle(effects: &[&Value], expected: &Value, outcome: &str) -> Result<(), String> {
    let (held_label, dropped_label) = match outcome {
        "correct" => ("OriginalHandleDroppedCloneHeld", "LastResultHandleDropped"),
        "cooperative_refusal" => ("FailureHeld", "FailureDropped"),
        "cancelled_at_target" => ("CancelledCloneHeld", "LastCancelledHandleDropped"),
        _ => return Err("unknown lifetime path".into()),
    };
    let (held, reading) = marker(effects, held_label)?;
    let (dropped, final_reading) = marker(effects, dropped_label)?;
    let unregister = effects
        .iter()
        .rposition(|r| r["operation"] == "Unregister")
        .ok_or("missing consumer unregistration")?;
    let first_retirement = effects
        .iter()
        .position(|r| r["operation"] == "Retirement")
        .ok_or("missing retirement")?;
    let last_retirement = effects
        .iter()
        .rposition(|r| r["operation"] == "Retirement")
        .ok_or("missing retirement")?;
    let charge = num(expected, "charge")?;
    let holds_charge =
        |r: &Value| r["live"] == true && r["pool_reserved"] == 0 && r["charge"] == charge;
    if !(unregister < held && held < first_retirement && last_retirement < dropped)
        || !holds_charge(reading)
        || final_reading["live"] != false
        || final_reading["pool_reserved"] != 0
        || final_reading["charge"] != 0
    {
        return Err(format!(
            "invalid lifetime between {held_label} and {dropped_label}"
        ));
    }
    match outcome {
        "correct" => {
            let (result, reading) = marker(effects, "ResultHeld")?;
            if !(unregister < result && result < held && holds_charge(reading)) {
                return Err("invalid result handoff".into());
            }
        }
        "cooperative_refusal" => {
            let refusal = effects
                .iter()
                .position(|r| r["operation"] == "Refused")
                .ok_or("missing refusal before FailureHeld")?;
            if refusal >= held {
                return Err("refusal follows FailureHeld".into());
            }
        }
        "cancelled_at_target" => {
            const COPY_GRANT: u64 = 129_048_576; // Int64 input and 1 MiB padding.
            let (trigger, before) = marker(effects, "BeforeCancellationDrop")?;
            let (teardown, after) = marker(effects, "CancelledExecutionDropped")?;
            let target = num(expected, "aggregate_last_grant")?;
            let (input, query) = if expected["variant"] == "Split" {
                (COPY_GRANT, target)
            } else {
                (0, COPY_GRANT + target)
            };
            if !(trigger < unregister && unregister < teardown && teardown < held)
                || before["live"] != true
                || before["input_current"] != input
                || before["query_current"] != query
                || before["charge"] != charge
                || !holds_charge(after)
            {
                return Err("cancellation trigger or teardown differs from prediction".into());
            }
        }
        _ => unreachable!("outcome already validated"),
    }
    Ok(())
}

fn analyze(raw: &str) -> Result<Value, String> {
    let rows: Vec<Value> = raw
        .lines()
        .filter(|l| l.starts_with('{'))
        .map(|l| serde_json::from_str(l).map_err(|e| e.to_string()))
        .collect::<Result<_, _>>()?;
    let configs: Vec<_> = rows
        .iter()
        .filter(|r| r["kind"] == "experimental_configuration")
        .collect();
    if configs.len() != 1 {
        return Err("one configuration required".into());
    }
    let c = configs[0];
    let variant = text(c, "variant")?;
    let expected = prediction(
        variant,
        text(c, "shape")?,
        num(c, "groups")?,
        num(c, "limit")?,
        text(c, "release_path")? == "cancellation",
    )?;
    for (k, want) in [
        ("rows", 16000000),
        ("batch_rows", 8192),
        ("cgroup_limit", 4 << 30),
        ("pool_limit", 3 << 30),
        ("margin", M),
        ("slack", S),
        ("input_slack", SI),
    ] {
        if num(c, k)? != want {
            return Err(format!("configuration changed: {k}"));
        }
    }
    let effects: Vec<_> = rows
        .iter()
        .filter(|r| r["kind"] == "input_pool_effect")
        .collect();
    let bases: Vec<_> = effects
        .iter()
        .filter(|r| r["operation"] == "Baseline")
        .collect();
    if bases.len() != 1 {
        return Err("one baseline required".into());
    }
    let base = bases[0];
    let a0 = num(base, "allocator_bytes")? as i128;
    let e0 = num(base, "allocator_error_bound")?;
    if num(base, "pool_reserved")? != 0 {
        return Err("nonzero baseline pool".into());
    }
    let mut errors = Vec::new();
    let mut uncertain = Vec::new();
    let mut maxima = BTreeMap::<&str, (i128, Value)>::new();
    let mut consumers = BTreeMap::<u64, String>::new();
    let mut input_max = None;
    let mut retired = Vec::new();
    let mut refusals = Vec::new();
    let mut ip = 0;
    let mut qp = 0;
    let mut peak_charge = 0;
    let mut peak_pool = 0;
    let mut replay = Replay::default();
    let (factor_n, factor_d) = if text(c, "shape")? == "Varying" {
        (143, 72)
    } else {
        (67, 30)
    };
    for (seq, r) in effects.iter().enumerate() {
        if num(r, "sequence")? != seq as u64 {
            return Err("sequence missing or out of order".into());
        }
        let op = text(r, "operation")?;
        let role = text(r, "role")?;
        replay.check(r, variant == "Split", factor_n, factor_d)?;
        let a = num(r, "allocator_bytes")? as i128;
        let h = a - a0;
        let eb = num(r, "allocator_error_bound")?
            .checked_add(e0)
            .ok_or("counter bound overflow")?;
        num(r, "memory_current")?;
        let charge = num(r, "charge")?;
        let ic = num(r, "input_charge")?;
        let qc = num(r, "query_charge")?;
        if charge != ic + qc {
            return Err("account charges do not sum".into());
        }
        if num(r, "pool_reserved")? != num(r, "input_current")? + num(r, "query_current")? {
            return Err("current reservations do not sum".into());
        }
        if charge + M > num(c, "limit")? {
            errors.push(json!({"sequence":seq,"reason":"ledger exceeds limit"}));
        }
        if [
            "Register",
            "TryGrow",
            "Refused",
            "InnerRefused",
            "Shrink",
            "Unregister",
            "UnsupportedGrow",
        ]
        .contains(&op)
        {
            let id = num(r, "consumer_id")?;
            if op == "Register" {
                if consumers.insert(id, role.into()).is_some() {
                    return Err("duplicate consumer registration".into());
                }
            } else if consumers.get(&id).map(String::as_str) != Some(role) {
                return Err("unknown or reattributed consumer".into());
            }
            if op == "Unregister" {
                consumers.remove(&id);
            }
        }
        if [
            "UnsupportedGrow",
            "InnerRefused",
            "RetirementBlocked",
            "RegistrationRefused",
        ]
        .contains(&op)
        {
            errors.push(json!({"sequence":seq,"reason":op}));
        }
        if op == "Refused" {
            refusals.push(json!({"sequence":seq,"bytes":num(r,"bytes")?,"role":role,"query_peak":num(r,"query_peak")?}));
        }
        ip = ip.max(num(r, "input_peak")?);
        qp = qp.max(num(r, "query_peak")?);
        peak_charge = peak_charge.max(charge);
        peak_pool = peak_pool.max(num(r, "pool_reserved")?);
        let live = r["live"].as_bool().ok_or("missing live flag")?;
        if live {
            let kind = if op == "Sample" {
                "sample"
            } else {
                "pool_effect_and_mark"
            };
            if maxima.get(kind).is_none_or(|(old, _)| h > *old) {
                maxima.insert(kind, (h, (*r).clone()));
            }
            if [
                "Register",
                "TryGrow",
                "Refused",
                "InnerRefused",
                "Shrink",
                "Unregister",
                "Retirement",
                "InputRegister",
                "QueryRegister",
            ]
            .contains(&op)
                && maxima.get("pool_effect").is_none_or(|(old, _)| h > *old)
            {
                maxima.insert("pool_effect", (h, (*r).clone()));
            }
            // The user's stricter rule preserves any nominal excess as negative,
            // even when the counter interval overlaps the boundary.
            if h > charge as i128 {
                errors.push(json!({"sequence":seq,"reason":"nominal allocator exceeds charge","excess":(h-charge as i128) as i64,"counter_bound":eb,"op":op}));
            }
            if variant == "Split"
                && r["input_live"] == true
                && r["query_live"] == false
                && op != "Retirement"
            {
                if input_max.as_ref().is_none_or(|(old, _)| h > *old) {
                    input_max = Some((h, (*r).clone()));
                }
                if h > ic as i128 {
                    errors.push(json!({"sequence":seq,"reason":"input class refuted","excess":(h-ic as i128) as i64,"counter_bound":eb}));
                }
            }
        }
        if op == "Retirement" {
            if num(r, "pool_reserved")? != 0 {
                return Err("retirement with a reservation".into());
            }
            let lo = h - eb as i128;
            let hi = h + eb as i128;
            let verdict = if lo >= -(S as i128) && hi <= S as i128 {
                "supported"
            } else if hi < -(S as i128) || lo > S as i128 {
                "contradicted"
            } else {
                "undecided"
            };
            if verdict == "contradicted" {
                errors.push(
                    json!({"sequence":seq,"reason":"retirement residual outside frozen interval"}),
                );
            }
            if verdict == "undecided" {
                uncertain.push(json!({"sequence":seq,"reason":"retirement interval overlaps"}));
            }
            retired.push(json!({"role":role,"sequence":seq,"allocator_bytes":a as u64,"H":h as i64,"counter_bound":eb,"charge_before":charge,"verdict":verdict}));
        }
    }
    let outcomes: Vec<_> = rows
        .iter()
        .filter(|r| r["kind"] == "experimental_result")
        .collect();
    if outcomes.len() != 1 {
        return Err("missing final outcome; partial trace, not a peak".into());
    }
    let outcome = text(outcomes[0], "outcome")?;
    if outcome != text(&expected, "outcome")? {
        errors.push(json!({"reason":"outcome differs","actual":outcome}));
    }
    for (k, actual) in [
        ("input_peak", ip),
        ("query_peak", qp),
        ("charge", peak_charge),
    ] {
        if actual != num(&expected, k)? {
            errors.push(json!({"reason":"exact ledger prediction differs","quantity":k,"actual":actual,"expected":expected[k]}));
        }
    }
    let wanted: Vec<_> = if variant == "Split" {
        vec!["input", "query"]
    } else {
        vec!["query"]
    };
    if retired
        .iter()
        .map(|r| r["role"].as_str().unwrap())
        .collect::<Vec<_>>()
        != wanted
    {
        return Err("retirement order or count differs".into());
    }
    if !consumers.is_empty() {
        return Err("consumer registrations remain".into());
    }
    if outcome == text(&expected, "outcome")? {
        check_lifecycle(&effects, &expected, outcome)?;
    }
    match expected["refused_request"].as_u64() {
        Some(n) => {
            if refusals.len() != 1 || refusals[0]["bytes"] != n {
                errors.push(json!({"reason":"first refusal differs","expected_bytes":n}));
            }
        }
        None => {
            if !refusals.is_empty() {
                errors.push(json!({"reason":"unexpected refusal"}));
            }
        }
    }
    let partial = outcome != "correct";
    let sampled = maxima.get("sample").ok_or("no live ordinary samples")?;
    let pool = maxima.get("pool_effect").ok_or("no pool effects")?;
    let ratio = if sampled.0 > 0 {
        Some(100.0 * (peak_charge as f64 / sampled.0 as f64 - 1.0))
    } else {
        None
    };
    let ownership = rows.iter().find(|r| r["kind"] == "opaque_result");
    if !partial
        && ownership.and_then(|r| r["buffer_bytes"].as_u64()) != expected["output_buffers"].as_u64()
    {
        errors.push(json!({"reason":"result capacity differs"}));
    }
    Ok(
        json!({"prediction":expected,"outcome":outcome,"partial":partial,"baseline":base,
        "largest_recorded_pool":peak_pool,"largest_input_peak_grant":ip,"largest_query_peak_grant":qp,"largest_charge":peak_charge,
        "largest_pool_effect_H":pool.0 as i64,"largest_pool_effect":pool.1,
        "largest_sampled_H":sampled.0 as i64,"largest_sample":sampled.1,"input_before_query_max":input_max.map(|(h,r)|json!({"H":h as i64,"reading":r})),
        "retirements":retired,"refusals":refusals,"charge_over_largest_recorded_H_percent":ratio,
        "comparison_coverage":if partial{"partial observations; not a completed-run peak"}else{"sampled peak only; not continuous true memory"},
        "violations":errors,"undecided":uncertain,"verdict":if !errors.is_empty(){"contradicted"}else if !uncertain.is_empty(){"undecided"}else{"supported"}}),
    )
}
fn main() {
    let arg = env::args().nth(1).expect("trace path or --predictions");
    if arg == "--predictions" {
        println!("{}", serde_json::to_string_pretty(&predictions()).unwrap());
        return;
    }
    match fs::read_to_string(&arg)
        .map_err(|e| e.to_string())
        .and_then(|raw| analyze(&raw))
    {
        Ok(result) => {
            println!("{}", serde_json::to_string_pretty(&result).unwrap());
            if result["verdict"] != "supported" {
                std::process::exit(4);
            }
        }
        Err(e) => {
            eprintln!("unknown: {e}");
            std::process::exit(4);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn derived_refusals_and_capacity_boundary() {
        let a = prediction("Split", "Varying", 16000000, 4 << 30, false).unwrap();
        assert_eq!(a["refused_request"], 469762048);
        assert_eq!(a["input_peak"], 898104900);
        for mode in ["Unified", "Split"] {
            assert_eq!(
                prediction(mode, "Varying", 16000000, 3 << 30, false).unwrap()["refused_request"],
                268435456
            );
        }
        let a = prediction("Split", "Count", 1048576, 4 << 30, false).unwrap();
        let b = prediction("Split", "Count", 1048577, 4 << 30, false).unwrap();
        assert_ne!(a["query_charge"], b["query_charge"]);
    }
    #[test]
    fn missing_data_is_not_zero() {
        assert!(analyze("").is_err());
        assert!(num(&json!({}), "allocator_bytes").is_err());
    }
    fn fixture(cancel: bool) -> Vec<Value> {
        let (groups, grant, path, outcome) = if cancel {
            (
                8_000_000,
                369_164_288,
                "cancellation",
                "cancelled_at_target",
            )
        } else {
            (
                1_048_576,
                46_202_880,
                "completion or error on refusal",
                "correct",
            )
        };
        let combined = 129_048_576 + grant;
        let peak = combined.max(258_097_152);
        let mut rows = vec![
            json!({"kind":"experimental_configuration","variant":"Unified","shape":"Count","groups":groups,"limit":4u64<<30,"release_path":path,"rows":16000000,"batch_rows":8192,"cgroup_limit":4u64<<30,"pool_limit":3u64<<30,"margin":M,"slack":S,"input_slack":SI}),
        ];
        let mut seq = 0;
        let mut emit = |op: &str,
                        role: &str,
                        id: Option<u64>,
                        bytes: u64,
                        current: u64,
                        peak: u64,
                        h: u64,
                        live: bool| {
            rows.push(json!({"kind":"input_pool_effect","sequence":seq,"operation":op,"role":role,"consumer_id":id,"bytes":bytes,"pool_reserved":current,"peak":peak,"charge":if live{q(peak,67,30)}else{0},"live":live,"input_live":false,"input_current":0,"input_peak":0,"input_charge":0,"query_live":live,"query_current":current,"query_peak":peak,"query_charge":if live{q(peak,67,30)}else{0},"allocator_bytes":h,"allocator_error_bound":100,"memory_current":h+1000,"elapsed_us":seq*5000}));
            seq += 1;
        };
        emit("Baseline", "session", None, 0, 0, 0, 0, false);
        emit("QueryRegister", "query", None, 0, 0, 0, 0, true);
        emit("Register", "input", Some(0), 0, 0, 0, 0, true);
        emit(
            "TryGrow",
            "input",
            Some(0),
            129048576,
            129048576,
            129048576,
            0,
            true,
        );
        emit(
            "Register",
            "input",
            Some(1),
            0,
            129048576,
            129048576,
            128000000,
            true,
        );
        emit(
            "TryGrow",
            "input",
            Some(1),
            129048576,
            258097152,
            258097152,
            128000000,
            true,
        );
        emit(
            "Sample", "session", None, 0, 258097152, 258097152, 256000000, true,
        );
        emit(
            "Shrink",
            "input",
            Some(0),
            129048576,
            129048576,
            258097152,
            128000000,
            true,
        );
        emit(
            "Unregister",
            "input",
            Some(0),
            0,
            129048576,
            258097152,
            128000000,
            true,
        );
        emit(
            "Register",
            "query",
            Some(2),
            0,
            129048576,
            258097152,
            128000000,
            true,
        );
        emit(
            "TryGrow",
            "query",
            Some(2),
            grant,
            combined,
            peak,
            220000000,
            true,
        );
        if cancel {
            emit(
                "BeforeCancellationDrop",
                "session",
                None,
                0,
                combined,
                peak,
                220000000,
                true,
            );
        }
        emit(
            "Shrink",
            "query",
            Some(2),
            grant,
            129048576,
            peak,
            150000000,
            true,
        );
        emit(
            "Unregister",
            "query",
            Some(2),
            0,
            129048576,
            peak,
            150000000,
            true,
        );
        emit(
            "Shrink",
            "input",
            Some(1),
            129048576,
            0,
            peak,
            16777216,
            true,
        );
        emit("Unregister", "input", Some(1), 0, 0, peak, 16777216, true);
        let (first, held, last) = if cancel {
            (
                "CancelledExecutionDropped",
                "CancelledCloneHeld",
                "LastCancelledHandleDropped",
            )
        } else {
            (
                "ResultHeld",
                "OriginalHandleDroppedCloneHeld",
                "LastResultHandleDropped",
            )
        };
        emit(first, "session", None, 0, 0, peak, 0, true);
        emit(held, "session", None, 0, 0, peak, 0, true);
        emit("Retirement", "query", None, 0, 0, peak, 0, true);
        emit(last, "session", None, 0, 0, peak, 0, false);
        if !cancel {
            rows.push(json!({"kind":"opaque_result","buffer_bytes":16777216,"rows":1048576}));
        }
        rows.push(json!({"kind":"experimental_result","outcome":outcome,"retirements":1,"code":0}));
        rows
    }
    fn encode(rows: &[Value]) -> String {
        rows.iter()
            .map(Value::to_string)
            .collect::<Vec<_>>()
            .join("\n")
    }
    #[test]
    fn checker_rejects_deliberate_evidence_faults() {
        let good = fixture(false);
        let report = analyze(&encode(&good)).unwrap();
        assert_eq!(report["verdict"], "supported");
        assert_eq!(report["largest_sampled_H"], 256000000);
        assert_eq!(report["largest_pool_effect_H"], 220000000);
        let mut bad = good.clone();
        bad[7]["allocator_bytes"] = json!(578514126u64);
        let report = analyze(&encode(&bad)).unwrap();
        assert_eq!(report["verdict"], "contradicted");
        assert!(
            report["violations"]
                .as_array()
                .unwrap()
                .iter()
                .any(|v| v["reason"] == "nominal allocator exceeds charge")
        );
        let mut bad = good.clone();
        bad[7]
            .as_object_mut()
            .unwrap()
            .remove("allocator_error_bound");
        assert!(analyze(&encode(&bad)).is_err());
        let mut bad = good.clone();
        bad[5]["role"] = json!("query");
        assert!(analyze(&encode(&bad)).is_err());
        let mut bad = good.clone();
        bad.iter_mut()
            .find(|r| r["operation"] == "Retirement")
            .unwrap()["allocator_bytes"] = json!(3 << 20);
        assert_eq!(analyze(&encode(&bad)).unwrap()["verdict"], "contradicted");
        let mut bad = good.clone();
        bad[6]["query_peak"] = json!(1);
        assert!(analyze(&encode(&bad)).is_err());
        let mut bad = good;
        bad.pop();
        assert!(analyze(&encode(&bad)).is_err());
    }

    #[test]
    fn cancellation_requires_the_trigger_and_clone_lifetime() {
        let good = fixture(true);
        assert_eq!(analyze(&encode(&good)).unwrap()["verdict"], "supported");
        for marker in [
            "BeforeCancellationDrop",
            "CancelledExecutionDropped",
            "CancelledCloneHeld",
            "LastCancelledHandleDropped",
        ] {
            let mut bad = good.clone();
            bad.iter_mut().find(|r| r["operation"] == marker).unwrap()["operation"] =
                json!("Other");
            assert!(analyze(&encode(&bad)).is_err(), "accepted missing {marker}");
        }
        let mut bad = good;
        bad.iter_mut()
            .find(|r| r["operation"] == "BeforeCancellationDrop")
            .unwrap()["operation"] = json!("Other");
        bad.iter_mut().find(|r| r["operation"] == "Sample").unwrap()["operation"] =
            json!("BeforeCancellationDrop");
        assert!(analyze(&encode(&bad)).is_err());
    }

    #[test]
    fn post_retirement_sample_is_not_a_live_maximum() {
        let mut rows = fixture(false);
        let before = analyze(&encode(&rows)).unwrap();
        let last = rows
            .iter()
            .position(|r| r["operation"] == "LastResultHandleDropped")
            .unwrap();
        let mut sample = rows[last].clone();
        sample["sequence"] = json!(num(&sample, "sequence").unwrap() + 1);
        sample["operation"] = json!("Sample");
        sample["allocator_bytes"] = json!(1_000_000_000);
        rows.insert(last + 1, sample);
        let after = analyze(&encode(&rows)).unwrap();
        assert_eq!(after, before);
    }
}
