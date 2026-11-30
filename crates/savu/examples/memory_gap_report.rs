//! Summarize diagnostic logs without subtracting unrelated peaks. Missing or
//! OOM-truncated evidence is partial and returns exit 4, while retaining samples.
use serde_json::{Value, json};
use std::{error::Error, process::ExitCode};

fn summarize(input: &str) -> Result<Value, Box<dyn Error>> {
    let mut baseline = None;
    let mut at_max_gap = None;
    let mut max_gap = None;
    let mut peak_pool = None;
    let mut peak_allocator = None;
    let mut peak_current = None;
    let mut samples = 0;
    let mut end = false;
    let mut source_missing = false;
    let mut outcome = None;
    let mut process_exit = None;
    let mut batch_configuration = None;
    let mut ownership_proof = None;
    for line in input
        .lines()
        .filter(|line| line.starts_with('{') || line.contains("\"kind\":"))
    {
        // stdout records can share a line with stderr diagnostics. Preserve
        // every JSON record; malformed or truncated JSON still fails.
        let start = line.find('{').ok_or("sample marker without JSON object")?;
        let value: Value = serde_json::from_str(&line[start..])?;
        match value["kind"].as_str() {
            Some("batch_configuration") => batch_configuration = Some(value),
            Some("ownership_proof") => ownership_proof = Some(value),
            Some("memory_sample") => {
                if value["complete"] != true {
                    source_missing = true;
                    continue;
                }
                let pool = value["pool_reserved"]
                    .as_u64()
                    .ok_or("missing pool bytes")?;
                let allocator = value["allocator_bytes"]
                    .as_i64()
                    .ok_or("missing allocator bytes")?;
                let current = value["memory_current"]
                    .as_u64()
                    .ok_or("missing kernel bytes")?;
                let gap = i128::from(allocator) - i128::from(pool);
                match value["phase"].as_str() {
                    Some("baseline") if baseline.is_none() && samples == 0 => baseline = Some(gap),
                    Some("sample") if baseline.is_some() && !end => (),
                    Some("end") if baseline.is_some() && !end => end = true,
                    _ => return Err("missing, duplicate or out-of-order sample phase".into()),
                }
                samples += 1;
                peak_pool = Some(peak_pool.map_or(pool, |old: u64| old.max(pool)));
                peak_allocator =
                    Some(peak_allocator.map_or(allocator, |old: i64| old.max(allocator)));
                peak_current = Some(peak_current.map_or(current, |old: u64| old.max(current)));
                if max_gap.is_none_or(|old| gap > old) {
                    max_gap = Some(gap);
                    at_max_gap = Some(value);
                }
            }
            Some("query_result") => outcome = value["outcome"].as_str().map(str::to_owned),
            Some("process_exit") => process_exit = value["code"].as_i64(),
            _ => (),
        }
    }
    let complete = end
        && samples > 0
        && !source_missing
        && matches!(
            outcome.as_deref(),
            Some("correct" | "physical_refusal" | "query_error")
        );
    Ok(json!({
        "complete_observed_window":complete,
        "coverage_warning": if complete { "sampled, sequential readings; transient peaks may be missed" }
            else { "partial or missing evidence; values are observed only, not complete peaks" },
        "samples":samples, "outcome":outcome, "process_exit":process_exit,
        "batch_configuration":batch_configuration,
        "ownership_proof":ownership_proof,
        "max_observed_gap_percent":at_max_gap.as_ref().and_then(|v| v["pool_reserved"].as_u64())
            .filter(|pool| *pool > 0).zip(max_gap).map(|(pool, gap)| 100.0 * gap as f64 / pool as f64),
        "oom_kill_reported":input.lines().any(|line| line == "Finished with result: oom-kill"),
        "baseline_allocator_minus_pool":baseline,
        "max_observed_allocator_minus_pool":max_gap,
        "max_observed_gap_above_baseline":max_gap.zip(baseline).map(|(peak, base)| peak - base),
        "at_max_observed_gap":at_max_gap,
        "sampled_peak_pool":peak_pool, "sampled_peak_allocator":peak_allocator,
        "sampled_peak_memory_current":peak_current,
    }))
}

