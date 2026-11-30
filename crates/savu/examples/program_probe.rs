//! Stage 1 diagnostic. Never used by production admission.
#[path = "support/gap.rs"]
mod gap;
#[path = "support/pool_effect_readings.rs"]
mod pool_effect_readings;
#[path = "support/string_keys.rs"]
mod string_keys;

use datafusion::{
    arrow::{
        array::{Array, Int64Array, StringArray},
        datatypes::{DataType, Field, Schema, SchemaRef},
        record_batch::RecordBatch,
    },
    catalog::streaming::StreamingTable,
    datasource::MemTable,
    execution::{
        TaskContext,
        disk_manager::{DiskManagerBuilder, DiskManagerMode},
        runtime_env::RuntimeEnvBuilder,
    },
    physical_plan::{
        SendableRecordBatchStream, stream::RecordBatchStreamAdapter, streaming::PartitionStream,
    },
    prelude::{SessionConfig, SessionContext},
};
use datafusion_execution::memory_pool::{GreedyMemoryPool, MemoryPool};
use futures::Future;
use pool_effect_readings::{PoolEffectPool, PoolEffectReadings};
use savu::{PressureError, PressureGuard, PressurePool, admit};
use serde_json::json;
use std::{
    error::Error,
    path::PathBuf,
    process::ExitCode,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    task::Poll,
    time::{Duration, Instant},
};

#[global_allocator]
static ALLOCATOR: savu::CountingAllocator = savu::CountingAllocator::new(std::alloc::System);

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const ROWS: usize = 16_000_000;
const BATCH: usize = 8192;
const CGROUP: u64 = 4 << 30;
const POOL: usize = 3 << 30;
const MARGIN: u64 = 64 << 20;

#[derive(Clone, Copy, Debug)]
enum Shape {
    Count,
    Sum,
    Fixed,
    Varying,
}
impl Shape {
    fn parse(name: &str) -> Result<Self> {
        match name {
            "count" => Ok(Self::Count),
            "sum" => Ok(Self::Sum),
            "string-fixed" => Ok(Self::Fixed),
            "string-varying" => Ok(Self::Varying),
            _ => Err("unknown shape".into()),
        }
    }
    fn case(self) -> Option<string_keys::Case> {
        string_keys::Case::parse(match self {
            Self::Fixed => Some("string-fixed"),
            Self::Varying => Some("string-varying"),
            _ => None,
        })
        .expect("static key cases")
    }
    fn sum(self) -> bool {
        matches!(self, Self::Sum)
    }
    fn cancel_target(self, groups: usize) -> Result<usize> {
        if groups != 8_000_000 {
            return Err("cancellation requires the frozen 8M size".into());
        }
        match self {
            Self::Count => Ok(44 * 8_388_608 + 65_536),
            Self::Varying => Ok(100 * 8_388_608 + 124_064),
            _ => Err("cancellation only covers count and varying strings".into()),
        }
    }
}

#[derive(Debug)]
struct GatedInput {
    schema: SchemaRef,
    batches: Vec<RecordBatch>,
    requested: Arc<AtomicBool>,
    blocked: Arc<AtomicBool>,
}
impl PartitionStream for GatedInput {
    fn schema(&self) -> &SchemaRef {
        &self.schema
    }
    fn execute(&self, _: Arc<TaskContext>) -> SendableRecordBatchStream {
        let mut batches = self.batches.clone().into_iter();
        let requested = self.requested.clone();
        let blocked = self.blocked.clone();
        let stream = futures::stream::poll_fn(move |_| {
            if requested.load(Ordering::Acquire) {
                blocked.store(true, Ordering::Release);
                return Poll::Pending;
            }
            Poll::Ready(batches.next().map(Ok))
        });
        Box::pin(RecordBatchStreamAdapter::new(self.schema.clone(), stream))
    }
}

