mod pool;
mod store;

use std::error::Error;
use std::fs::{File, OpenOptions, read_to_string};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use datafusion::arrow::array::{Array, Int64Array, StringArray};
use datafusion::arrow::record_batch::RecordBatch;
use datafusion::common::ScalarValue;
use datafusion::execution::memory_pool::{GreedyMemoryPool, MemoryPool};
use datafusion::execution::object_store::ObjectStoreUrl;
use datafusion::execution::runtime_env::RuntimeEnvBuilder;
use datafusion::parquet::arrow::{ArrowWriter, arrow_reader::ParquetRecordBatchReaderBuilder};
use datafusion::physical_plan::{collect, displayable};
use datafusion::prelude::{ParquetReadOptions, SessionConfig, SessionContext};
use pool::ObservedPool;
use savu::{CountingAllocator, PressureGuard, PressurePool};
use serde_json::{Value, json};
use store::ObservedLocalStore;

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator::new(std::alloc::System);

type Fallible<T> = Result<T, Box<dyn Error>>;
const SQL: &str = "SELECT COUNT(*) FROM hits";
const VIEW: &str = "CREATE VIEW hits AS SELECT * EXCEPT (\"EventDate\"), \
    CAST(CAST(\"EventDate\" AS INTEGER) AS DATE) AS \"EventDate\" FROM hits_raw";
const FULL_BYTES: u64 = 14_779_976_446;
const MEMORY_MAX: usize = 512 << 20;
const ALLOWANCE: u64 = 64 << 20;
const BATCH_ROWS: usize = 8192;
const TINY_ROW_GROUPS: [usize; 2] = [13, 19];

fn emit(record: &Value) {
    println!("{record}");
}

fn runtime() -> std::io::Result<tokio::runtime::Runtime> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
}

fn settings() -> SessionConfig {
    let mut config = SessionConfig::new()
        .with_target_partitions(1)
        .with_batch_size(BATCH_ROWS)
        .with_collect_statistics(false);
    config.options_mut().execution.parquet.binary_as_string = true;
    config
}

async fn register(ctx: &SessionContext, file: &Path) -> Fallible<()> {
    ctx.register_parquet(
        "hits_raw",
        file.to_str().ok_or("Parquet path is not UTF-8")?,
        ParquetReadOptions::default(),
    )
    .await?;
    ctx.sql(VIEW).await?;
    Ok(())
}

fn is_case_s(plan: &str) -> bool {
    let nodes: Vec<_> = plan.lines().map(str::trim).collect();
    matches!(
        nodes.as_slice(),
        [projection, aggregate, source]
            if *projection == "ProjectionExec: expr=[count(Int64(1))@0 as count(*)]"
                && *aggregate == "AggregateExec: mode=Single, gby=[], aggr=[count(Int64(1))]"
                && source.starts_with("DataSourceExec:")
                && source.contains("file_groups={1 group:")
                && source.contains("file_type=parquet")
                && !source.contains("projection=")
    )
}

async fn check_explain(file: &Path) -> Fallible<()> {
    let context = SessionContext::new_with_config(settings());
    register(&context, file).await?;
    let explain = context
        .sql(&format!("EXPLAIN {SQL}"))
        .await?
        .collect()
        .await?;
    for batch in explain {
        let kind = batch
            .column(0)
            .as_any()
            .downcast_ref::<StringArray>()
            .ok_or("EXPLAIN type")?;
        let plan = batch
            .column(1)
            .as_any()
            .downcast_ref::<StringArray>()
            .ok_or("EXPLAIN plan")?;
        for index in 0..kind.len() {
            if kind.value(index) == "physical_plan" {
                let plan = plan.value(index);
                emit(&json!({"kind": "explain", "physical_plan": plan}));
                return if is_case_s(plan) {
                    Ok(())
                } else {
                    Err("EXPLAIN differs from case S".into())
                };
            }
        }
    }
    Err("missing physical plan in EXPLAIN".into())
}

fn file_geometry(path: &Path) -> Fallible<()> {
    let source = ParquetRecordBatchReaderBuilder::try_new(File::open(path)?)?;
    let metadata = source.metadata();
    let groups = metadata.row_groups();
    let rows = groups
        .iter()
        .map(|group| group.num_rows())
        .collect::<Vec<_>>();
    emit(&json!({
        "rows": metadata.file_metadata().num_rows(),
        "group_rows": rows,
        "columns": metadata.file_metadata().schema_descr().num_columns(),
    }));
    Ok(())
}

