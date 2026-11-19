//! A reproducible single-process mission: query, refuse, release, recover.
//! Run in a dedicated 512 MiB cgroup; see docs/flight-control.md.

use std::collections::TryReserveError;
use std::error::Error;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use datafusion::arrow::array::Int64Array;
use datafusion::arrow::datatypes::{DataType, Field, Schema};
use datafusion::arrow::record_batch::RecordBatch;
use datafusion::common::DataFusionError;
use datafusion::datasource::MemTable;
use datafusion::execution::runtime_env::RuntimeEnvBuilder;
use datafusion::prelude::{SessionConfig, SessionContext};
use datafusion_execution::memory_pool::{GreedyMemoryPool, MemoryPool};
use savu::{AdmissionError, PressureError, PressureGuard, PressurePool, admit};
use serde_json::json;

// Fixture policy, not recommended universal production settings.
const BUDGET: usize = 128 << 20;
const ALLOWANCE: u64 = 32 << 20;
const ROWS: usize = 4096;
const GROUPS: usize = 64;
const SQL: &str = "SELECT key, COUNT(*) AS n FROM input GROUP BY key ORDER BY key";

fn report(
    phase: &str,
    guard: &PressureGuard,
    pool: &Arc<dyn MemoryPool>,
) -> Result<(), PressureError> {
    let status = guard.status()?;
    println!(
        "{}",
        json!({
            "phase": phase,
            "limiting_cgroup": status.observation.cgroup,
            "current_bytes": status.observation.current,
            "limit_bytes": status.observation.limit,
            "observation_age_us": status.age.as_micros().to_string(),
            "pending_bytes": status.pending.to_string(),
            "allowance_bytes": status.allowance,
            "available_bytes": status.available,
            "logical_reserved_bytes": pool.reserved(),
            "advisory": true,
        })
    );
    Ok(())
}

fn context(pool: Arc<dyn MemoryPool>) -> Result<SessionContext, Box<dyn Error>> {
    let runtime = RuntimeEnvBuilder::new()
        .with_memory_pool(pool)
        .build_arc()?;
    let context =
        SessionContext::new_with_config_rt(SessionConfig::new().with_target_partitions(1), runtime);
    // Small unmanaged fixture input; accounted for by the explicit allowance.
    let schema = Arc::new(Schema::new(vec![Field::new("key", DataType::Int64, false)]));
    let batch = RecordBatch::try_new(
        Arc::clone(&schema),
        vec![Arc::new(Int64Array::from_iter_values(
            (0..ROWS).map(|i| (i % GROUPS) as i64),
        ))],
    )?;
    context.register_table(
        "input",
        Arc::new(MemTable::try_new(schema, vec![vec![batch]])?),
    )?;
    Ok(context)
}

async fn query(context: &SessionContext) -> Result<(), Box<dyn Error>> {
    let batches = context.sql(SQL).await?.collect().await?;
    let mut seen = 0;
    for batch in batches {
        let keys = batch
            .column(0)
            .as_any()
            .downcast_ref::<Int64Array>()
            .ok_or("unexpected key type")?;
        let counts = batch
            .column(1)
            .as_any()
            .downcast_ref::<Int64Array>()
            .ok_or("unexpected count type")?;
        for (key, count) in keys.values().iter().zip(counts.values()) {
            if *key != seen as i64 || *count != (ROWS / GROUPS) as i64 {
                return Err("incorrect aggregate result".into());
            }
            seen += 1;
        }
    }
    if seen != GROUPS {
        return Err("missing aggregate groups".into());
    }
    Ok(())
}

fn run() -> Result<(), Box<dyn Error>> {
    eprintln!("SAVU / FLIGHT CONTROL — query · refuse · recover");
    let guard = PressureGuard::new(ALLOWANCE, Duration::from_millis(250))?;
    let pool: Arc<dyn MemoryPool> = Arc::new(PressurePool::new(
        Arc::new(GreedyMemoryPool::new(BUDGET)),
        guard.clone(),
    ));
    report("preflight", &guard, &pool)?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let context = context(Arc::clone(&pool))?;
    runtime.block_on(query(&context))?;

    // A report is advisory. Exercise the actual guard, without allocating pages.
    // This request cannot fit any representable cgroup limit plus the allowance.
    match guard.try_reserve(u64::MAX) {
        Err(PressureError::InsufficientHeadroom { .. }) => {}
        Err(error) => return Err(error.into()),
        Ok(_) => return Err("oversized physical promise was granted".into()),
    }
    let cache = admit(&pool, "mission-cache", BUDGET, || {
        let mut bytes = Vec::new();
        bytes.try_reserve_exact(BUDGET)?;
        bytes.resize(BUDGET, 1u8); // Materialize every page before reporting.
        Ok::<_, TryReserveError>(bytes)
    })?;
    report("cache-loaded", &guard, &pool)?;
    let mut called = false;
    let refusal = admit(&pool, "over-capacity", 1, || {
        called = true;
        Ok::<_, std::convert::Infallible>(())
    });
    if called || !matches!(refusal, Err(AdmissionError::Reservation(_))) {
        return Err("refused constructor ran or had the wrong outcome".into());
    }
    let error = runtime
        .block_on(query(&context))
        .expect_err("full logical pool must refuse SQL");
    // This fixture has physical room: require the logical-pool refusal, not an
    // unrelated query error or an unavailable kernel reading.
    let mut source: &(dyn Error + 'static) = error.as_ref();
    loop {
        if matches!(
            source.downcast_ref::<DataFusionError>(),
            Some(DataFusionError::ResourcesExhausted(_))
        ) {
            break;
        }
        source = source
            .source()
            .ok_or("SQL did not report logical exhaustion")?;
    }
    println!(
        "{}",
        json!({"phase": "refused", "constructor_called": called,
        "physical_oversize_refused": true, "sql_logical_refused": true})
    );
    drop(cache); // Drop the value before releasing its logical and physical promise.
    runtime.block_on(query(&context))?;
    if pool.reserved() != 0 || guard.pending()? != 0 {
        return Err("ownership did not settle after recovery".into());
    }
    report("recovered", &guard, &pool)?;
    println!(
        "{}",
        json!({"phase": "complete", "verified_queries": 2,
        "groups_per_query": GROUPS, "rows_per_query": ROWS})
    );
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("flight control stopped: {error}");
            let mut source: Option<&(dyn Error + 'static)> = Some(error.as_ref());
            while let Some(error) = source {
                if matches!(
                    error.downcast_ref::<PressureError>(),
                    Some(
                        PressureError::Unavailable(_)
                            | PressureError::StaleObservation { .. }
                            | PressureError::FutureObservation
                    )
                ) {
                    return ExitCode::from(4);
                }
                source = error.source();
            }
            ExitCode::FAILURE
        }
    }
}
