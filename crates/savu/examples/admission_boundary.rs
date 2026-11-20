//! Reproduce DataFusion's allocation-before-reservation boundary.
//! Both modes require a dedicated 512 MiB cgroup with swap disabled. `large`
//! currently OOM-kills this process; `bounded` returns a controlled refusal.
//! See docs/pressure-audit.md. This is not a production configuration recipe.
#[path = "support/gap.rs"]
mod gap;

use datafusion::{
    arrow::{
        array::Int64Array,
        datatypes::{DataType, Field, Schema},
        record_batch::RecordBatch,
    },
    datasource::MemTable,
    execution::runtime_env::RuntimeEnvBuilder,
    prelude::{SessionConfig, SessionContext},
};
use datafusion_execution::memory_pool::{
    GreedyMemoryPool, MemoryConsumer, MemoryLimit, MemoryPool, MemoryReservation,
};
use savu::{PressureError, PressureGuard, PressurePool, admit};
use std::{
    convert::Infallible,
    error::Error,
    fmt,
    process::ExitCode,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

const ROWS: usize = 16_000_000;

#[global_allocator]
static ALLOCATOR: savu::CountingAllocator = savu::CountingAllocator::new(std::alloc::System);

#[derive(Debug)]
struct ObservedPool {
    inner: Arc<dyn MemoryPool>,
    calls: AtomicUsize,
}
impl fmt::Display for ObservedPool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.inner.fmt(f)
    }
}
impl MemoryPool for ObservedPool {
    fn name(&self) -> &str {
        "audit"
    }
    fn register(&self, c: &MemoryConsumer) {
        self.inner.register(c);
    }
    fn unregister(&self, c: &MemoryConsumer) {
        self.inner.unregister(c);
    }
    fn grow(&self, r: &MemoryReservation, n: usize) {
        eprintln!(
            "infallible-growth consumer={} bytes={n}",
            r.consumer().name()
        );
        self.inner.grow(r, n);
    }
    fn shrink(&self, r: &MemoryReservation, n: usize) {
        self.inner.shrink(r, n);
    }
    fn try_grow(&self, r: &MemoryReservation, n: usize) -> datafusion::common::Result<()> {
        let call = self.calls.fetch_add(1, Ordering::SeqCst);
        if call < 8 {
            eprintln!(
                "try-grow call={call} consumer={} bytes={n}",
                r.consumer().name()
            );
        }
        self.inner.try_grow(r, n)
    }
    fn reserved(&self) -> usize {
        self.inner.reserved()
    }
    fn memory_limit(&self) -> MemoryLimit {
        self.inner.memory_limit()
    }
}

fn batch_configuration(batches: &[RecordBatch], execution_batch_rows: usize) -> serde_json::Value {
    serde_json::json!({
        "kind": "batch_configuration",
        "rows": batches.iter().map(RecordBatch::num_rows).sum::<usize>(),
        "input_batches": batches.len(),
        "largest_input_batch_rows": batches.iter().map(RecordBatch::num_rows).max(),
        // This fixture is one non-null Int64 column. Slices share its full buffer.
        "largest_input_batch_value_bytes": batches.iter().map(|b| b.num_rows() * 8).max(),
        "largest_input_batch_backing_buffer_bytes": batches.iter()
            .map(|b| b.column(0).get_buffer_memory_size()).max(),
        "execution_batch_rows": execution_batch_rows,
    })
}