fn main() -> ExitCode {
    let mut partial = false;
    let mut files = 0;
    for path in std::env::args().skip(1) {
        files += 1;
        match std::fs::read_to_string(&path)
            .map_err(|error| Box::new(error) as Box<dyn Error>)
            .and_then(|input| summarize(&input))
        {
            Ok(mut report) => {
                partial |= report["complete_observed_window"] != true;
                report["file"] = path.into();
                println!("{report}");
            }
            Err(error) => {
                partial = true;
                println!(
                    "{}",
                    json!({"file":path, "complete_observed_window":false,
                    "error":error.to_string()})
                );
            }
        }
    }
    if partial || files == 0 {
        ExitCode::from(4)
    } else {
        ExitCode::SUCCESS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reading(phase: &str, pool: u64, allocator: u64, current: u64) -> String {
        json!({"kind":"memory_sample", "phase":phase, "pool_reserved":pool,
            "allocator_bytes":allocator,"memory_current":current,"complete":true})
        .to_string()
    }

    #[test]
    fn gaps_use_paired_samples_not_independent_peaks() {
        let input = [
            reading("baseline", 0, 10, 20),
            reading("sample", 100, 120, 150),
            reading("end", 10, 90, 160),
            json!({"kind":"query_result","outcome":"correct"}).to_string(),
        ]
        .join("\n");
        let report = summarize(&input).unwrap();
        assert_eq!(report["max_observed_allocator_minus_pool"], 80);
        assert_eq!(report["max_observed_gap_above_baseline"], 70);
        assert_eq!(report["at_max_observed_gap"]["pool_reserved"], 10);
        assert_eq!(report["max_observed_gap_percent"], 800.0);
        assert_eq!(report["complete_observed_window"], true);
    }

    #[test]
    fn truncated_or_missing_measurements_never_become_complete() {
        let partial = summarize(&reading("baseline", 0, 10, 20)).unwrap();
        assert_eq!(partial["complete_observed_window"], false);
        assert!(partial["outcome"].is_null());
        assert!(partial["max_observed_gap_percent"].is_null());
        let empty = summarize("").unwrap();
        assert!(empty["sampled_peak_allocator"].is_null());
        assert!(summarize(r#"{"kind":"memory_sample","complete":true}"#).is_err());
    }

    #[test]
    fn a_sample_interleaved_with_plan_text_is_not_lost() {
        let input = format!(
            "{}\nDataSourceExec: {}\n{}\n",
            reading("baseline", 0, 10, 20),
            reading("sample", 100, 600, 700),
            reading("end", 10, 90, 160)
        );
        let report = summarize(&input).unwrap();
        assert_eq!(report["samples"], 3);
        assert_eq!(report["max_observed_allocator_minus_pool"], 500);
    }

    #[test]
    fn an_outcome_interleaved_with_error_text_is_not_lost() {
        let input = format!(
            "{}\n{}\naudit outcome: {{\"kind\":\"query_result\",\"outcome\":\"physical_refusal\"}}\n",
            reading("baseline", 100, 120, 150),
            reading("end", 100, 120, 150)
        );
        let report = summarize(&input).unwrap();
        assert_eq!(report["outcome"], "physical_refusal");
        assert_eq!(report["complete_observed_window"], true);
    }

    #[test]
    fn batch_dimensions_survive_an_oom_truncated_trace() {
        let dimensions = json!({"kind":"batch_configuration",
            "largest_input_batch_value_bytes":65536,
            "largest_input_batch_backing_buffer_bytes":128000000});
        let ownership = json!({"kind":"ownership_proof", "original_array_dropped":true});
        let input = format!(
            "{dimensions}\n{ownership}\n{}\nFinished with result: oom-kill\n",
            reading("baseline", 100, 120, 150)
        );
        let report = summarize(&input).unwrap();
        assert_eq!(report["batch_configuration"], dimensions);
        assert_eq!(report["ownership_proof"], ownership);
        assert_eq!(report["oom_kill_reported"], true);
        assert_eq!(report["complete_observed_window"], false);
    }
}
