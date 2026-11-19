//! Reproduce DataFusion's allocation-before-reservation boundary.
//! Both modes require a dedicated 512 MiB cgroup with swap disabled. `large`
//! currently OOM-kills this process; `bounded` returns a controlled refusal.
//! See docs/pressure-audit.md. This is not a production configuration recipe.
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

fn run() -> Result<(), Box<dyn Error>> {
    let batch_rows = match std::env::args().nth(1).as_deref() {
        Some("large") => ROWS,
        Some("bounded") => 8192,
        _ => return Err("expected large or bounded".into()),
    };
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
    let input = admit(&pool, "audit-input", ROWS * 8 + (1 << 20), || {
        let values: Vec<i64> = (0..ROWS as i64).collect();
        Ok::<_, Infallible>(
            RecordBatch::try_new(
                Arc::clone(&schema),
                vec![Arc::new(Int64Array::from(values))],
            )
            .unwrap(),
        )
    })?;
    let batches: Vec<_> = (0..ROWS)
        .step_by(batch_rows)
        .map(|offset| input.get().slice(offset, batch_rows.min(ROWS - offset)))
        .collect();
    let runtime = RuntimeEnvBuilder::new()
        .with_memory_pool(Arc::clone(&pool))
        .build_arc()?;
    let ctx = SessionContext::new_with_config_rt(
        SessionConfig::new()
            .with_target_partitions(1)
            .with_batch_size(batch_rows),
        runtime,
    );
    ctx.register_table("input", Arc::new(MemTable::try_new(schema, vec![batches])?))?;
    let status = guard.status()?;
    eprintln!(
        "before-query rows={ROWS} batch_rows={batch_rows} kernel={} pending={} available={}",
        status.observation.current, status.pending, status.available
    );
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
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
    eprintln!(
        "after-query growth_calls={} logical_reserved={}",
        observed.calls.load(Ordering::SeqCst),
        pool.reserved()
    );
    match result {
        Ok(batches) => {
            let rows: usize = batches.iter().map(RecordBatch::num_rows).sum();
            if rows != ROWS {
                return Err("incorrect result row count".into());
            }
            eprintln!("completed rows={rows}");
            Ok(())
        }
        Err(error) => Err(error.into()),
    }
    // input remains alive while the context and any query results use its buffer.
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("audit outcome: {error}");
            let mut cause = Some(error.as_ref());
            while let Some(error) = cause {
                if error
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
                    return ExitCode::from(4);
                }
                if matches!(
                    error.downcast_ref::<PressureError>(),
                    Some(PressureError::InsufficientHeadroom { .. })
                ) {
                    return ExitCode::from(2);
                }
                cause = error.source();
            }
            ExitCode::FAILURE
        }
    }
}
