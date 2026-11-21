use serde_json::Value;
use std::{env, fs};
fn text(v: &Value) -> String {
    v.as_str().map(str::to_owned).unwrap_or_else(|| {
        if v.is_null() {
            "unknown".into()
        } else {
            v.to_string()
        }
    })
}
fn name(v: &Value) -> String {
    v["id"]
        .as_str()
        .unwrap()
        .trim_start_matches("docs/evidence/")
        .trim_end_matches("/stdout.log")
        .to_owned()
}
fn main() {
    let path = env::args().nth(1).expect("results.json path");
    let data: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    let rows = data["results"].as_array().unwrap();
    let full: Vec<_> = rows
        .iter()
        .filter(|v| v["datasheet_ledger"].is_object())
        .collect();
    println!(
        "# Stage 4 replay: per-trace results\n\nSource commit: `{}`. Read-only analyzer: `ed21266`. No new query runs.\n",
        text(&data["source_commit"])
    );
    println!(
        "{} canonical measured attempts were read. {} contain complete pool effects. The analyzer exits **4** because coverage is partial. One historical group trace is malformed and is not salvaged. Full machine-readable fields are in [results.json](evidence/program-replay/results.json). Method and assumptions are in [replay-method.md](replay-method.md).\n",
        rows.len(),
        full.len()
    );
    println!(
        "All bytes below compare query charge with **whole-process allocator growth H above baseline**, not isolated aggregate holdings or physical charge. Maxima are of recorded readings. They are not continuous peaks. The 33 completed traces have full observed lifetimes; six cancellations cover only the cancelled path. The same request schedule is assumed. All 39 use L=4294967296, M=67108864, inner pool=3221225472; individual input baselines remain in JSON.\n"
    );
    println!(
        "## Present guard\n\nAcceptance is read from successful pool effects, not recomputed from an invented observation. Call-time kernel observations and thus numerical guard charge, charge/peak ratio and charge-excess checks are **unknown for every row**. No infallible growth occurs in these query windows. No completion beyond a cancelled path is inferred.\n\n| Trace | Actual result | Successful grow decisions | First recorded refusal | Replay completion |\n|---|---|---:|---|---|"
    );
    for v in &full {
        let g = &v["present_guard"];
        println!(
            "| {} | {} | {} | {} | {} |",
            name(v),
            text(&v["outcome"]),
            g["successful_try_grows"],
            if g["first_recorded_refusal"].is_null() {
                "none".into()
            } else {
                text(&g["first_recorded_refusal"])
            },
            if v["outcome"] == "correct" {
                "recorded completion; numeric replay unknown"
            } else {
                "cancelled; continuation unknown"
            }
        );
    }
    for (rule, label) in [
        ("plain_ledger", "Plain releasing ledger"),
        (
            "datasheet_ledger",
            "Datasheet factor with kept peak, s=0 benchmark",
        ),
    ] {
        println!(
            "\n## {label}\n\nCharges exclude P0 and M for the H comparison; admission includes both. `clear` means H exceeds charge by more than the sum of the two counter bounds. A positive point excess within that bound is undecided. Line numbers refer to canonical stdout. The event ledger follows file order; readings are not atomic across counters.\n"
        );
        println!(
            "| Trace | First refusal | Path verdict | Peak query charge | Recorded H maximum | Charge over H maximum | Excess readings: point / clear | Maximum point excess (line) |\n|---|---|---|---:|---:|---:|---:|---|"
        );
        for v in &full {
            let r = &v[rule];
            let c = &r["comparison"];
            let q = c["peak_query_charge"].as_f64().unwrap();
            let h = c["sampled_process_growth_max"].as_f64().unwrap();
            println!(
                "| {} | {} | {} | {} | {} | {:.4}% | {} / {} | {} ({}) |",
                name(v),
                if r["first_refused_request"].is_null() {
                    "none".into()
                } else {
                    text(&r["first_refused_request"])
                },
                if !r["all_recorded_requests_pass"].as_bool().unwrap() {
                    "refuses recorded path"
                } else if v["outcome"] == "correct" {
                    "all recorded requests pass; complete path"
                } else {
                    "all prefix requests pass; cancelled"
                },
                c["peak_query_charge"],
                c["sampled_process_growth_max"],
                100.0 * (q / h - 1.0),
                c["point_excess_readings"],
                c["beyond_bound_excess_readings"],
                c["max_point_excess"],
                c["max_excess_stdout_line"]
            );
        }
    }
    println!(
        "\n## Remaining room for an independently justified s\n\nThis is L−M−P0−ceil(kPmax), not a selected slack or a proven residual bound. Cancellation values are prefix-only.\n\n| Trace | Bytes |\n|---|---:|"
    );
    for v in &full {
        println!(
            "| {} | {} |",
            name(v),
            v["datasheet_ledger"]["remaining_slack_room"]
        );
    }
    println!(
        "\n## Older traces: incomplete decision coverage\n\nFor **each row and each of the three rules**, the first counterfactual refusal, completion, peak replay charge versus true sampled peak, and sample-excess test are unknown. The actual result below is not a replay result. Prefix-call logging is incomplete and omits releases. A missing outcome stays unknown, including process failures that did not emit query_result. Killed/refused traces are partial, not full peaks.\n\n| Trace | Recorded query outcome | Coverage | Prefix growth lines |\n|---|---|---|---:|"
    );
    for v in rows.iter().filter(|v| !v["datasheet_ledger"].is_object()) {
        println!(
            "| {} | {} | {} | {} |",
            name(v),
            text(&v["outcome"]),
            text(&v["coverage"]),
            text(&v["historical_prefix_call_lines"])
        );
    }
    println!("\n## Exclusions\n");
    for v in data["excluded"].as_array().unwrap() {
        println!("- `{}`: {}.", text(&v["id"]), text(&v["reason"]));
    }
    println!(
        "\nArchive build/environment logs and deliberate parser-fault fixtures are not query attempts. Combined analysis files duplicate canonical traces and are not counted again. The excluded named-failure test is preserved, not silently skipped as a passed replay.\n"
    );
    println!(
        "## What is still unknown\n\nNo exact numerical replay of the current guard is possible without its call-time observation and validity state. Older traces lack complete calls. Registration callbacks do not prove retirement. No value of s or physical margin was established here. Factors are source-derived leading-event ratios, not certified all-times whole-process bounds. Peak overcharge does not imply coverage at every earlier instant. A real policy can change scheduling and execution; passing this recorded path is not a new run.\n"
    );
    let clear = full
        .iter()
        .filter(|v| {
            v["datasheet_ledger"]["comparison"]["beyond_bound_excess_readings"]
                .as_u64()
                .unwrap()
                > 0
        })
        .count();
    let largest = full
        .iter()
        .max_by_key(|v| {
            v["datasheet_ledger"]["comparison"]["max_point_excess"]
                .as_i64()
                .unwrap()
        })
        .unwrap();
    print!(
        "## Coverage finding\n\nThe factor-only s=0 benchmark is exceeded beyond counter bounds in {clear} of {} instrumented traces. The largest point excess is {} bytes at stdout line {} in `{}`. This contradicts an all-times bound on **whole-process growth H** using that factor alone. It does not refute the conditional Lean theorem or establish the aggregate's isolated debt. Startup/process slack remains a required, unproved input.\n",
        full.len(),
        largest["datasheet_ledger"]["comparison"]["max_point_excess"],
        largest["datasheet_ledger"]["comparison"]["max_excess_stdout_line"],
        name(largest)
    );
}
