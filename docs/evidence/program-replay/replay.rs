use serde_json::{Value, json};
use std::{env, process::Command};

fn command(program: &str, args: &[&str]) -> Result<String, String> {
    let out = Command::new(program)
        .args(args)
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(format!(
            "{program} {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    String::from_utf8(out.stdout).map_err(|e| e.to_string())
}
fn committed(path: &str) -> Result<String, String> {
    command("git", &["show", &format!("HEAD:{path}")])
}
fn number(v: &Value, key: &str) -> Result<u64, String> {
    v[key]
        .as_u64()
        .ok_or_else(|| format!("missing unsigned {key}"))
}
fn charge(p: u64, n: u64, d: u64) -> u64 {
    u64::try_from((u128::from(p) * u128::from(n)).div_ceil(u128::from(d))).unwrap()
}
fn fits(p0: u64, q: u64, m: u64, l: u64) -> bool {
    u128::from(p0) + u128::from(q) + u128::from(m) <= u128::from(l)
}
fn factor(c: &Value) -> Result<(u64, u64), String> {
    if c["batch_rows"] != 8192 || c["partitions"] != 1 || c["temporary_files"] != false {
        return Err("configuration outside datasheet".into());
    }
    match c["shape"].as_str() {
        Some("Count") => Ok((67, 30)),
        Some("Sum") => Ok((75, 38)),
        Some("Fixed") => Ok((127, 56)),
        Some("Varying") => Ok((143, 72)),
        _ => Err("no datasheet".into()),
    }
}
#[derive(Default)]
struct Comparison {
    peak_charge: u64,
    point: usize,
    clear: usize,
    unknown_error: usize,
    max_excess: Option<i128>,
    witness: Option<usize>,
}
impl Comparison {
    fn read(&mut self, q: u64, h: i128, error: Option<u64>, line: usize) {
        self.peak_charge = self.peak_charge.max(q);
        let excess = h - i128::from(q);
        if self.max_excess.is_none_or(|old| excess > old) {
            self.max_excess = Some(excess);
            self.witness = Some(line);
        }
        self.point += usize::from(excess > 0);
        match error {
            Some(e) => self.clear += usize::from(excess > i128::from(e)),
            None => self.unknown_error += 1,
        }
    }
    fn value(&self, hmax: i128) -> Value {
        json!({"peak_query_charge":self.peak_charge,"sampled_process_growth_max":hmax,
            "point_excess_readings":self.point,"beyond_bound_excess_readings":self.clear,
            "unknown_error_readings":self.unknown_error,"max_point_excess":self.max_excess,
            "max_excess_stdout_line":self.witness})
    }
}
fn records(s: &str) -> Result<Vec<(usize, Value)>, String> {
    s.lines()
        .enumerate()
        .filter(|(_, l)| l.starts_with('{'))
        .map(|(i, l)| {
            serde_json::from_str(l)
                .map(|v| (i + 1, v))
                .map_err(|e| format!("line {}: {e}", i + 1))
        })
        .collect()
}
fn analyze(id: &str, stdout: &str, stderr: &str) -> Result<Value, String> {
    let rs = records(stdout)?;
    let baseline: Vec<_> = rs
        .iter()
        .filter(|(_, v)| v["kind"] == "memory_sample" && v["phase"] == "baseline")
        .collect();
    if baseline.len() != 1 {
        return Err(format!("{} baselines", baseline.len()));
    }
    let (bl, b) = baseline[0];
    let a0 = number(b, "allocator_bytes")?;
    let p0 = number(b, "pool_reserved")?;
    let e0 = b["allocator_error_bound"].as_u64();
    let outcome = rs
        .iter()
        .find(|(_, v)| v["kind"] == "program_result" || v["kind"] == "query_result")
        .map(|(_, v)| v["outcome"].clone())
        .unwrap_or(Value::Null);
    let historical_prefix_calls = stdout
        .lines()
        .chain(stderr.lines())
        .filter(|l| l.starts_with("try-grow call="))
        .count();
    let effects: Vec<_> = rs
        .iter()
        .filter(|(_, v)| v["kind"] == "pool_effect_reading")
        .collect();
    if effects.is_empty() {
        return Ok(
            json!({"id":id,"outcome":outcome,"coverage":"no complete pool-effect stream",
            "historical_prefix_call_lines":historical_prefix_calls,
            "present_guard":null,"plain_ledger":null,"datasheet_ledger":null,
            "reason":"No complete requests/releases or call-time kernel observations. Prefix logging is not complete replay."}),
        );
    }
    for (i, (_, v)) in effects.iter().enumerate() {
        if number(v, "sequence")? != i as u64 {
            return Err("pool-effect sequence gap".into());
        }
    }
    let config = records(stderr)?
        .into_iter()
        .find(|(_, v)| v["kind"] == "program_configuration")
        .ok_or("missing configuration")?
        .1;
    let (n, d) = factor(&config)?;
    let l = number(&config, "cgroup_limit")?;
    let m = number(&config, "guard_margin")?;
    let inner_limit = number(&config, "pool_limit")?;
    let mut r = 0_u64;
    let mut peak = 0_u64;
    let mut plain = Comparison::default();
    let mut scaled = Comparison::default();
    let mut hmax = i128::MIN;
    let mut plain_refusal = Value::Null;
    let mut scaled_refusal = Value::Null;
    let mut guard_refusal = Value::Null;
    let mut accepts = 0;
    let mut bypass = 0;
    let mut registrations = 0;
    let mut unregistrations = 0;
    let mut query_id = None;
    let mut readings = 0;
    for (line, v) in rs.iter().filter(|(line, _)| line > bl) {
        if v["kind"] == "pool_effect_reading" && v["consumer"] == "SingleHashAggregateStream[0]" {
            let bytes = number(v, "bytes")?;
            let before = number(v, "pool_before")?;
            let after = number(v, "pool_after")?;
            let sequence = number(v, "sequence")?;
            let this_id = number(v, "consumer_id")?;
            if query_id.is_some_and(|q| q != this_id) {
                return Err("multiple query consumers".into());
            }
            query_id = Some(this_id);
            let op = v["operation"].as_str().ok_or("missing operation")?;
            match op {
                "Register" => {
                    registrations += 1;
                    if before != after {
                        return Err("register changed pool".into());
                    }
                }
                "Unregister" => {
                    unregistrations += 1;
                    if before != after {
                        return Err("unregister changed pool".into());
                    }
                }
                "TryGrow" | "Grow" | "Refused" => {
                    let proposed = r.checked_add(bytes).ok_or("reservation overflow")?;
                    let next_peak = peak.max(proposed);
                    let request = json!({"sequence":sequence,"stdout_line":line,"bytes":bytes,"query_before":r});
                    if plain_refusal.is_null() && !fits(p0, proposed, m, l) {
                        plain_refusal = request.clone();
                    }
                    if scaled_refusal.is_null() && !fits(p0, charge(next_peak, n, d), m, l) {
                        scaled_refusal = request.clone();
                    }
                    if op == "Refused" {
                        if guard_refusal.is_null() {
                            guard_refusal = request;
                        }
                        if before != after {
                            return Err("refusal changed pool".into());
                        }
                    } else {
                        if before.checked_add(bytes) != Some(after) {
                            return Err("grow effect mismatch".into());
                        }
                        if op == "TryGrow" {
                            accepts += 1;
                        } else {
                            bypass += 1;
                        }
                        r = proposed;
                        peak = peak.max(r);
                    }
                }
                "Shrink" => {
                    if before.checked_sub(bytes) != Some(after) {
                        return Err("shrink effect mismatch".into());
                    }
                    r = r
                        .checked_sub(bytes)
                        .ok_or("shrink exceeds query reservation")?;
                }
                _ => return Err(format!("unknown effect {op}")),
            }
        }
        if matches!(
            v["kind"].as_str(),
            Some("memory_sample" | "phase_reading" | "pool_effect_reading")
        ) {
            let h = i128::from(number(v, "allocator_bytes")?) - i128::from(a0);
            let error = e0
                .zip(v["allocator_error_bound"].as_u64())
                .and_then(|(x, y)| x.checked_add(y));
            hmax = hmax.max(h);
            readings += 1;
            // Compare callback/post-effect ledger in file order, not invented atomic snapshots.
            plain.read(r, h, error, *line);
            scaled.read(charge(peak, n, d), h, error, *line);
        }
    }
    if registrations != 1 || unregistrations != 1 || r != 0 || readings == 0 {
        return Err("incomplete query lifecycle or readings".into());
    }
    let completed = outcome == "correct";
    let ceiling = charge(peak, n, d);
    Ok(
        json!({"id":id,"outcome":outcome,"coverage":"complete pool effects; call-time kernel observation absent",
        "configuration":config,"baseline_pool":p0,"baseline_allocator":a0,"query_peak":peak,
        "factor":[n,d],"readings":readings,"inner_pool_peak_fits":p0.checked_add(peak).is_some_and(|p|p<=inner_limit),
        "present_guard":{"first_recorded_refusal":guard_refusal,"successful_try_grows":accepts,"infallible_bypasses":bypass,
            "recorded_completion":completed,"counterfactual_completion":null,"numerical_charge":null,"sample_exceeds_charge":null},
        "plain_ledger":{"first_refused_request":plain_refusal,"all_recorded_requests_pass":plain_refusal.is_null(),
            "completion_on_unchanged_recorded_path":completed && plain_refusal.is_null(),"comparison":plain.value(hmax)},
        "datasheet_ledger":{"first_refused_request":scaled_refusal,"all_recorded_requests_pass":scaled_refusal.is_null(),
            "completion_on_unchanged_recorded_path":completed && scaled_refusal.is_null(),"comparison":scaled.value(hmax),
            "benchmark_slack":0,"remaining_slack_room":i128::from(l)-i128::from(m)-i128::from(p0)-i128::from(ceiling),
            "retirement_applied":false}}),
    )
}
fn run() -> Result<(), String> {
    let root = env::args()
        .nth(1)
        .ok_or("usage: program-replay REPO (JSON stdout; partial coverage exits 4)")?;
    env::set_current_dir(root).map_err(|e| e.to_string())?;
    let head = command("git", &["rev-parse", "HEAD"])?;
    let paths = command("git", &["ls-files", "docs/evidence"])?;
    let mut results = Vec::new();
    let mut excluded = Vec::new();
    let mut add = |id: String, out: String, err: String| {
        if !out.contains("\"memory_sample\"") {
            excluded.push(json!({"id":id,"reason":"no memory samples"}));
            return;
        }
        results.push(analyze(&id, &out, &err).unwrap_or_else(|e| {
            json!({"id":id,"coverage":"malformed or incomplete; not salvaged","error":e,
            "present_guard":null,"plain_ledger":null,"datasheet_ledger":null})
        }));
    };
    for path in paths.lines().filter(|p| p.ends_with("/stdout.log")) {
        let errpath = path.replace("/stdout.log", "/stderr.log");
        let err = if paths.lines().any(|p| p == errpath) {
            committed(&errpath)?
        } else {
            String::new()
        };
        add(path.into(), committed(path)?, err);
    }
    for archive in ["gap-raw", "batch-raw", "group-state-raw"] {
        let path = format!("docs/evidence/{archive}.tar.gz");
        command("git", &["diff", "--exit-code", "HEAD", "--", &path])?;
        let members = command("tar", &["-tf", &path])?;
        for member in members.lines().filter(|p| {
            p.ends_with(".log")
                && ["final-", "run-", "owned-", "groups-", "named-known-failure"]
                    .iter()
                    .any(|prefix| p.starts_with(prefix))
        }) {
            add(
                format!("{path}:{member}"),
                command("tar", &["-xOf", &path, member])?,
                String::new(),
            );
        }
    }
    results.sort_by_key(|v| v["id"].as_str().unwrap().to_owned());
    let complete = results
        .iter()
        .filter(|v| v["datasheet_ledger"].is_object())
        .count();
    println!("{}",serde_json::to_string_pretty(&json!({"source_commit":head.trim(),"traces":results.len(),
        "complete_pool_effect_traces":complete,"partial_coverage":complete!=results.len(),"results":results,"excluded":excluded})).unwrap());
    if complete != results.len() {
        eprintln!("WARNING: replay coverage is partial; unknown fields remain null");
        std::process::exit(4);
    }
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle_and_first_refusal() {
        let baseline = json!({"kind":"memory_sample","phase":"baseline","allocator_bytes":100,"pool_reserved":10,"allocator_error_bound":1});
        let config = json!({"kind":"program_configuration","batch_rows":8192,"partitions":1,"temporary_files":false,
            "shape":"Count","cgroup_limit":15,"guard_margin":1,"pool_limit":100});
        let mut rows = vec![baseline];
        for (seq, op, bytes, before, after, a) in [
            (0, "Register", 0, 10, 10, 100),
            (1, "TryGrow", 2, 10, 12, 104),
            (2, "TryGrow", 3, 12, 15, 107),
            (3, "Shrink", 5, 15, 10, 107),
            (4, "Unregister", 0, 10, 10, 107),
        ] {
            rows.push(json!({"kind":"pool_effect_reading","sequence":seq,"consumer":"SingleHashAggregateStream[0]",
                "consumer_id":1,"operation":op,"bytes":bytes,"pool_before":before,"pool_after":after,
                "allocator_bytes":a,"allocator_error_bound":1}));
        }
        rows.push(json!({"kind":"program_result","outcome":"correct"}));
        let trace = rows
            .iter()
            .map(Value::to_string)
            .collect::<Vec<_>>()
            .join("\n");
        let v = analyze("synthetic", &trace, &config.to_string()).unwrap();
        assert_eq!(v["plain_ledger"]["first_refused_request"]["sequence"], 2);
        assert_eq!(
            v["datasheet_ledger"]["first_refused_request"]["sequence"],
            1
        );
        assert_eq!(v["datasheet_ledger"]["comparison"]["peak_query_charge"], 12);
        assert_eq!(v["datasheet_ledger"]["retirement_applied"], false);
        assert_eq!(v["plain_ledger"]["comparison"]["max_point_excess"], 7);
    }
    #[test]
    fn rounding_and_capacity() {
        assert_eq!(charge(1, 67, 30), 3);
        assert_eq!(charge(30, 67, 30), 67);
        assert!(fits(10, 20, 2, 32));
        assert!(!fits(10, 21, 2, 32));
        assert!(!fits(u64::MAX, 1, 0, u64::MAX));
    }
    #[test]
    fn missing_is_not_zero() {
        assert!(number(&json!({"x":null}), "x").is_err());
        assert!(records("{broken\n").is_err());
        let b = "{\"kind\":\"memory_sample\",\"phase\":\"baseline\",\"allocator_bytes\":100,\"pool_reserved\":50}";
        let v = analyze("old", b, "").unwrap();
        assert!(v["datasheet_ledger"].is_null());
        assert!(analyze("duplicate", &format!("{b}\n{b}"), "").is_err());
    }
    #[test]
    fn uncertainty_is_preserved() {
        let mut c = Comparison::default();
        c.read(10, 12, Some(3), 1);
        c.read(10, 14, None, 2);
        c.read(10, 14, Some(3), 3);
        assert_eq!((c.point, c.clear, c.unknown_error), (3, 1, 1));
    }
}