fn make_tiny(full: &Path, tiny: &Path) -> Fallible<()> {
    let full = ParquetRecordBatchReaderBuilder::try_new(File::open(full)?)?;
    let schema = Arc::clone(full.schema());
    let file = OpenOptions::new().write(true).create_new(true).open(tiny)?;
    let mut writer = ArrowWriter::try_new(file, Arc::clone(&schema), None)?;
    for size in TINY_ROW_GROUPS {
        let fields = schema
            .fields()
            .iter()
            .map(|field| ScalarValue::new_default(field.data_type())?.to_array_of_size(size))
            .collect::<Result<Vec<_>, _>>()?;
        writer.write(&RecordBatch::try_new(Arc::clone(&schema), fields)?)?;
        writer.flush()?;
    }
    writer.close()?;
    let written = ParquetRecordBatchReaderBuilder::try_new(File::open(tiny)?)?;
    if written.schema().fields() != schema.fields() {
        return Err("tiny Parquet fields differ from the full file".into());
    }
    Ok(())
}

fn sample(cgroup: &Path, phase: &str) -> Fallible<()> {
    let allocator = savu::allocator_view().ok_or("allocator counter unavailable")?;
    let current = read_to_string(cgroup.join("memory.current"))?
        .trim()
        .parse::<u64>()?;
    let stat = savu::cgroup::parse_memory_stat(&read_to_string(cgroup.join("memory.stat"))?);
    emit(&json!({
        "kind": "memory_observation",
        "phase": phase,
        "allocator_bytes": allocator.in_use,
        "allocator_error_bound": allocator.unsettled_bound(),
        "memory_current": current,
        "file_bytes": stat.file,
        "shmem_bytes": stat.shmem,
    }));
    Ok(())
}

struct Sampler {
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<bool>>,
}

impl Sampler {
    fn start(cgroup: PathBuf) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let done = Arc::clone(&stop);
        let worker = thread::spawn(move || {
            while !done.load(Ordering::Acquire) {
                if let Err(error) = sample(&cgroup, "periodic") {
                    eprintln!("memory observation: {error}");
                    return false;
                }
                thread::park_timeout(Duration::from_millis(5));
            }
            true
        });
        Self {
            stop,
            worker: Some(worker),
        }
    }

    fn finish(&mut self) -> bool {
        self.stop.store(true, Ordering::Release);
        self.worker.take().is_none_or(|worker| {
            worker.thread().unpark();
            worker.join().unwrap_or(false)
        })
    }
}

impl Drop for Sampler {
    fn drop(&mut self) {
        self.finish();
    }
}

fn leaf(limit: usize) -> Fallible<PathBuf> {
    let leaf = savu::cgroup::read()?.cgroup;
    for (name, expected) in [
        ("memory.max", limit.to_string()),
        ("memory.swap.max", "0".to_owned()),
        ("cgroup.procs", std::process::id().to_string()),
    ] {
        if read_to_string(leaf.join(name))?.trim() != expected {
            return Err(format!("invalid leaf setting {name}").into());
        }
    }
    Ok(leaf)
}

fn guard_status(guard: &PressureGuard) -> Fallible<()> {
    let status = guard.status()?;
    if status.available == 0 || status.pending != 0 {
        return Err("pressure guard has no free allowance or has outstanding promises".into());
    }
    emit(&json!({
        "kind": "guard_preflight",
        "effective_limit": status.observation.limit,
        "observed_charge": status.observation.current,
        "allowance": status.allowance,
        "available": status.available,
    }));
    Ok(())
}

fn check_result(result: &Vec<RecordBatch>, expected: i64) -> Fallible<()> {
    let [batch] = result.as_slice() else {
        return Err("expected one result batch".into());
    };
    let [column] = batch.columns() else {
        return Err("expected one result column".into());
    };
    let value = column
        .as_any()
        .downcast_ref::<Int64Array>()
        .ok_or("expected Int64")?;
    if batch.num_rows() != 1 || value.nulls().is_some() || value.value(0) != expected {
        return Err("result differs from the frozen row-count oracle".into());
    }
    let backing = value.values().inner();
    emit(&json!({
        "kind": "result",
        "rows": batch.num_rows(),
        "value": value.value(0),
        "value_bytes": backing.len(),
        "capacity": backing.capacity(),
        "identity": format!("{:p}", backing.as_ptr()),
        "collector_capacity": result.capacity(),
    }));
    Ok(())
}