struct Meter {
    current: PathBuf,
    started: Instant,
    enabled: bool,
}
impl Meter {
    fn mark(&self, phase: &str, pool: &dyn MemoryPool) -> Result<()> {
        if !self.enabled {
            return Ok(());
        }
        let pool = pool.reserved();
        let counter = savu::allocator_view().ok_or("allocator unavailable")?;
        let elapsed = self.started.elapsed().as_micros();
        let current = std::fs::read_to_string(&self.current)?
            .trim()
            .parse::<u64>()?;
        println!(
            "{}",
            json!({"kind":"phase_reading", "phase":phase,
            "elapsed_us":elapsed, "pool_reserved":pool, "allocator_bytes":counter.in_use,
            "allocator_error_bound":counter.unsettled_bound(), "memory_current":current})
        );
        Ok(())
    }
    fn settle(&self, phase: &str, pool: &dyn MemoryPool) -> Result<()> {
        if !self.enabled {
            return Ok(());
        }
        // Fixed observation window. Analysis must not claim eventual settlement.
        for _ in 0..400 {
            std::thread::sleep(Duration::from_millis(5));
            self.mark(phase, pool)?;
        }
        Ok(())
    }
}

fn validate_output(
    batches: &[RecordBatch],
    rows: usize,
    groups: usize,
    shape: Shape,
) -> Result<()> {
    if batches.iter().map(RecordBatch::num_rows).sum::<usize>() != groups {
        return Err("wrong output row count".into());
    }
    let mut seen = vec![false; groups];
    for batch in batches {
        let counts = batch
            .column(1)
            .as_any()
            .downcast_ref::<Int64Array>()
            .ok_or("wrong count type")?;
        for i in 0..batch.num_rows() {
            let key = if let Some(case) = shape.case() {
                let keys = batch
                    .column(0)
                    .as_any()
                    .downcast_ref::<StringArray>()
                    .ok_or("wrong key type")?;
                if keys.is_null(i) {
                    return Err("null key".into());
                }
                case.decode(keys.value(i))?
            } else {
                let keys = batch
                    .column(0)
                    .as_any()
                    .downcast_ref::<Int64Array>()
                    .ok_or("wrong key type")?;
                if keys.is_null(i) {
                    return Err("null key".into());
                }
                usize::try_from(keys.value(i))?
            };
            let expected = rows / groups + usize::from(key < rows % groups);
            if key >= groups || seen[key] || counts.is_null(i) || counts.value(i) != expected as i64
            {
                return Err("incorrect grouped output".into());
            }
            if shape.sum() {
                let sums = batch
                    .column(2)
                    .as_any()
                    .downcast_ref::<Int64Array>()
                    .ok_or("wrong sum type")?;
                if sums.is_null(i) || sums.value(i) != (key * expected) as i64 {
                    return Err("incorrect grouped sum".into());
                }
            }
            seen[key] = true;
        }
    }
    if seen.iter().any(|x| !x) {
        return Err("missing output group".into());
    }
    Ok(())
}

fn owned_integers(
    schema: SchemaRef,
    original: &Int64Array,
    batch: usize,
) -> Result<Vec<RecordBatch>> {
    let mut batches = Vec::with_capacity(original.len().div_ceil(batch));
    let mut ranges = Vec::with_capacity(batches.capacity());
    let old_start = original.values().as_ptr() as usize;
    let old_end = old_start + original.values().inner().capacity();
    for start in (0..original.len()).step_by(batch) {
        let end = (start + batch).min(original.len());
        let array = Int64Array::from(original.values()[start..end].to_vec());
        let a = array.values().as_ptr() as usize;
        let b = a + array.values().inner().capacity();
        if array.values().inner().capacity() != (end - start) * 8
            || array.values().inner().strong_count() != 1
            || (a < old_end && b > old_start)
            || array.values().as_ref() != &original.values()[start..end]
        {
            return Err("integer ownership check failed".into());
        }
        ranges.push((a, b));
        batches.push(RecordBatch::try_new(schema.clone(), vec![Arc::new(array)])?);
    }
    ranges.sort_unstable();
    if ranges.windows(2).any(|w| w[0].1 > w[1].0) {
        return Err("overlapping owned buffers".into());
    }
    Ok(batches)
}

