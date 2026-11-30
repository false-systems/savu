//! One-partition in-memory fixture. Never executes any public workload query.
#![forbid(unsafe_code)]
#[path = "support/boundary_round2_case.rs"]
mod fixture;
#[path = "support/gap.rs"]
mod gap;
#[path = "support/pool_effect_readings.rs"]
mod pool_effect_readings;

use datafusion::{
    arrow::{
        array::{Array, Int64Array},
        datatypes::{DataType, Field, Schema, SchemaRef},
        record_batch::RecordBatch,
    },
    execution::{
        TaskContext,
        disk_manager::{DiskManagerBuilder, DiskManagerMode},
        runtime_env::RuntimeEnvBuilder,
    },
    functions_aggregate::count::count_udaf,
    logical_expr::Operator,
    physical_expr::{
        aggregate::AggregateExprBuilder,
        expressions::{binary, col, lit},
    },
    physical_plan::{
        ExecutionPlan, ExecutionPlanProperties, SendableRecordBatchStream,
        aggregates::{AggregateExec, AggregateMode, PhysicalGroupBy},
        displayable,
        filter::FilterExecBuilder,
        stream::RecordBatchStreamAdapter,
        streaming::{PartitionStream, StreamingTableExec},
    },
    prelude::{SessionConfig, SessionContext},
};
use datafusion_execution::memory_pool::{
    GreedyMemoryPool, MemoryConsumer, MemoryLimit, MemoryPool, MemoryReservation,
};
use fixture::{Case, PADDING};
use pool_effect_readings::{PoolEffectPool, PoolEffectReadings};
use savu::{PressureGuard, PressurePool};
use serde_json::json;
use std::{
    collections::BTreeMap,
    error::Error,
    fmt,
    sync::{Arc, Mutex},
    time::Duration,
};

#[global_allocator]
static ALLOCATOR: savu::CountingAllocator = savu::CountingAllocator::new(std::alloc::System);
type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Debug)]
struct Input {
    schema: SchemaRef,
    batches: Vec<RecordBatch>,
}
impl PartitionStream for Input {
    fn schema(&self) -> &SchemaRef {
        &self.schema
    }
    fn execute(&self, _: Arc<TaskContext>) -> SendableRecordBatchStream {
        Box::pin(RecordBatchStreamAdapter::new(
            self.schema.clone(),
            futures::stream::iter(self.batches.clone().into_iter().map(Ok)),
        ))
    }
}

type Events = Arc<Mutex<Vec<(&'static str, String, usize)>>>;

#[derive(Debug)]
struct TinyPool {
    inner: GreedyMemoryPool,
    events: Events,
}
impl fmt::Display for TinyPool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.inner.fmt(f)
    }
}
impl TinyPool {
    fn record(&self, op: &'static str, c: &MemoryConsumer, n: usize) {
        self.events.lock().unwrap().push((op, c.name().into(), n));
    }
}
impl MemoryPool for TinyPool {
    fn name(&self) -> &str {
        "round-2-tiny"
    }
    fn register(&self, c: &MemoryConsumer) {
        self.inner.register(c);
        self.record("Register", c, 0);
    }
    fn unregister(&self, c: &MemoryConsumer) {
        self.inner.unregister(c);
        self.record("Unregister", c, 0);
    }
    fn grow(&self, r: &MemoryReservation, n: usize) {
        self.inner.grow(r, n);
        self.record("Grow", r.consumer(), n);
    }
    fn try_grow(&self, r: &MemoryReservation, n: usize) -> datafusion_common::Result<()> {
        let result = self.inner.try_grow(r, n);
        self.record(
            if result.is_ok() { "TryGrow" } else { "Refused" },
            r.consumer(),
            n,
        );
        result
    }
    fn shrink(&self, r: &MemoryReservation, n: usize) {
        self.inner.shrink(r, n);
        self.record("Shrink", r.consumer(), n);
    }
    fn reserved(&self) -> usize {
        self.inner.reserved()
    }
    fn memory_limit(&self) -> MemoryLimit {
        self.inner.memory_limit()
    }
}

fn input(case: Case) -> Result<Input> {
    let schema = Arc::new(Schema::new(vec![Field::new("k", DataType::Int64, false)]));
    let mut batches = Vec::with_capacity(case.m);
    let common = (case.name == "t4")
        .then(|| Int64Array::from((0..case.n * case.m).map(|i| i as i64).collect::<Vec<_>>()));
    for i in 0..case.m {
        let array = match &common {
            Some(array) => array.slice(i * case.n, case.n),
            None => Int64Array::from(
                (i * case.n..(i + 1) * case.n)
                    .map(|v| v as i64)
                    .collect::<Vec<_>>(),
            ),
        };
        batches.push(RecordBatch::try_new(schema.clone(), vec![Arc::new(array)])?);
    }
    Ok(Input { schema, batches })
}