fn run(rows: usize, batch_rows: usize, execution_batch_rows: usize) -> Result<(), Box<dyn Error>> {
    let guard = PressureGuard::new(32 << 20, Duration::from_millis(250))?;
    // Fail closed before allocating the fixture. Do not run the destructive
    // control in a shared service cgroup or against an unspecified limit.
    guard.status()?;
    let leaf = savu::cgroup::read()?.cgroup;
    let read = |name: &str| {
        let path = leaf.join(name);
        std::fs::read_to_string(&path).map_err(|error| savu::cgroup::KernelUnavailable::Read {
            path,
            error: error.to_string(),
        })
    };
    if read("memory.max")?.trim() != "536870912" || read("memory.swap.max")?.trim() != "0" {
        return Err("probe requires its own 512 MiB cgroup with zero swap".into());
    }
    let members: Vec<u32> = read("cgroup.procs")?
        .lines()
        .map(str::parse)
        .collect::<Result<_, _>>()?;
    if members != [std::process::id()] {
        return Err("probe requires a dedicated single-process cgroup".into());
    }
    let observed = Arc::new(ObservedPool {
        inner: Arc::new(PressurePool::new(
            Arc::new(GreedyMemoryPool::new(448 << 20)),
            guard.clone(),
        )),
        calls: AtomicUsize::new(0),
    });
    let pool: Arc<dyn MemoryPool> = observed.clone();
    let schema = Arc::new(Schema::new(vec![Field::new("key", DataType::Int64, false)]));
    let input = admit(&pool, "audit-input", rows * 8 + (1 << 20), || {
        let values: Vec<i64> = (0..rows as i64).collect();
        Ok::<_, Infallible>(
            RecordBatch::try_new(
                Arc::clone(&schema),
                vec![Arc::new(Int64Array::from(values))],
            )
            .unwrap(),
        )
    })?;
    let batches: Vec<_> = (0..rows)
        .step_by(batch_rows)
        .map(|offset| input.get().slice(offset, batch_rows.min(rows - offset)))
        .collect();
    eprintln!("{}", batch_configuration(&batches, execution_batch_rows));
    let runtime = RuntimeEnvBuilder::new()
        .with_memory_pool(Arc::clone(&pool))
        .build_arc()?;
    let ctx = SessionContext::new_with_config_rt(
        SessionConfig::new()
            .with_target_partitions(1)
            .with_batch_size(execution_batch_rows),
        runtime,
    );
    ctx.register_table("input", Arc::new(MemTable::try_new(schema, vec![batches])?))?;
    let status = guard.status()?;
    eprintln!(
        "before-query rows={rows} batch_rows={batch_rows} kernel={} pending={} available={}",
        status.observation.current, status.pending, status.available
    );
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let sampler = if std::env::var_os("SAVU_SAMPLE_MEMORY").is_some() {
        let sampled_pool = pool.clone();
        Some(gap::Sampler::start(
            move || sampled_pool.reserved(),
            leaf.join("memory.current"),
            || {
                savu::allocator_view()
                    .map(|view| gap::Allocated {
                        bytes: view.in_use,
                        error_bound: Some(view.unsettled_bound()),
                    })
                    .ok_or_else(|| "counting allocator unavailable".into())
            },
        )?)
    } else {
        None
    };
    let result = rt.block_on(async {
        let frame = ctx
            .sql("SELECT key, COUNT(*) AS n FROM input GROUP BY key")
            .await?;
        let plan = frame.create_physical_plan().await?;
        eprintln!(
            "{}",
            datafusion::physical_plan::displayable(plan.as_ref()).indent(true)
        );
        datafusion::physical_plan::collect(plan, ctx.task_ctx()).await
    });
    if let Some(sampler) = sampler {
        sampler.finish()?;
    }
    eprintln!(
        "after-query growth_calls={} logical_reserved={}",
        observed.calls.load(Ordering::SeqCst),
        pool.reserved()
    );
    match result {
        Ok(batches) => {
            let actual_rows: usize = batches.iter().map(RecordBatch::num_rows).sum();
            if actual_rows != rows {
                return Err("incorrect result row count".into());
            }
            eprintln!("completed rows={rows}");
            Ok(())
        }
        Err(error) => Err(error.into()),
    }
    // input remains alive while the context and any query results use its buffer.
}
pub(crate) fn main() -> ExitCode {
    let result = (|| {
        let rows =
            std::env::var("SAVU_PROBE_ROWS").map_or(Ok(ROWS), |value| value.parse::<usize>())?;
        if !(1..=ROWS).contains(&rows) {
            return Err("SAVU_PROBE_ROWS must be between 1 and 16000000".into());
        }
        let (batch_rows, execution_batch_rows) = match std::env::args().nth(1).as_deref() {
            Some("large") => (rows, rows),
            Some("bounded") => (8192, 8192),
            Some("batch") => {
                let size = std::env::args()
                    .nth(2)
                    .ok_or("expected batch ROWS")?
                    .parse::<usize>()?;
                if !(1..=rows).contains(&size) {
                    return Err("batch rows must be between 1 and input rows".into());
                }
                (size, rows)
            }
            _ => return Err("expected large, bounded, or batch ROWS".into()),
        };
        run(rows, batch_rows, execution_batch_rows)
    })();
    match result {
        Ok(()) => {
            println!(
                "{}",
                serde_json::json!({"kind":"query_result", "outcome":"correct"})
            );
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("audit outcome: {error}");
            let mut cause = Some(error.as_ref());
            while let Some(error) = cause {
                if error.is::<gap::Unavailable>()
                    || error
                        .downcast_ref::<savu::cgroup::KernelUnavailable>()
                        .is_some()
                    || matches!(
                        error.downcast_ref::<PressureError>(),
                        Some(
                            PressureError::Unavailable(_)
                                | PressureError::StaleObservation { .. }
                                | PressureError::FutureObservation
                        )
                    )
                {
                    println!(
                        "{}",
                        serde_json::json!({"kind":"query_result", "outcome":"telemetry_unavailable"})
                    );
                    return ExitCode::from(4);
                }
                if matches!(
                    error.downcast_ref::<PressureError>(),
                    Some(PressureError::InsufficientHeadroom { .. })
                ) {
                    println!(
                        "{}",
                        serde_json::json!({"kind":"query_result", "outcome":"physical_refusal"})
                    );
                    return ExitCode::from(2);
                }
                cause = error.source();
            }
            println!(
                "{}",
                serde_json::json!({"kind":"query_result", "outcome":"unexpected_error"})
            );
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn sliced_batches_report_visible_and_retained_bytes_separately() {
        use super::*;
        let schema = Arc::new(Schema::new(vec![Field::new("key", DataType::Int64, false)]));
        let input =
            RecordBatch::try_new(schema, vec![Arc::new(Int64Array::from_iter_values(0..16))])
                .unwrap();
        let batches: Vec<_> = (0..16)
            .step_by(4)
            .map(|offset| input.slice(offset, 4))
            .collect();
        let report = batch_configuration(&batches, 16);
        assert_eq!(report["rows"], 16);
        assert_eq!(report["input_batches"], 4);
        assert_eq!(report["largest_input_batch_rows"], 4);
        assert_eq!(report["largest_input_batch_value_bytes"], 32);
        assert_eq!(report["largest_input_batch_backing_buffer_bytes"], 128);
        assert_eq!(report["execution_batch_rows"], 16);
        let values: Vec<_> = batches
            .iter()
            .flat_map(|b| {
                b.column(0)
                    .as_any()
                    .downcast_ref::<Int64Array>()
                    .unwrap()
                    .values()
                    .iter()
                    .copied()
            })
            .collect();
        assert_eq!(values, (0..16).collect::<Vec<_>>());
    }

    #[test]
    #[ignore = "known failure: expected cgroup OOM-kill, needs its own 512 MiB zero-swap cgroup"]
    fn known_failure_large_batch_ooms_before_query_reservation() {
        use super::*;
        // This is an unmet acceptance requirement, not #[should_panic]. A
        // signal, telemetry error or arbitrary query error is not a safety pass.
        let error = run(ROWS, ROWS, ROWS).expect_err("oversized fixture must be refused");
        let mut cause = Some(error.as_ref());
        while let Some(error) = cause {
            if matches!(
                error.downcast_ref::<PressureError>(),
                Some(PressureError::InsufficientHeadroom { .. })
            ) {
                return;
            }
            cause = error.source();
        }
        panic!("expected controlled physical-pressure refusal, got {error}");
    }
}