fn run(shape: Shape, groups: usize, cancel: bool, tiny: bool) -> Result<()> {
    let rows = if tiny { 48 } else { ROWS };
    let batch = if tiny { 8 } else { BATCH };
    if groups == 0 || groups > rows || (tiny && groups != 19) {
        return Err("invalid group count".into());
    }
    if tiny && cancel {
        return Err("tiny mode is correctness only".into());
    }
    let guard = PressureGuard::new(MARGIN, Duration::from_millis(250))?;
    let leaf = savu::cgroup::read()?.cgroup;
    let read = |file: &str| std::fs::read_to_string(leaf.join(file));
    if read("memory.max")?.trim().parse::<u64>()? != CGROUP
        || read("memory.swap.max")?.trim() != "0"
        || read("cgroup.procs")?.trim() != std::process::id().to_string()
    {
        return Err("requires a dedicated 4 GiB zero-swap cgroup".into());
    }
    let trace = Arc::new(Mutex::new(PoolEffectReadings::new(!tiny, 4096)));
    let mut observed = PoolEffectPool::new(
        Arc::new(PressurePool::new(
            Arc::new(GreedyMemoryPool::new(POOL)),
            guard.clone(),
        )),
        trace.clone(),
    );
    if cancel {
        observed.cancel_at_reservation = Some(shape.cancel_target(groups)?);
    }
    let cancel_requested = observed.cancellation_requested.clone();
    let pool: Arc<dyn MemoryPool> = Arc::new(observed);
    let meter = Meter {
        current: leaf.join("memory.current"),
        started: Instant::now(),
        enabled: !tiny,
    };
    let setup = QuerySetup {
        shape,
        groups,
        rows,
        batch,
        cancel,
    };
    let result = workload(setup, &pool, &guard, &meter, &cancel_requested);
    // The result is preserved. Telemetry failure cannot silently become success.
    let t = trace.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(error) = t.error {
        return Err(gap::Unavailable(error.into()).into());
    }
    let outcome = result?;
    println!(
        "{}",
        json!({"kind":"program_result","outcome":outcome,
        "release_path":if cancel {"cancellation"} else {"completion"},
        "release_path_attribution":"experiment design, not callback"})
    );
    Ok(())
}

struct QuerySetup {
    shape: Shape,
    groups: usize,
    rows: usize,
    batch: usize,
    cancel: bool,
}