fn backing(batch: &RecordBatch) -> Result<(usize, usize, usize)> {
    let a = batch
        .column(0)
        .as_any()
        .downcast_ref::<Int64Array>()
        .ok_or("non-Int64 array")?;
    let b = a.values().inner();
    Ok((b.data_ptr().as_ptr() as usize, b.capacity(), b.ptr_offset()))
}

fn plan(case: Case, input: Input) -> Result<Arc<dyn ExecutionPlan>> {
    let schema = input.schema.clone();
    let projection = (case.name == "t1").then(Vec::new);
    let mut plan: Arc<dyn ExecutionPlan> = Arc::new(StreamingTableExec::try_new(
        schema.clone(),
        vec![Arc::new(input)],
        projection.as_ref(),
        [],
        false,
        None,
    )?);
    if case.name != "t1" {
        let key = col("k", &schema)?;
        let predicate = if case.name == "t2-sparse" {
            let rem = binary(key, Operator::Modulo, lit(1024i64), &schema)?;
            binary(rem, Operator::Eq, lit(0i64), &schema)?
        } else {
            binary(key, Operator::GtEq, lit(0i64), &schema)?
        };
        let mut builder = FilterExecBuilder::new(predicate, plan).with_batch_size(case.t);
        if case.count() {
            builder = builder.apply_projection(Some(vec![]))?;
        }
        plan = Arc::new(builder.build()?);
    }
    if case.count() {
        let schema = plan.schema();
        let count = AggregateExprBuilder::new(count_udaf(), vec![lit(1i64)])
            .schema(schema.clone())
            .alias("count")
            .build()?;
        plan = Arc::new(AggregateExec::try_new(
            AggregateMode::Single,
            PhysicalGroupBy::new_single(vec![]),
            vec![Arc::new(count)],
            vec![None],
            plan,
            schema,
        )?);
    }
    Ok(plan)
}

fn check_plan(case: Case, plan: &dyn ExecutionPlan) -> Result<()> {
    let mut expected = Vec::new();
    if case.count() {
        expected.push("AggregateExec");
    }
    if case.name != "t1" {
        expected.push("FilterExec");
    }
    expected.push("StreamingTableExec");
    let mut next = Some(plan);
    for name in expected {
        let node = next.take().ok_or("missing plan node")?;
        if node.name() != name || node.output_partitioning().partition_count() != 1 {
            return Err("intended plan or partition not obtained".into());
        }
        let children = node.children();
        if children.len() > 1 {
            return Err("unexpected additional child".into());
        }
        next = children.into_iter().next().map(Arc::as_ref);
        if name == "FilterExec" && node.schema().fields().len() != usize::from(!case.count()) {
            return Err("wrong filter projection".into());
        }
    }
    if next.is_some() {
        return Err("unexpected additional plan node".into());
    }
    Ok(())
}

fn validate(
    case: Case,
    output: &[RecordBatch],
    source: &[(usize, usize, usize)],
) -> Result<serde_json::Value> {
    let mut held = BTreeMap::new();
    let mut aliases = 0;
    if case.count() {
        if output.len() != 1 || output[0].num_rows() != 1 {
            return Err("not one count".into());
        }
        let a = output[0]
            .column(0)
            .as_any()
            .downcast_ref::<Int64Array>()
            .ok_or("wrong count type")?;
        if a.is_null(0) || a.value(0) != case.survivors() as i64 {
            return Err("wrong count".into());
        }
        let (id, size, _) = backing(&output[0])?;
        aliases = usize::from(source.iter().any(|&(original, _, _)| original == id));
        held.insert(id, size);
    } else {
        if output.len() != case.m {
            return Err("expected one bypass batch per input".into());
        }
        for (i, batch) in output.iter().enumerate() {
            let a = batch
                .column(0)
                .as_any()
                .downcast_ref::<Int64Array>()
                .ok_or("wrong filter type")?;
            if a.len() != case.n
                || a.null_count() != 0
                || !a
                    .values()
                    .iter()
                    .copied()
                    .eq((i * case.n..(i + 1) * case.n).map(|x| x as i64))
            {
                return Err("wrong filtered rows".into());
            }
            let actual = backing(batch)?;
            if actual == source[i] {
                aliases += 1;
            }
            held.insert(actual.0, actual.1);
        }
    }
    Ok(
        json!({"kind":"held_buffers","buffers":held.len(),"bytes":held.values().sum::<usize>(),
        "alias_batches":aliases,"batches":output.len(),"rows":output.iter().map(RecordBatch::num_rows).sum::<usize>()}),
    )
}

