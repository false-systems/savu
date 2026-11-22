//! Offline application of the frozen coverage rules. Never constructs or executes a query.
#![forbid(unsafe_code)]
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fs,
    path::Path,
};

type Counts = BTreeMap<(String, String, String), (usize, BTreeSet<String>)>;
type Bounds = BTreeMap<String, Vec<Option<u64>>>;

fn text(v: &Value) -> &str {
    v.as_str().expect("required string")
}
fn array(v: &Value) -> &[Value] {
    v.as_array().expect("required array")
}
fn variable(t: &str) -> bool {
    [
        "Utf8",
        "Binary",
        "List",
        "Map",
        "Union",
        "Struct",
        "Dictionary",
    ]
    .iter()
    .any(|part| t.contains(part))
}
fn typed(f: &Value) -> Value {
    json!({"type":f["type"],"nullable":f["nullable"]})
}
fn column_index(expr: &str) -> Option<usize> {
    expr.rsplit_once('@')?.1.parse().ok()
}
fn inherited(field: &Value, inputs: &[Value], children: &[Vec<Option<u64>>]) -> Option<u64> {
    let mut found = Vec::new();
    for (fields, widths) in inputs.iter().zip(children) {
        for (f, width) in array(fields).iter().zip(widths) {
            if f["name"] == field["name"] {
                found.push(*width);
            }
        }
    }
    if found.is_empty() || found.contains(&None) {
        None
    } else {
        found.into_iter().flatten().max()
    }
}
fn expression_bound(expr: &Value, child: &[Option<u64>]) -> Option<u64> {
    if !variable(text(&expr["type"])) {
        return Some(0);
    }
    column_index(text(&expr["expression"])).and_then(|i| child.get(i).copied().flatten())
}

