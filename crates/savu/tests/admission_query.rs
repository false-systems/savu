//! Real SQL and an application buffer compete for the same finite pool.

use std::collections::TryReserveError;
use std::convert::Infallible;
use std::error::Error;
use std::sync::Arc;

use datafusion::arrow::array::Int64Array;
use datafusion::arrow::datatypes::{DataType, Field, Schema};
use datafusion::arrow::record_batch::RecordBatch;
use datafusion::common::DataFusionError;
use datafusion::datasource::MemTable;
use datafusion::execution::runtime_env::RuntimeEnvBuilder;
use datafusion::prelude::{SessionConfig, SessionContext};
use datafusion_execution::memory_pool::{GreedyMemoryPool, MemoryPool};
use savu::{AdmissionError, admit};

const BUDGET: usize = 32 << 20;
const ROWS: usize = 100_000;
const GROUPS: usize = 25_000;
const SQL: &str = "SELECT key, SUM(value) AS total FROM input GROUP BY key";

#[cfg(all(feature = "linux", target_os = "linux"))]
struct KernelProbe(std::path::PathBuf);

#[cfg(all(feature = "linux", target_os = "linux"))]
impl KernelProbe {
    fn new() -> Self {
        let probe = Self(savu::cgroup::read().expect("real cgroup view").cgroup);
        let limit = std::fs::read_to_string(probe.0.join("memory.max")).unwrap();
        let swap = std::fs::read_to_string(probe.0.join("memory.swap.max")).unwrap();
        // The isolated Linux experiment supplies this extra assertion. Normal
        // cargo test does not require the host to configure a particular limit.
        if let Ok(expected) = std::env::var("SAVU_TEST_MEMORY_MAX") {
            assert_eq!(limit.trim(), expected);
            assert_eq!(swap.trim(), "0");
        }
        println!(
            "cgroup={} memory.max={} memory.swap.max={}",
            probe.0.display(),
            limit.trim(),
            swap.trim()
        );
        probe
    }

    fn sample(&self, phase: &str) -> u64 {
        let view = savu::cgroup::read().expect("real cgroup view");
        assert_eq!(view.cgroup, self.0);
        let peak = std::fs::read_to_string(self.0.join("memory.peak")).unwrap();
        let events = std::fs::read_to_string(self.0.join("memory.events")).unwrap();
        let oom_kills: u64 = events
            .lines()
            .find_map(|line| {
                let (key, value) = line.split_once(' ')?;
                (key == "oom_kill").then(|| value.parse().expect("numeric oom_kill"))
            })
            .expect("oom_kill counter present");
        println!(
            "{phase}: kernel={} kernel_peak={} oom_kill={oom_kills}",
            view.current,
            peak.trim()
        );
        oom_kills
    }
}

fn context(pool: Arc<dyn MemoryPool>) -> SessionContext {
    let runtime = RuntimeEnvBuilder::new()
        .with_memory_pool(pool)
        .build_arc()
        .unwrap();
    let ctx =
        SessionContext::new_with_config_rt(SessionConfig::new().with_target_partitions(1), runtime);
    let schema = Arc::new(Schema::new(vec![
        Field::new("key", DataType::Int64, false),
        Field::new("value", DataType::Int64, false),
    ]));
    // Input is deliberately a small, fixed unmanaged baseline. This test is
    // not a claim that MemTable or every DataFusion allocation uses its pool.
    let batch = RecordBatch::try_new(
        Arc::clone(&schema),
        vec![
            Arc::new(Int64Array::from_iter_values(
                (0..ROWS).map(|i| (i % GROUPS) as i64),
            )),
            Arc::new(Int64Array::from(vec![1i64; ROWS])),
        ],
    )
    .unwrap();
    ctx.register_table(
        "input",
        Arc::new(MemTable::try_new(schema, vec![vec![batch]]).unwrap()),
    )
    .unwrap();
    ctx
}

fn assert_results(batches: &[RecordBatch]) {
    let mut seen = vec![false; GROUPS];
    for batch in batches {
        let keys = batch
            .column(0)
            .as_any()
            .downcast_ref::<Int64Array>()
            .unwrap();
        let sums = batch
            .column(1)
            .as_any()
            .downcast_ref::<Int64Array>()
            .unwrap();
        for (key, sum) in keys.values().iter().zip(sums.values()) {
            let key = usize::try_from(*key).unwrap();
            assert!(key < GROUPS);
            assert!(!seen[key], "duplicate group {key}");
            seen[key] = true;
            assert_eq!(*sum, (ROWS / GROUPS) as i64);
        }
    }
    assert!(
        seen.into_iter().all(|present| present),
        "missing query groups"
    );
}

fn is_resource_exhaustion(mut error: &(dyn Error + 'static)) -> bool {
    loop {
        if matches!(
            error.downcast_ref::<DataFusionError>(),
            Some(DataFusionError::ResourcesExhausted(_))
        ) {
            return true;
        }
        match error.source() {
            Some(source) => error = source,
            None => return false,
        }
    }
}

#[test]
fn sql_is_refused_while_application_owns_budget_and_recovers_after_release() {
    #[cfg(all(feature = "linux", target_os = "linux"))]
    let kernel = KernelProbe::new();
    #[cfg(all(feature = "linux", target_os = "linux"))]
    let initial_oom_kills = kernel.sample("baseline");
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let pool: Arc<dyn MemoryPool> = Arc::new(GreedyMemoryPool::new(BUDGET));
    let ctx = context(Arc::clone(&pool));
    rt.block_on(async {
        let result = ctx.sql(SQL).await.unwrap().collect().await.unwrap();
        assert_results(&result);
        drop(result);
        assert_eq!(pool.reserved(), 0);

        let buffer = admit(&pool, "application-buffer", BUDGET, || {
            let mut bytes = Vec::new();
            bytes.try_reserve_exact(BUDGET)?;
            bytes.resize(BUDGET, 0xA5u8);
            Ok::<_, TryReserveError>(bytes)
        })
        .unwrap();
        assert_eq!(buffer.get().len(), BUDGET);
        assert!(buffer.get().iter().all(|byte| *byte == 0xA5));
        assert_eq!(pool.reserved(), BUDGET);
        #[cfg(all(feature = "linux", target_os = "linux"))]
        assert_eq!(kernel.sample("application-buffer-live"), initial_oom_kills);
        assert!(matches!(
            admit(&pool, "oversized", 1, || -> Result<(), Infallible> {
                panic!("refused application allocation ran")
            }),
            Err(AdmissionError::Reservation(_))
        ));

        let error = ctx.sql(SQL).await.unwrap().collect().await.unwrap_err();
        assert!(
            is_resource_exhaustion(&error),
            "wrong query failure: {error}"
        );
        assert_eq!(
            pool.reserved(),
            BUDGET,
            "failed query leaked or stole a grant"
        );
        println!("SQL refused with application holding {BUDGET} bytes: {error}");

        drop(buffer);
        assert_eq!(pool.reserved(), 0);
        let result = ctx.sql(SQL).await.unwrap().collect().await.unwrap();
        assert_results(&result);
        drop(result);
        assert_eq!(pool.reserved(), 0);
        println!("SQL recovered: {ROWS} rows, {GROUPS} groups, all sums verified, pool=0");
        #[cfg(all(feature = "linux", target_os = "linux"))]
        assert_eq!(kernel.sample("recovered"), initial_oom_kills);
    });
}