fn run() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [name, n, mode] = args.as_slice() else {
        return Err("usage: boundary_round2 CASE N tiny|measure".into());
    };
    let tiny = match mode.as_str() {
        "tiny" => true,
        "measure" => false,
        _ => return Err("invalid mode".into()),
    };
    let case = Case::parse(name, n.parse()?, tiny).ok_or("outside fixture")?;
    let events = Events::default();
    let trace = Arc::new(Mutex::new(PoolEffectReadings::new(!tiny, 1024)));
    let mut leaf = None;
    let pool: Arc<dyn MemoryPool> = if tiny {
        Arc::new(TinyPool {
            inner: GreedyMemoryPool::new(3 << 30),
            events: events.clone(),
        })
    } else {
        let cgroup = savu::cgroup::read()?.cgroup;
        for (file, want) in [
            ("memory.max", "4294967296".to_owned()),
            ("memory.swap.max", "0".to_owned()),
            ("cgroup.procs", std::process::id().to_string()),
        ] {
            if std::fs::read_to_string(cgroup.join(file))?.trim() != want {
                return Err("requires own 4 GiB zero-swap leaf".into());
            }
        }
        leaf = Some(cgroup.join("memory.current"));
        Arc::new(PoolEffectPool::new(
            Arc::new(PressurePool::new(
                Arc::new(GreedyMemoryPool::new(3 << 30)),
                PressureGuard::new(64 << 20, Duration::from_millis(250))?,
            )),
            trace.clone(),
        ))
    };
    // Declaration lives past every input/result owner, including on early error.
    let grant = MemoryConsumer::new("round-2-input").register(&pool);
    grant.try_grow(case.input_bytes() + PADDING)?;
    let input = input(case)?;
    let backing_ids = input
        .batches
        .iter()
        .map(backing)
        .collect::<Result<Vec<_>>>()?;
    let unique = backing_ids
        .iter()
        .map(|&(id, capacity, _)| (id, capacity))
        .collect::<BTreeMap<_, _>>();
    if unique.values().sum::<usize>() != case.input_bytes()
        || backing_ids
            .iter()
            .any(|&(_, b, _)| b != case.backing_per_batch())
        || unique.len() != if case.name == "t4" { 1 } else { case.m }
    {
        return Err("input backing does not match fixture envelope".into());
    }
    drop(unique);
    let plan = plan(case, input)?;
    check_plan(case, plan.as_ref())?;
    eprintln!("{}", displayable(plan.as_ref()).indent(true));
    let runtime = RuntimeEnvBuilder::new()
        .with_memory_pool(pool.clone())
        .with_disk_manager_builder(
            DiskManagerBuilder::default().with_mode(DiskManagerMode::Disabled),
        )
        .build_arc()?;
    let ctx = SessionContext::new_with_config_rt(
        SessionConfig::new()
            .with_target_partitions(1)
            .with_batch_size(case.t),
        runtime,
    );
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    println!(
        "{}",
        json!({"kind":"round2_config","name":case.name,"n":case.n,"m":case.m,"t":case.t,
        "input_backing_per_batch":case.backing_per_batch(),"unique_input_bytes":case.input_bytes(),"tiny":tiny})
    );
    let sampler = leaf
        .as_ref()
        .map(|current| {
            let p = pool.clone();
            gap::Sampler::start(
                move || p.reserved(),
                current.clone(),
                || {
                    savu::allocator_view()
                        .map(|v| gap::Allocated {
                            bytes: v.in_use,
                            error_bound: Some(v.unsettled_bound()),
                        })
                        .ok_or_else(|| "allocator unavailable".into())
                },
            )
        })
        .transpose()?;
    println!("{{\"kind\":\"query_start\"}}");
    let output = rt.block_on(datafusion::physical_plan::collect(
        plan.clone(),
        ctx.task_ctx(),
    ))?;
    println!("{{\"kind\":\"query_end\"}}");
    drop(plan);
    if let Some(current) = &leaf {
        let v = savu::allocator_view().ok_or("no allocator reading")?;
        println!(
            "{}",
            json!({"kind":"result_held","allocator_bytes":v.in_use,"allocator_error_bound":v.unsettled_bound(),
            "pool_reserved":pool.reserved(),"memory_current":std::fs::read_to_string(current)?.trim().parse::<u64>()?})
        );
    }
    if let Some(sampler) = sampler {
        sampler.finish()?;
    }
    println!("{}", validate(case, &output, &backing_ids)?);
    drop(output);
    println!("{{\"kind\":\"result_dropped\"}}");
    drop(grant);
    if let Some(error) = trace.lock().unwrap().error {
        return Err(error.into());
    }
    if tiny {
        let ev = events.lock().unwrap();
        let query: Vec<_> = ev
            .iter()
            .filter(|(_, name, _)| name != "round-2-input")
            .collect();
        if query
            .iter()
            .any(|(_, name, n)| name != "AggregateStream[0]" || *n != 0)
            || query.iter().filter(|(op, _, _)| *op == "TryGrow").count() != case.count_updates()
            || query.iter().filter(|(op, _, _)| *op == "Register").count()
                != usize::from(case.count())
            || query
                .iter()
                .filter(|(op, _, _)| *op == "Unregister")
                .count()
                != usize::from(case.count())
        {
            return Err("unexpected tiny pool effects".into());
        }
        println!("{}", json!({"kind":"tiny_pool_effects","events":*ev}));
    }
    println!("{{\"kind\":\"round2_correct\"}}");
    Ok(())
}

fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("boundary round 2: {error}");
            std::process::ExitCode::from(4)
        }
    }
}