// These two literal-set filters and one bounded substring are present in the
// saved plans. The checks inspect the actual expression; no query-number override.
fn output_bounds(node: &Value, nodes: &Bounds) -> Vec<Option<u64>> {
    let inputs = array(&node["input_fields"]);
    let path = text(&node["path"]);
    let children: Vec<_> = (0..inputs.len())
        .map(|i| nodes[&format!("{path}.{i}")].clone())
        .collect();
    let op = text(&node["operator"]);
    let display = text(&node["display"]);
    let mut out: Vec<_> = array(&node["output_fields"])
        .iter()
        .map(|f| {
            if !variable(text(&f["type"])) {
                Some(0)
            } else {
                inherited(f, inputs, &children)
            }
        })
        .collect();
    for (i, f) in array(&node["output_fields"]).iter().enumerate() {
        if op == "ProjectionExec" {
            let marker = format!(" as {}", text(&f["name"]));
            if let Some((before, _)) = display.rsplit_once(&marker) {
                let source = before.rsplit([',', '[']).next().unwrap().trim();
                if let Some(index) = column_index(source) {
                    out[i] = children[0].get(index).copied().flatten();
                }
            }
        }
        if op == "FilterExec" && f["type"] == "Utf8" {
            if f["name"] == "n_name"
                && (display.contains("n_name@1 = FRANCE OR n_name@1 = GERMANY")
                    || display.contains("n_name@1 = GERMANY OR n_name@1 = FRANCE"))
            {
                out[i] = Some(7);
            }
            if f["name"] == "l_shipmode"
                && display.contains(" = MAIL OR l_shipmode@")
                && display.contains(" = SHIP)")
            {
                out[i] = Some(4);
            }
        }
        if op == "ProjectionExec"
            && f["name"] == "cntrycode"
            && f["type"] == "Utf8"
            && display.contains("substr(c_phone@0, 1, 2) as cntrycode")
        {
            // Two Unicode scalar values use at most eight UTF-8 bytes. This is
            // a value-width bound, not a bound on container allocation capacity.
            out[i] = Some(8);
        }
    }
    if let Some(agg) = node.get("aggregate") {
        let keys = array(&agg["keys"]);
        for (i, key) in keys.iter().enumerate() {
            out[i] = expression_bound(key, &children[0]);
        }
        // Scalar results can inherit their input value's bound. Partial list
        // states remain unknown; no bound is inferred from the final scalar.
        for (i, f) in array(&node["output_fields"])
            .iter()
            .enumerate()
            .skip(keys.len())
        {
            if !variable(text(&f["type"])) {
                continue;
            }
            for a in array(&agg["functions"]) {
                if a["name"] == f["name"] && matches!(text(&a["function"]), "min" | "max") {
                    out[i] = expression_bound(&a["arguments"][0], &children[0]);
                }
            }
        }
    }
    out
}
fn payload(fields: &[Value], bounds: &[Option<u64>]) -> Value {
    Value::Array(
        fields
            .iter()
            .zip(bounds)
            .map(|(f, b)| json!({"type":f["type"],"nullable":f["nullable"],"value_byte_bound":b}))
            .collect(),
    )
}
fn unbounded(fields: &[Value], bounds: &[Option<u64>]) -> Vec<String> {
    fields
        .iter()
        .zip(bounds)
        .filter(|(f, b)| variable(text(&f["type"])) && b.is_none())
        .map(|(f, _)| format!("{}:{}", text(&f["name"]), text(&f["type"])))
        .collect()
}
fn aggregates(agg: &Value) -> Value {
    let keys = array(&agg["keys"]);
    let mut funcs: Vec<_> = array(&agg["functions"]).iter().enumerate().map(|(i,a)| {
        let args: Vec<_> = array(&a["arguments"]).iter().map(|arg| {
            let role = if text(&arg["expression"]) == "1" { "literal 1".to_owned() }
                else if let Some(k) = keys.iter().position(|k| k["expression"] == arg["expression"]) {
                    format!("key {k}")
                } else { "other input/expression".to_owned() };
            json!({"type":arg["type"],"nullable":arg["nullable"],"role":role})
        }).collect();
        json!({"function":a["function"],"distinct":a["distinct"],"arguments":args,"filter":agg["filters"][i]})
    }).collect();
    funcs.sort_by_key(Value::to_string);
    json!({"mode":agg["mode"],"keys":keys.iter().map(typed).collect::<Vec<_>>(),"aggregates":funcs})
}
fn annotate(node: &Value, bounds: &Bounds) -> Value {
    let op = text(&node["operator"]);
    let path = text(&node["path"]);
    let fields = array(&node["output_fields"]);
    let widths = &bounds[path];
    let inputs = array(&node["input_fields"]);
    let mut group = "C";
    let mut unknown = unbounded(fields, widths);
    let mut shape =
        json!({"operator":op,"partitions":node["partitions"],"payload":payload(fields,widths)});
    let (retained, spill, reference) = match op {
        "SchemaOnlyScan" => (false, "not applicable: execution disabled", "SCAN"),
        "ProjectionExec" => (false, "no own spill path", "PROJECTION"),
        "GlobalLimitExec" => (false, "no own spill path", "LIMIT"),
        "CooperativeExec" => (false, "no own spill path", "COOP"),
        "AggregateExec" => {
            let agg = &node["aggregate"];
            let keys = array(&agg["keys"]);
            assert!(
                !text(&node["display"]).contains("lim=["),
                "unaudited limited aggregate"
            );
            assert!(
                !text(&node["display"]).contains("ordering_mode="),
                "unaudited ordered aggregate"
            );
            shape = json!({"operator":op,"partitions":node["partitions"],"aggregate":aggregates(agg),
                "key_value_bounds":&widths[..keys.len()],"temporary_files":"enabled"});
            unknown.clear();
            for (i, key) in keys.iter().enumerate() {
                if variable(text(&key["type"])) && widths[i].is_none() {
                    unknown.push(format!("key bytes for {}", text(&key["expression"])));
                }
            }
            let child = &bounds[&format!("{path}.0")];
            for a in array(&agg["functions"]) {
                assert!(
                    matches!(
                        text(&a["function"]),
                        "count" | "sum" | "avg" | "min" | "max"
                    ),
                    "unaudited accumulator"
                );
                if a["distinct"] == true {
                    unknown.push(format!("distinct values per group in {}", text(&a["name"])));
                }
                if matches!(text(&a["function"]), "min" | "max") {
                    for arg in array(&a["arguments"]) {
                        if variable(text(&arg["type"])) && expression_bound(arg, child).is_none() {
                            unknown
                                .push(format!("retained extremum bytes in {}", text(&a["name"])));
                        }
                    }
                }
            }
            if keys.is_empty() {
                (
                    true,
                    "no own disk spill; reservation error propagates",
                    "GLOBAL_AGG",
                )
            } else {
                group = "B";
                match text(&agg["mode"]) {
                    "Partial" => (
                        true,
                        "early emit, not disk spill in this partial stream",
                        "PARTIAL_AGG",
                    ),
                    "Final" | "FinalPartitioned" => (
                        true,
                        "disk spill capability; temporary files enabled",
                        "FINAL_AGG",
                    ),
                    "Single" | "SinglePartitioned" => (
                        true,
                        "disk spill capability; temporary files enabled",
                        "SINGLE_AGG",
                    ),
                    _ => panic!("unaudited aggregate mode"),
                }
            }
        }
        "FilterExec" => (
            true,
            "no own spill path; coalesces filtered/projected batches",
            "FILTER",
        ),
        "HashJoinExec" => {
            let build = &bounds[&format!("{path}.0")];
            unknown = unbounded(array(&inputs[0]), build);
            let join_type = text(&node["display"])
                .split("join_type=")
                .nth(1)
                .expect("join type")
                .split(',')
                .next()
                .unwrap();
            shape = json!({"operator":op,"partitions":node["partitions"],"mode":node["join"]["mode"],
                "join_type":join_type,"build_payload":payload(array(&inputs[0]),build),
                "keys":array(&node["join"]["keys"]).iter().map(|k| json!([k["left_type"],k["right_type"]])).collect::<Vec<_>>()});
            (
                true,
                "no disk spill in audited build path; reservation error propagates",
                "JOIN",
            )
        }
        "SortExec" | "SortExec(TopK)" | "SortPreservingMergeExec" => {
            shape["sort"] = json!({"fetch":node["sort"]["fetch"],"keys":array(&node["sort"]["keys"]).iter().map(|k| {
                json!({"type":k["type"],"nullable":k["nullable"],"direction":if text(&k["expression"]).contains(" DESC") {"DESC"} else {"ASC"},
                    "nulls":if text(&k["expression"]).contains("NULLS LAST") {"LAST"} else {"FIRST"}})
            }).collect::<Vec<_>>()});
            match op {
                "SortExec" => (
                    true,
                    "external sorter can spill; temporary files enabled",
                    "SORT",
                ),
                "SortExec(TopK)" => (
                    true,
                    "no disk spill in TopK; reservation error propagates",
                    "TOPK",
                ),
                _ => (
                    true,
                    "no own disk spill; buffered merge inputs may come from spilling children",
                    "MERGE",
                ),
            }
        }
        "RepartitionExec" => {
            // Retain the expression identity: payload types alone do not say
            // which columns are hashed. No partition-key equivalence is assumed.
            shape["partition_expressions"] = node["partitioning"].clone();
            shape["partitioning"] = Value::String(
                if text(&node["partitioning"]).starts_with("Hash") {
                    "Hash"
                } else {
                    "RoundRobin"
                }
                .into(),
            );
            (
                true,
                "queued batches can spill on reservation refusal",
                "REPARTITION",
            )
        }
        "CoalescePartitionsExec" => (true, "buffered channel; no own disk spill", "COALESCE"),
        "ScalarSubqueryExec" => {
            unknown.clear();
            let values: Vec<_> = inputs
                .iter()
                .enumerate()
                .skip(1)
                .map(|(i, fs)| {
                    let b = &bounds[&format!("{path}.{i}")];
                    unknown.extend(unbounded(array(fs), b));
                    payload(array(fs), b)
                })
                .collect();
            shape =
                json!({"operator":op,"partitions":node["partitions"],"retained_scalars":values});
            (
                true,
                "no own disk spill; stores scalar subquery results",
                "SCALAR",
            )
        }
        _ => panic!("unaudited operator {op}"),
    };
    if !retained {
        group = "A";
        unknown.clear();
    } else if !unknown.is_empty() {
        group = "D";
    }
    let reason = match group {
        "A" => {
            "excluded from retained-state subset; current batches/temporaries remain outside map"
                .to_owned()
        }
        "B" => {
            "hash-aggregate shape/mode/partition and enabled-spill profile lacks a matching sheet"
                .to_owned()
        }
        "C" => "retained operator class has no datasheet".to_owned(),
        "D" => format!("no pre-run bound on {}", unknown.join("; ")),
        _ => unreachable!(),
    };
    json!({"path":path,"operator":op,"partitions":node["partitions"],"retained":retained,"group":group,
        "reason":reason,"unknown":unknown,"spill":spill,"source_ref":reference,
        "output_value_byte_bounds":widths,"candidate_shape":shape})
}
fn bump(counts: &mut Counts, w: &str, setting: &str, shape: String, unit: &str) {
    let x = counts.entry((w.into(), setting.into(), shape)).or_default();
    x.0 += 1;
    x.1.insert(unit.into());
}
fn cell(s: &str) -> String {
    s.replace('|', "\\|").replace('\n', " ")
}
fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() != 2 {
        return Err("usage: coverage-report REPOSITORY_ROOT (saved plans only)".into());
    }
    let root = Path::new(&args[1]);
    let dir = root.join("docs/coverage-map-plans");
    let mut files: Vec<_> = fs::read_dir(&dir)?
        .map(|e| e.map(|e| e.path()))
        .collect::<Result<_, _>>()?;
    files.retain(|p| {
        p.extension().is_some_and(|e| e == "json")
            && p.file_stem().unwrap().to_str().unwrap().contains("-q")
    });
    files.sort();
    if files.len() != 65 {
        return Err(format!("expected65 query files, found{}", files.len()).into());
    }
    let mut units = Vec::new();
    let mut operators = Counts::new();
    let mut combinations = Counts::new();
    let mut candidates: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for file in files {
        let q: Value = serde_json::from_slice(&fs::read(&file)?)?;
        if q["source_commit"] != "500744d5c25499055e3b2ca46b022bc425989203"
            || q["datafusion"] != "55.2.0"
        {
            return Err("unexpected provenance".into());
        }
        if array(&q["plans"]).len() != 2 {
            return Err("missing setting".into());
        }
        let workload = text(&q["workload"]);
        let stem = file.file_stem().unwrap().to_str().unwrap();
        for plan in array(&q["plans"]) {
            let setting = text(&plan["setting"]);
            let id = format!("{stem}/{setting}");
            let mut annotations = Vec::new();
            let mut blockers = BTreeSet::new();
            let mut worst = "A";
            let mut reasons = Vec::new();
            let mut has_repartition = false;
            for (statement, st) in array(&plan["statements"]).iter().enumerate() {
                let Some(nodes) = st.get("operators") else {
                    assert!(st.get("setup").is_some());
                    continue;
                };
                let mut bounds = Bounds::new();
                for n in array(nodes).iter().rev() {
                    bounds.insert(text(&n["path"]).into(), output_bounds(n, &bounds));
                }
                for n in array(nodes) {
                    let op = text(&n["operator"]);
                    has_repartition |= op == "RepartitionExec";
                    bump(&mut operators, workload, setting, op.into(), &id);
                    if let Some(agg) = n.get("aggregate") {
                        bump(
                            &mut combinations,
                            workload,
                            setting,
                            aggregates(agg).to_string(),
                            &id,
                        );
                    }
                    let mut a = annotate(n, &bounds);
                    let input_partitions: Vec<_> = (0..array(&n["input_fields"]).len())
                        .map(|i| {
                            let path = format!("{}.{i}", text(&n["path"]));
                            array(nodes)
                                .iter()
                                .find(|child| child["path"] == path)
                                .expect("child plan node")["partitions"]
                                .clone()
                        })
                        .collect();
                    a["input_partitions"] = json!(input_partitions);
                    a["candidate_shape"]["input_partitions"] = json!(input_partitions);
                    a["statement"] = json!(statement);
                    let group = text(&a["group"]);
                    if group > worst {
                        worst = match group {
                            "B" => "B",
                            "C" => "C",
                            "D" => "D",
                            _ => unreachable!(),
                        };
                        reasons.clear();
                    }
                    if group == worst {
                        reasons.push(format!(
                            "{} {}: {}",
                            op,
                            a["candidate_shape"],
                            text(&a["reason"])
                        ));
                    }
                    if a["retained"] == true {
                        let shape = a["candidate_shape"].to_string();
                        blockers.insert(shape.clone());
                        candidates.entry(shape).or_default().insert(id.clone());
                    }
                    annotations.push(a);
                }
            }
            reasons.sort();
            let reason = if worst == "A" {
                "no retained-state operator".into()
            } else {
                reasons[0].clone()
            };
            units.push(json!({"id":id,"file":file.file_name().unwrap().to_str().unwrap(),"workload":workload,
                "setting":setting,"target_partitions":plan["target_partitions"],"group":worst,"reason":reason,
                "has_repartition":has_repartition,"blockers":blockers,"operators":annotations}));
        }
    }
    assert_eq!(units.len(), 130);
    let ids: BTreeMap<_, _> = candidates
        .keys()
        .enumerate()
        .map(|(i, k)| (k.clone(), format!("S{:03}", i + 1)))
        .collect();
    let mut ranked = Vec::new();
    for (shape, affected) in candidates {
        let gains: Vec<_> = units
            .iter()
            .filter(|u| {
                u["group"] != "D"
                    && array(&u["blockers"]).len() == 1
                    && text(&u["blockers"][0]) == shape
            })
            .map(|u| text(&u["id"]).to_owned())
            .collect();
        let needs: Vec<_> = units
            .iter()
            .filter(|u| affected.contains(text(&u["id"])))
            .map(|u| {
                let other: Vec<_> = array(&u["blockers"])
                    .iter()
                    .map(text)
                    .filter(|s| *s != shape)
                    .map(|s| ids[s].clone())
                    .collect();
                let unknown: BTreeSet<_> = array(&u["operators"])
                    .iter()
                    .flat_map(|a| array(&a["unknown"]).iter().map(|s| text(s).to_owned()))
                    .collect();
                json!({"query":u["id"],"other_sheets":other,"remaining_bounds":unknown})
            })
            .collect();
        ranked.push(json!({"id":ids[&shape],"shape":serde_json::from_str::<Value>(&shape)?,"immediate_gain":gains.len(),
            "gained_queries":gains,"affected_queries":affected,"other_requirements":needs}));
    }
    ranked.sort_by(|a, b| {
        b["immediate_gain"]
            .as_u64()
            .cmp(&a["immediate_gain"].as_u64())
            .then_with(|| {
                array(&b["affected_queries"])
                    .len()
                    .cmp(&array(&a["affected_queries"]).len())
            })
            .then_with(|| text(&a["id"]).cmp(text(&b["id"])))
    });
    for u in &mut units {
        u["blockers"] = json!(
            array(&u["blockers"])
                .iter()
                .map(|s| ids[text(s)].clone())
                .collect::<Vec<_>>()
        );
        for a in u["operators"].as_array_mut().unwrap() {
            if a["retained"] == true {
                a["candidate_id"] = json!(ids[&a["candidate_shape"].to_string()]);
            }
        }
    }
    let count_rows = |counts: &Counts| -> Vec<Value> {
        counts.iter().map(|((w,s,k),(n,qs))|
        json!({"workload":w,"setting":s,"shape":k,"occurrences":n,"query_count":qs.len(),"queries":qs})).collect()
    };
    fs::write(
        dir.join("coverage-index.json"),
        serde_json::to_string_pretty(&json!({"units":units,"candidates":ranked,
        "operator_counts":count_rows(&operators),"aggregate_counts":count_rows(&combinations)}))?,
    )?;
    let mut md = String::from(
        "<!-- generated coverage tables -->\n\n## Coverage counts\n\nQuery counts, not node counts. Default target partitions = 12.\n\n| Workload | Setting | A | B | C | D | Total |\n|---|---|---:|---:|---:|---:|---:|\n",
    );
    for w in ["clickbench", "derived-from-tpch"] {
        for s in ["one", "default"] {
            let counts: Vec<_> = ["A", "B", "C", "D"]
                .iter()
                .map(|g| {
                    units
                        .iter()
                        .filter(|u| u["workload"] == w && u["setting"] == s && u["group"] == *g)
                        .count()
                })
                .collect();
            md += &format!(
                "| {w} | {s} | {} | {} | {} | {} | {} |\n",
                counts[0],
                counts[1],
                counts[2],
                counts[3],
                counts.iter().sum::<usize>()
            );
        }
    }
    md += "\n## Per-query decisions\n\nOne reason is selected lexically within the worst group. Full typed shapes and all blockers are in [coverage-index.json](coverage-map-plans/coverage-index.json).\n\n| Query | Setting | Group | Repartition | Main reason |\n|---|---|---|---|---|\n";
    for u in &units {
        let reason = text(&u["reason"]);
        let short = reason.split_once(": ").map_or(reason, |(_, r)| r);
        let mainop = reason.split(' ').next().unwrap();
        md += &format!(
            "| [{}](coverage-map-plans/{}) | {} | {} | {} | {}: {} |\n",
            text(&u["id"]).split('/').next().unwrap(),
            text(&u["file"]),
            text(&u["setting"]),
            text(&u["group"]),
            u["has_repartition"],
            mainop,
            cell(short)
        );
    }
    md += "\n## Operator occurrences\n\nEvery physical node is counted, including subqueries. Queries count each operator at most once per query/setting.\n\n| Workload | Setting | Operator | Nodes | Queries |\n|---|---|---|---:|---:|\n";
    for ((w, s, k), (n, qs)) in &operators {
        md += &format!("| {w} | {s} | {k} | {n} | {} |\n", qs.len());
    }
    md += "\n## Candidate datasheets, ordered by immediate coverage gain\n\nEach candidate is one exact typed shape, mode and partition setting. Immediate gain means the candidate alone moves the whole query to A under the frozen rules. Affected units are query/setting pairs; they are not added coverage. A width bound is an additional requirement, not supplied by inventing a datasheet. Full shapes, individual query lists and every remaining sheet/bound are in [candidate details](coverage-map-plans/candidates.md) and coverage-index.json.\n\n| Rank | Candidate | Operator | Partitions | Immediate gain | Affected query/settings |\n|---:|---|---|---:|---:|---:|\n";
    let mut detail = String::from(
        "# Candidate details\n\nGenerated from saved plans under the frozen rules. Counts are query/setting units. Shape payloads include types and value-width bounds, not measured allocations. A bound of 0 denotes fixed-width, null means unknown. Original expressions remain in each plan.\n",
    );
    for (i, c) in ranked.iter().enumerate() {
        let id = text(&c["id"]);
        md += &format!(
            "| {} | [{}](coverage-map-plans/candidates.md#{}) | {} | {} | {} | {} |\n",
            i + 1,
            id,
            id.to_lowercase(),
            text(&c["shape"]["operator"]),
            c["shape"]["partitions"],
            c["immediate_gain"],
            array(&c["affected_queries"]).len()
        );
        detail += &format!(
            "\n## {id}\n\n```json\n{}\n```\n\nImmediate gain: {}.\n\n| Query/setting | Other sheets still needed | Other bounds still needed |\n|---|---|---|\n",
            serde_json::to_string_pretty(&c["shape"])?,
            c["immediate_gain"]
        );
        for n in array(&c["other_requirements"]) {
            detail += &format!(
                "| {} | {} | {} |\n",
                text(&n["query"]),
                array(&n["other_sheets"])
                    .iter()
                    .map(text)
                    .collect::<Vec<_>>()
                    .join(", "),
                cell(
                    &array(&n["remaining_bounds"])
                        .iter()
                        .map(text)
                        .collect::<Vec<_>>()
                        .join("; ")
                )
            );
        }
    }
    fs::write(dir.join("candidates.md"), detail)?;
    md += "\n## Key-type and aggregate combinations\n\nCounts retain physical mode. Aggregate order is canonicalized; duplicates, DISTINCT, filters, typed arguments, nullability and key-argument relationships remain distinct. Original SQL arguments are recorded separately from partial-state fields.\n\n| Workload | Setting | Typed combination | Nodes | Queries |\n|---|---|---|---:|---:|\n";
    for ((w, s, k), (n, qs)) in &combinations {
        md += &format!("| {w} | {s} | `{}` | {n} | {} |\n", cell(k), qs.len());
    }
    let report = root.join("docs/coverage-map.md");
    let old = fs::read_to_string(&report)?;
    let prefix = old
        .split("<!-- generated coverage tables -->")
        .next()
        .unwrap();
    fs::write(report, format!("{}\n{}", prefix.trim_end(), md))?;
    println!(
        "Classified {} saved plan units; {} candidate shapes. No query execution.",
        units.len(),
        ranked.len()
    );
    Ok(())
}
