//! Isolated diagnostic of the real host query/store/response path.
//! No server deployment, production data, or source changes to the live checkout.
#[path = "../../examples/support/gap.rs"]
mod gap;

use ahti_protocol::{
    AhtiRecord, AhtiRecordEnvelope, AuthenticatedSubject, EvidenceLevel, LineagePolicy, Namespace,
    OccurrenceRecord, ProducerId, RecordId, RecordKind, RedactionState, RetentionClass, SchemaId,
    SchemaVersion,
};
use ahti_query::{QueryConfig, QueryEngine, V1QueryInputs};
use ahti_store::{RecordStore, Wal};
use chrono::Utc;
use serde_json::json;
use std::{
    error::Error,
    path::PathBuf,
    sync::{Arc, Mutex},
};
use ulid::Ulid;

#[global_allocator]
static ALLOCATOR: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;

fn occurrence(value: usize, width: usize) -> AhtiRecord {
    OccurrenceRecord {
        envelope: AhtiRecordEnvelope {
            source_slot: None,
            record_id: RecordId::new(Ulid::generate()),
            record_kind: RecordKind::Occurrence,
            namespace: Namespace::new("sample"),
            producer_id: ProducerId::new("synthetic-probe"),
            authenticated_subject: AuthenticatedSubject::new("urn:principal:sample"),
            schema_id: SchemaId::new("sample.test"),
            schema_version: SchemaVersion::new("1"),
            logical_key: None,
            revision_id: None,
            supersedes: None,
            revision_status: None,
            tags: vec![],
            revision_reason: None,
            payload_fingerprint: None,
            evidence_level: EvidenceLevel::Declared,
            evidence_refs: vec![],
            lineage_refs: vec![],
            observed_at: None,
            valid_from: None,
            valid_to: None,
            ingested_at: Utc::now(),
            retention_class: RetentionClass::Long,
            expires_at: None,
            legal_hold: false,
            redaction_state: RedactionState::Available,
            lineage_policy: LineagePolicy::SurviveRedactedInputs,
        },
        payload: json!({"value": value, "padding": "x".repeat(width)}),
    }
    .into()
}

fn main() {
    if let Err(error) = run() {
        eprintln!("measurement failed: {error}");
        std::process::exit(if error.is::<gap::Unavailable>() { 4 } else { 1 });
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args().collect();
    let rows: usize = args.get(1).ok_or("missing rows")?.parse()?;
    let width: usize = args.get(2).ok_or("missing width")?.parse()?;
    let shape = args.get(3).ok_or("missing shape")?;
    if ![10_000, 50_000, 200_000].contains(&rows) || ![32, 512].contains(&width) {
        return Err("unsupported diagnostic scale".into());
    }
    let (sql, expected_rows) = match shape.as_str() {
        "count" => ("SELECT count(*) AS n FROM occurrence", 1),
        "distinct_payload" => ("SELECT COUNT(DISTINCT payload) AS n FROM occurrence", 1),
        "ordered_projection" => (
            "SELECT record_id, partition_position, payload, redaction_state FROM occurrence ORDER BY record_id",
            rows,
        ),
        _ => return Err("unsupported query shape".into()),
    };
    let membership = std::fs::read_to_string("/proc/self/cgroup")?;
    let relative = membership
        .lines()
        .find_map(|s| s.strip_prefix("0::"))
        .ok_or("cgroup v2 required")?;
    let leaf = PathBuf::from("/sys/fs/cgroup").join(relative.trim_start_matches('/'));
    if std::fs::read_to_string(leaf.join("memory.max"))?.trim() != "1073741824"
        || std::fs::read_to_string(leaf.join("memory.swap.max"))?.trim() != "0"
        || std::fs::read_to_string(leaf.join("cgroup.procs"))?.trim()
            != std::process::id().to_string()
    {
        return Err("requires a dedicated 1 GiB zero-swap cgroup".into());
    }
    let dir = tempfile::tempdir()?;
    let wal = Arc::new(Mutex::new(Wal::open(&dir.path().join("probe.wal"), 0)?));
    let store = Arc::new(RecordStore::new(wal));
    for start in (0..rows).step_by(1000) {
        let records: Vec<_> = (start..(start + 1000).min(rows))
            .map(|i| occurrence(i, width))
            .collect();
        store.append_records(&records)?;
    }
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .enable_all()
        .build()?;
    rt.block_on(async {
        let engine = QueryEngine::with_config(
            V1QueryInputs { record_store: Some(store), schema_registry: None },
            QueryConfig { max_memory_bytes: 256 << 20, max_result_rows: rows + 1,
                timeout_secs: 60, ..Default::default() },
        ).await?;
        let frame = engine.sql_to_dataframe("SELECT 1").await?;
        let pool = frame.task_ctx().memory_pool().clone();
        drop(frame);
        let plan = engine.sql_to_dataframe(sql).await?.create_physical_plan().await?;
        let mut nodes = vec![(0, plan)];
        let mut shape_nodes = Vec::new();
        while let Some((depth, node)) = nodes.pop() {
            shape_nodes.push(json!({"depth":depth, "operator":node.name()}));
            nodes.extend(node.children().iter().rev().map(|child| (depth + 1, Arc::clone(child))));
        }
        println!("{}", json!({"kind":"query_metadata", "shape":shape, "input_rows":rows,
            "payload_padding_bytes":width, "pool_limit":256 << 20, "cgroup_limit":1_u64 << 30,
            "allocator":"jemalloc stats.allocated", "sample_interval_ms":5,
            "physical_plan":shape_nodes,
            "coverage":"hot store + query + response encoding; no transports or mixed load"}));
        let sampler = gap::Sampler::start(move || pool.reserved(), leaf.join("memory.current"), || {
            tikv_jemalloc_ctl::epoch::advance().map_err(|e| e.to_string())?;
            let bytes = tikv_jemalloc_ctl::stats::allocated::read().map_err(|e| e.to_string())?;
            Ok(gap::Allocated { bytes: bytes.try_into().map_err(|_| "allocator count overflow")?,
                error_bound: None })
        })?;
        let result = match engine.sql(sql).await {
            Ok(result) => {
                let actual_rows: usize = result.iter().map(|batch| batch.num_rows()).sum();
                if actual_rows != expected_rows || (expected_rows == 1 &&
                    result[0].column(0).as_any().downcast_ref::<arrow::array::Int64Array>()
                        .ok_or("expected count column")?.value(0) != rows as i64) {
                    return Err("incorrect query result".into());
                }
                result.into_json_response()
            }
            Err(error) => Err(error),
        };
        sampler.finish()?;
        match result {
            Ok(response) => {
                println!("{}", json!({"kind":"query_result", "outcome":"correct", "rows":expected_rows,
                    "encoded_response_bytes": response.as_ref().len()}));
                Ok(())
            }
            Err(error) => {
                println!("{}", json!({"kind":"query_result", "outcome":"query_error", "error":error.to_string()}));
                Err(error.into())
            }
        }
    })
}