fn workload(
    setup: QuerySetup,
    pool: &Arc<dyn MemoryPool>,
    guard: &PressureGuard,
    meter: &Meter,
    requested: &Arc<AtomicBool>,
) -> Result<&'static str> {
    let QuerySetup {
        shape,
        groups,
        rows,
        batch,
        cancel,
    } = setup;
    let schema = Arc::new(Schema::new(vec![Field::new(
        "key",
        if shape.case().is_some() {
            DataType::Utf8
        } else {
            DataType::Int64
        },
        false,
    )]));
    let value_bytes = shape
        .case()
        .map_or(rows * 8, |c| c.value_bytes(rows, groups));
    let original_bytes = value_bytes
        + if shape.case().is_some() {
            4 * (rows + 1)
        } else {
            0
        };
    let input = admit(pool, "audit-input", original_bytes + (1 << 20), || {
        let array: Arc<dyn Array> = match shape.case() {
            Some(c) => Arc::new(c.original(rows, groups)),
            None => Arc::new(Int64Array::from(
                (0..rows).map(|i| (i % groups) as i64).collect::<Vec<_>>(),
            )),
        };
        RecordBatch::try_new(schema.clone(), vec![array])
    })?;
    let copied_bytes = value_bytes
        + if shape.case().is_some() {
            4 * (rows + rows.div_ceil(batch))
        } else {
            0
        };
    let copies = admit(pool, "audit-owned-input", copied_bytes + (1 << 20), || {
        let copies = if shape.case().is_some() {
            string_keys::owned_batches(
                &schema,
                input
                    .get()
                    .column(0)
                    .as_any()
                    .downcast_ref::<StringArray>()
                    .unwrap(),
                batch,
            )
        } else {
            owned_integers(
                schema.clone(),
                input
                    .get()
                    .column(0)
                    .as_any()
                    .downcast_ref::<Int64Array>()
                    .unwrap(),
                batch,
            )
        };
        copies.map_err(|e| std::io::Error::other(e.to_string()))
    })?;
    let original = Arc::downgrade(input.get().column(0));
    drop(input);
    if original.upgrade().is_some() {
        return Err("original input is still alive".into());
    }
    let runtime = RuntimeEnvBuilder::new()
        .with_memory_pool(pool.clone())
        .with_disk_manager_builder(
            DiskManagerBuilder::default().with_mode(DiskManagerMode::Disabled),
        )
        .build_arc()?;
    let ctx = SessionContext::new_with_config_rt(
        SessionConfig::new()
            .with_target_partitions(1)
            .with_batch_size(rows),
        runtime,
    );
    let blocked = Arc::new(AtomicBool::new(false));
    if cancel {
        ctx.register_table(
            "t",
            Arc::new(StreamingTable::try_new(
                schema.clone(),
                vec![Arc::new(GatedInput {
                    schema: schema.clone(),
                    batches: copies.get().clone(),
                    requested: requested.clone(),
                    blocked: blocked.clone(),
                })],
            )?),
        )?;
    } else {
        ctx.register_table(
            "t",
            Arc::new(MemTable::try_new(
                schema.clone(),
                vec![copies.get().clone()],
            )?),
        )?;
    }
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let status = guard.status()?;
    if meter.enabled {
        eprintln!(
            "{}",
            json!({"kind":"program_configuration", "shape":format!("{shape:?}"),
        "rows":rows,"groups":groups,"batch_rows":batch,"execution_batch_rows":rows,
        "partitions":1,"temporary_files":false,"cancel":cancel,"measured":meter.enabled,
        "cgroup_limit":CGROUP,"pool_limit":POOL,"guard_margin":MARGIN,
        "guard_pending":status.pending,"guard_current":status.observation.current,
        "guard_available":status.available,"input_value_bytes":value_bytes,
        "input_owned_buffer_bytes":copied_bytes,"original_dropped":true,
        "owned_buffers_checked":true,"allocator":"CountingAllocator<System>",
        "key_case":shape.case().map(|c|c.name()),"pool_effect_readings_capacity":4096,
        "instrument":"pool-effect readings", "zero_byte_free":"not observable",
        "nonzero_free":"reported as shrink", "caller_identity":"not observable",
        "registration_callbacks":true,"unregistration_callbacks":true,
        "intended_release_path":if cancel {"cancellation"}else{"completion"},
        "release_path_attribution":"experiment design, not callback"})
        );
    } else {
        eprintln!(
            "{}",
            json!({"kind":"tiny_correctness","shape":format!("{shape:?}"),"rows":rows,"groups":groups,"measurement":false})
        );
    }
    let sampler = if meter.enabled {
        let p = pool.clone();
        Some(gap::Sampler::start(
            move || p.reserved(),
            meter.current.clone(),
            || {
                savu::allocator_view()
                    .map(|v| gap::Allocated {
                        bytes: v.in_use,
                        error_bound: Some(v.unsettled_bound()),
                    })
                    .ok_or_else(|| "allocator unavailable".into())
            },
        )?)
    } else {
        None
    };
    let plan = rt.block_on(async {
        let frame = ctx
            .sql(if shape.sum() {
                "SELECT key, COUNT(*), SUM(key) FROM t GROUP BY key"
            } else {
                "SELECT key, COUNT(*) FROM t GROUP BY key"
            })
            .await?;
        frame.create_physical_plan().await
    })?;
    eprintln!(
        "{}",
        datafusion::physical_plan::displayable(plan.as_ref()).indent(true)
    );
    let mut future = Box::pin(datafusion::physical_plan::collect(plan, ctx.task_ctx()));
    let outcome = rt.block_on(std::future::poll_fn(|cx| {
        let polled = future.as_mut().poll(cx);
        if blocked.load(Ordering::Acquire) {
            return Poll::Ready(None);
        }
        polled.map(Some)
    }));
    let valid = match outcome {
        Some(result) => {
            drop(future);
            let output = result?;
            if cancel {
                return Err("query completed before cancellation gate".into());
            }
            validate_output(&output, rows, groups, shape)?;
            if meter.enabled {
                println!(
                    "{}",
                    json!({"kind":"output_buffers", "rows":groups,
                    "bytes":output.iter().flat_map(|b|b.columns()).map(|a|a.get_buffer_memory_size()).sum::<usize>()})
                );
            }
            meter.mark("result_held", pool.as_ref())?;
            drop(output);
            meter.mark("result_dropped", pool.as_ref())?;
            meter.settle("settle_result", pool.as_ref())?;
            "correct"
        }
        None => {
            if !cancel || !requested.load(Ordering::Acquire) {
                return Err("unexpected input suspension".into());
            }
            meter.mark("before_cancel_drop", pool.as_ref())?;
            drop(future);
            meter.mark("cancelled_future_dropped", pool.as_ref())?;
            meter.settle("settle_cancel", pool.as_ref())?;
            "cancelled_at_target"
        }
    };
    meter.mark("before_input_drop", pool.as_ref())?;
    drop(ctx.deregister_table("t")?);
    drop(copies);
    meter.mark("input_dropped", pool.as_ref())?;
    meter.settle("settle_input", pool.as_ref())?;
    meter.mark("before_scope_drop", pool.as_ref())?;
    drop(ctx);
    drop(rt);
    drop(schema);
    meter.mark("scope_ended", pool.as_ref())?;
    meter.settle("settle_scope", pool.as_ref())?;
    if let Some(s) = sampler {
        s.finish()?;
    }
    Ok(valid)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_gate_suspends_before_the_next_batch_without_a_timer() {
        let schema = Arc::new(Schema::new(vec![Field::new("key", DataType::Int64, false)]));
        let batch =
            RecordBatch::try_new(schema.clone(), vec![Arc::new(Int64Array::from(vec![1, 2]))])
                .unwrap();
        let requested = Arc::new(AtomicBool::new(false));
        let blocked = Arc::new(AtomicBool::new(false));
        let source = GatedInput {
            schema,
            batches: vec![batch.clone(), batch],
            requested: requested.clone(),
            blocked: blocked.clone(),
        };
        let mut stream = source.execute(Arc::new(TaskContext::default()));
        let mut cx = std::task::Context::from_waker(futures::task::noop_waker_ref());
        assert!(matches!(
            stream.as_mut().poll_next(&mut cx),
            Poll::Ready(Some(Ok(_)))
        ));
        assert!(!blocked.load(Ordering::Acquire));
        requested.store(true, Ordering::Release);
        assert!(stream.as_mut().poll_next(&mut cx).is_pending());
        assert!(blocked.load(Ordering::Acquire));
    }

    #[test]
    fn integer_copies_own_disjoint_exact_buffers() {
        let schema = Arc::new(Schema::new(vec![Field::new("key", DataType::Int64, false)]));
        let input = Int64Array::from(vec![1, 2, 3, 4, 5]);
        let batches = owned_integers(schema, &input, 2).unwrap();
        assert_eq!(
            batches
                .iter()
                .map(RecordBatch::num_rows)
                .collect::<Vec<_>>(),
            vec![2, 2, 1]
        );
        assert_eq!(
            batches
                .iter()
                .map(|b| b.column(0).get_buffer_memory_size())
                .sum::<usize>(),
            40
        );
    }
}

pub(crate) fn main() -> ExitCode {
    let result = (|| {
        let args = std::env::args().collect::<Vec<_>>();
        let mode = args.get(1).ok_or("expected tiny, teardown or cancel")?;
        if !["tiny", "teardown", "cancel"].contains(&mode.as_str()) {
            return Err("unknown mode".into());
        }
        let shape = Shape::parse(args.get(2).ok_or("missing shape")?)?;
        let groups = args.get(3).ok_or("missing groups")?.parse()?;
        run(shape, groups, mode == "cancel", mode == "tiny")
    })();
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("program diagnostic: {error}");
            let mut physical = false;
            let mut cause = Some(error.as_ref());
            while let Some(e) = cause {
                if matches!(
                    e.downcast_ref::<PressureError>(),
                    Some(PressureError::InsufficientHeadroom { .. })
                ) {
                    physical = true;
                }
                cause = e.source();
            }
            println!(
                "{}",
                json!({"kind":"program_result","outcome":if physical {"physical_refusal"}else{"error"},
                    "release_path":"error", "release_path_attribution":"experiment outcome, not callback"})
            );
            if physical {
                ExitCode::from(2)
            } else {
                ExitCode::from(4)
            }
        }
    }
}
