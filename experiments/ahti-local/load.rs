//! Synthetic authenticated gRPC traffic for an isolated local Ahti.
use ahti_ingest::proto::{self, ahti_append_client::AhtiAppendClient};
use ahti_protocol::{
    AuthenticatedSubject, Namespace, NamespaceDefinition, ProducerId, RecordId, RecordKind,
    SchemaDefinition, SchemaId, SchemaVersion,
};
use anyhow::ensure;
use chrono::Utc;
use serde_json::json;
use tonic::Request;
use ulid::Ulid;

fn request<T>(body: T, token: &str) -> anyhow::Result<Request<T>> {
    let mut request = Request::new(body);
    request
        .metadata_mut()
        .insert("authorization", format!("Bearer {token}").parse()?);
    Ok(request)
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> anyhow::Result<()> {
    let mut args = std::env::args().skip(1);
    let port: u16 = args.next().unwrap().parse()?;
    let first: u64 = args.next().unwrap().parse()?;
    let count: u64 = args.next().unwrap().parse()?;
    let mut client = AhtiAppendClient::connect(format!("http://127.0.0.1:{port}")).await?;
    if first == 0 {
        let admin = std::env::var("SAVU_ADMIN")?;
        let subject = AuthenticatedSubject::new("urn:principal:ahti.schema-admin");
        let defs = [
            NamespaceDefinition::new(
                Namespace::new("example"),
                ProducerId::new("example"),
                "Local memory fixture",
            )
            .to_definition_record(
                RecordId::new(Ulid::from(1_u128)),
                Utc::now(),
                subject.clone(),
            )?,
            SchemaDefinition::new(
                SchemaId::new("example.occurrence"),
                SchemaVersion::new("1"),
                RecordKind::Occurrence,
                Namespace::new("example"),
                json!({"type":"object","required":["message","value"],
                    "properties":{"message":{"type":"string"},"value":{"type":"integer"}}}),
            )
            .to_definition_record(
                RecordId::new(Ulid::from(2_u128)),
                Utc::now(),
                subject,
            )?,
        ];
        for def in defs {
            let r = client
                .append_definitions(request(
                    proto::AppendDefinitionsRequest {
                        records: vec![def.into()],
                        options: None,
                    },
                    &admin,
                )?)
                .await?
                .into_inner();
            ensure!(r.accepted.len() == 1, "definition rejected");
        }
    }
    let writer = std::env::var("SAVU_WRITER")?;
    let padding = "s".repeat(256);
    for start in (first..first + count).step_by(512) {
        let end = (start + 512).min(first + count);
        let mut records = Vec::new();
        for n in start..end {
            records.push(proto::OccurrenceRecord {
                envelope: Some(proto::AhtiRecordEnvelope {
                    record_id: Ulid::from(1000 + u128::from(n)).to_string(),
                    record_kind: proto::RecordKind::Occurrence as i32,
                    namespace: "example".into(),
                    producer_id: "example".into(),
                    authenticated_subject: "example".into(),
                    schema_id: "example.occurrence".into(),
                    schema_version: "1".into(),
                    evidence_level: proto::EvidenceLevel::Declared as i32,
                    ingested_at: Some(std::time::UNIX_EPOCH.into()),
                    retention_class: proto::RetentionClass::Permanent as i32,
                    redaction_state: proto::RedactionState::Available as i32,
                    lineage_policy: proto::LineagePolicy::SurviveRedactedInputs as i32,
                    ..Default::default()
                }),
                payload: serde_json::to_vec(&json!({"message":padding,"value":n}))?,
            });
        }
        let r = client
            .append_occurrences(request(
                proto::AppendOccurrencesRequest {
                    records,
                    options: None,
                },
                &writer,
            )?)
            .await?
            .into_inner();
        ensure!(
            r.accepted.len() as u64 == end - start,
            "incomplete synthetic batch"
        );
    }
    println!("{count}");
    Ok(())
}