async fn execute(
    file: &Path,
    expected: i64,
    pool: Arc<ObservedPool>,
    guard: Option<&PressureGuard>,
    cgroup: Option<&Path>,
) -> Fallible<()> {
    let runtime = RuntimeEnvBuilder::new()
        .with_memory_pool(pool.clone())
        .build_arc()?;
    let store = Arc::new(ObservedLocalStore::default());
    runtime.register_object_store(ObjectStoreUrl::local_filesystem().as_ref(), store.clone());
    let context = SessionContext::new_with_config_rt(settings(), runtime);
    if let Some(leaf) = cgroup {
        sample(leaf, "before_registration")?;
    }
    register(&context, file).await?;
    if let Some(leaf) = cgroup {
        sample(leaf, "registered")?;
    }
    let plan = context.sql(SQL).await?.create_physical_plan().await?;
    let printed = displayable(plan.as_ref()).indent(false).to_string();
    let children = plan.children();
    let scan = children
        .first()
        .and_then(|aggregate| aggregate.children().first().copied());
    if !is_case_s(&printed)
        || !scan.is_some_and(|s| s.schema().fields().is_empty())
        || plan.properties().output_partitioning().partition_count() != 1
    {
        return Err(format!("case S plan changed:\n{printed}").into());
    }
    emit(&json!({"kind": "plan", "physical_plan": printed}));
    if let Some(guard) = guard {
        guard_status(guard)?;
    }
    if let Some(leaf) = cgroup {
        sample(leaf, "planned")?;
    }
    let result = collect(Arc::clone(&plan), context.task_ctx()).await?;
    check_result(&result, expected)?;
    if let Some(leaf) = cgroup {
        sample(leaf, "result_held")?;
    }
    drop(result);
    drop(plan);
    drop(context);
    emit(&pool.reading());
    emit(&store.reading());
    if let Some(leaf) = cgroup {
        sample(leaf, "context_dropped")?;
    }
    Ok(())
}

fn run(file: &Path, expected: i64, measured: bool) -> Fallible<()> {
    let cgroup = measured.then(|| leaf(MEMORY_MAX)).transpose()?;
    let base_pool = Arc::new(GreedyMemoryPool::new(MEMORY_MAX - ALLOWANCE as usize));
    let guard = measured
        .then(|| PressureGuard::new(ALLOWANCE, Duration::from_millis(250)))
        .transpose()?;
    let inner: Arc<dyn MemoryPool> = if let Some(guard) = &guard {
        guard_status(guard)?;
        Arc::new(PressurePool::new(base_pool, guard.clone()))
    } else {
        base_pool
    };
    let pool = Arc::new(ObservedPool::new(inner));
    let runtime = runtime()?;
    let mut sampler = cgroup.clone().map(Sampler::start);
    let result = runtime.block_on(execute(
        file,
        expected,
        pool,
        guard.as_ref(),
        cgroup.as_deref(),
    ));
    drop(runtime);
    if sampler.as_mut().is_some_and(|sampler| !sampler.finish()) {
        return Err("periodic sampler failed".into());
    }
    result?;
    if let Some(cgroup) = &cgroup {
        sample(cgroup, "runtime_dropped")?;
        emit(
            &json!({"kind": "memory_events", "events": read_to_string(cgroup.join("memory.events.local"))?}),
        );
    }
    Ok(())
}

fn main() -> Fallible<()> {
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    match arguments.as_slice() {
        [operation, limit] if operation == "capacity" => {
            let limit = limit.parse::<usize>()?;
            if !matches!(limit, 536870912 | 4294967296) {
                return Err("unapproved capacity probe limit".into());
            }
            leaf(limit)?;
            guard_status(&PressureGuard::new(ALLOWANCE, Duration::from_millis(250))?)
        }
        [operation, file] if operation == "geometry" && std::fs::metadata(file)?.len() == FULL_BYTES => {
            file_geometry(Path::new(file))
        }
        [operation, file]
            if operation == "explain" && std::fs::metadata(file)?.len() == FULL_BYTES =>
        {
            runtime()?.block_on(check_explain(Path::new(file)))
        }
        [operation, full, file]
            if operation == "make-tiny" && std::fs::metadata(full)?.len() == FULL_BYTES =>
        {
            make_tiny(Path::new(full), Path::new(file))
        }
        [operation, file] if operation == "tiny" && std::fs::metadata(file)?.len() < (1 << 20) => {
            run(
                Path::new(file),
                TINY_ROW_GROUPS.iter().sum::<usize>() as i64,
                false,
            )
        }
        [operation, file, oracle]
            if operation == "measure" && std::fs::metadata(file)?.len() == FULL_BYTES =>
        {
            run(Path::new(file), oracle.parse()?, true)
        }
        _ => Err(
            "expected geometry FULL, explain FULL, make-tiny FULL NEW_FILE, tiny FILE or measure FULL ORACLE"
                .into(),
        ),
    }
}
