//! Synthetic boundary fixtures. No production admission changes.
#![forbid(unsafe_code)]
#[path = "support/gap.rs"]
mod gap;
#[path = "support/pool_effect_readings.rs"]
mod pool_effect_readings;

use datafusion::{
    arrow::{
        array::{Array, ArrayRef, Float64Array, Int32Array, Int64Array},
        datatypes::{DataType, Field, Schema},
        record_batch::RecordBatch,
    },
    datasource::MemTable,
    execution::{
        disk_manager::{DiskManagerBuilder, DiskManagerMode},
        runtime_env::RuntimeEnvBuilder,
    },
    physical_plan::{ExecutionPlan, displayable},
    prelude::{SessionConfig, SessionContext},
};
use datafusion_execution::memory_pool::{
    GreedyMemoryPool, MemoryConsumer, MemoryLimit, MemoryPool, MemoryReservation,
};
use pool_effect_readings::{PoolEffectPool, PoolEffectReadings};
use savu::{PressureGuard, PressurePool, admit};
use serde_json::json;
use std::{
    error::Error,
    fmt,
    sync::{Arc, Mutex},
    time::Duration,
};

#[global_allocator]
static ALLOCATOR: savu::CountingAllocator = savu::CountingAllocator::new(std::alloc::System);
type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Anchor,
    S1,
    S2,
    S2Declaration,
    S3,
    S4,
    S5,
    S6,
}
impl Shape {
    fn parse(s: &str) -> Result<Self> {
        Ok(match s {
            "anchor" => Self::Anchor,
            "s1" => Self::S1,
            "s2" => Self::S2,
            "s2-declaration" => Self::S2Declaration,
            "s3" => Self::S3,
            "s4" => Self::S4,
            "s5" => Self::S5,
            "s6" => Self::S6,
            _ => return Err("unknown shape".into()),
        })
    }
    fn two_keys(self) -> bool {
        matches!(self, Self::S4 | Self::S6)
    }
    fn avg(self) -> bool {
        matches!(self, Self::S5 | Self::S6)
    }
    fn schema(self) -> Arc<Schema> {
        let mut f = vec![Field::new(
            "key",
            if self == Self::S3 {
                DataType::Int32
            } else {
                DataType::Int64
            },
            matches!(self, Self::S2 | Self::S2Declaration),
        )];
        if self.two_keys() {
            f.push(Field::new(
                "key2",
                if self == Self::S6 {
                    DataType::Int32
                } else {
                    DataType::Int64
                },
                false,
            ));
        }
        if self.avg() {
            f.push(Field::new("value", DataType::Float64, false));
        }
        Arc::new(Schema::new(f))
    }
    fn sql(self) -> &'static str {
        match self {
            Self::S4 => "SELECT key, key2, COUNT(*) FROM t GROUP BY key, key2",
            Self::S5 => "SELECT key, COUNT(*), AVG(value) FROM t GROUP BY key",
            Self::S6 => {
                "SELECT key, key2, COUNT(*), SUM(key), AVG(value) FROM t GROUP BY key, key2"
            }
            _ => "SELECT key, COUNT(*) FROM t GROUP BY key",
        }
    }
    fn width(self) -> usize {
        match self {
            Self::S3 => 4,
            Self::S4 | Self::S5 => 16,
            Self::S6 => 20,
            _ => 8,
        }
    }
}

// Tiny runs exercise callback visibility without reading allocator or kernel counts.
#[derive(Debug)]
struct Visibility {
    inner: Arc<dyn MemoryPool>,
    events: Arc<Mutex<Vec<(&'static str, String)>>>,
}
impl fmt::Display for Visibility {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.inner.fmt(f)
    }
}
impl Visibility {
    fn note(&self, op: &'static str, c: &MemoryConsumer) {
        self.events.lock().unwrap().push((op, c.name().to_owned()));
    }
}
impl MemoryPool for Visibility {
    fn name(&self) -> &str {
        self.inner.name()
    }
    fn register(&self, c: &MemoryConsumer) {
        self.inner.register(c);
        self.note("register", c);
    }
    fn unregister(&self, c: &MemoryConsumer) {
        self.inner.unregister(c);
        self.note("unregister", c);
    }
    fn grow(&self, r: &MemoryReservation, n: usize) {
        self.inner.grow(r, n);
        self.note("grow", r.consumer());
    }
    fn try_grow(&self, r: &MemoryReservation, n: usize) -> datafusion_common::Result<()> {
        let v = self.inner.try_grow(r, n);
        self.note(if v.is_ok() { "try_grow" } else { "refused" }, r.consumer());
        v
    }
    fn shrink(&self, r: &MemoryReservation, n: usize) {
        self.inner.shrink(r, n);
        self.note("shrink", r.consumer());
    }
    fn reserved(&self) -> usize {
        self.inner.reserved()
    }
    fn memory_limit(&self) -> MemoryLimit {
        self.inner.memory_limit()
    }
}

fn original(shape: Shape, rows: usize, groups: usize) -> Result<RecordBatch> {
    let mut cols: Vec<ArrayRef> = vec![if shape == Shape::S3 {
        Arc::new(Int32Array::from(
            (0..rows).map(|i| (i % groups) as i32).collect::<Vec<_>>(),
        ))
    } else if shape == Shape::S2 {
        Arc::new(Int64Array::from_iter((0..rows).map(|i| {
            if i % groups == 0 {
                None
            } else {
                Some((i % groups) as i64)
            }
        })))
    } else {
        Arc::new(Int64Array::from(
            (0..rows).map(|i| (i % groups) as i64).collect::<Vec<_>>(),
        ))
    }];
    if shape.two_keys() {
        cols.push(if shape == Shape::S6 {
            Arc::new(Int32Array::from(
                (0..rows)
                    .map(|i| (i % groups + 1) as i32)
                    .collect::<Vec<_>>(),
            ))
        } else {
            Arc::new(Int64Array::from(
                (0..rows)
                    .map(|i| (i % groups + 1) as i64)
                    .collect::<Vec<_>>(),
            ))
        });
    }
    if shape.avg() {
        cols.push(Arc::new(Float64Array::from(
            (0..rows)
                .map(|i| ((i % groups) % 127) as f64)
                .collect::<Vec<_>>(),
        )));
    }
    Ok(RecordBatch::try_new(shape.schema(), cols)?)
}

fn owned(original: &RecordBatch, batch: usize) -> Result<Vec<RecordBatch>> {
    let mut out = Vec::with_capacity(original.num_rows().div_ceil(batch));
    for start in (0..original.num_rows()).step_by(batch) {
        let end = (start + batch).min(original.num_rows());
        let mut cols: Vec<ArrayRef> = Vec::with_capacity(original.num_columns());
        for a in original.columns() {
            let v: ArrayRef = match a.data_type() {
                DataType::Int64 => {
                    let a = a.as_any().downcast_ref::<Int64Array>().unwrap();
                    if a.null_count() > 0 {
                        Arc::new(Int64Array::from_iter(
                            (start..end)
                                .map(|i| if a.is_null(i) { None } else { Some(a.value(i)) }),
                        ))
                    } else {
                        Arc::new(Int64Array::from(a.values()[start..end].to_vec()))
                    }
                }
                DataType::Int32 => Arc::new(Int32Array::from(
                    a.as_any().downcast_ref::<Int32Array>().unwrap().values()[start..end].to_vec(),
                )),
                DataType::Float64 => Arc::new(Float64Array::from(
                    a.as_any().downcast_ref::<Float64Array>().unwrap().values()[start..end]
                        .to_vec(),
                )),
                _ => return Err("unexpected input type".into()),
            };
            let old = a.to_data();
            let new = v.to_data();
            for nb in new.buffers() {
                for ob in old.buffers() {
                    let ns = nb.as_ptr() as usize;
                    let os = ob.as_ptr() as usize;
                    if ns < os + ob.capacity() && os < ns + nb.capacity() {
                        return Err("input copy shares a buffer".into());
                    }
                }
            }
            cols.push(v);
        }
        out.push(RecordBatch::try_new(original.schema(), cols)?);
    }
    Ok(out)
}

fn validate(output: &[RecordBatch], shape: Shape, rows: usize, groups: usize) -> Result<()> {
    if output.iter().map(RecordBatch::num_rows).sum::<usize>() != groups {
        return Err("wrong group count".into());
    }
    let mut seen = vec![false; groups];
    for b in output {
        for i in 0..b.num_rows() {
            let key = if shape == Shape::S3 {
                b.column(0)
                    .as_any()
                    .downcast_ref::<Int32Array>()
                    .unwrap()
                    .value(i) as usize
            } else if b.column(0).is_null(i) {
                if shape != Shape::S2 {
                    return Err("unexpected null".into());
                }
                0
            } else {
                b.column(0)
                    .as_any()
                    .downcast_ref::<Int64Array>()
                    .unwrap()
                    .value(i) as usize
            };
            if key >= groups || seen[key] {
                return Err("invalid or duplicate key".into());
            }
            seen[key] = true;
            if shape == Shape::S2 && key == 0 && !b.column(0).is_null(i) {
                return Err("null group lost".into());
            }
            if shape.two_keys() {
                let k = if shape == Shape::S6 {
                    b.column(1)
                        .as_any()
                        .downcast_ref::<Int32Array>()
                        .unwrap()
                        .value(i) as usize
                } else {
                    b.column(1)
                        .as_any()
                        .downcast_ref::<Int64Array>()
                        .unwrap()
                        .value(i) as usize
                };
                if k != key + 1 {
                    return Err("wrong second key".into());
                }
            }
            let ci = if shape.two_keys() { 2 } else { 1 };
            let count = b
                .column(ci)
                .as_any()
                .downcast_ref::<Int64Array>()
                .ok_or("count not Int64")?;
            let expected = rows / groups + usize::from(key < rows % groups);
            if count.is_null(i) || count.value(i) != expected as i64 {
                return Err("wrong count".into());
            }
            if shape == Shape::S6 {
                let sum = b
                    .column(3)
                    .as_any()
                    .downcast_ref::<Int64Array>()
                    .ok_or("sum not Int64")?;
                if sum.is_null(i) || sum.value(i) != (key * expected) as i64 {
                    return Err("wrong sum".into());
                }
            }
            if shape.avg() {
                let a = b
                    .column(b.num_columns() - 1)
                    .as_any()
                    .downcast_ref::<Float64Array>()
                    .ok_or("average not Float64")?;
                if a.is_null(i) || a.value(i) != (key % 127) as f64 {
                    return Err("wrong average".into());
                }
            }
        }
    }
    if seen.iter().any(|v| !v) {
        return Err("missing key".into());
    }
    Ok(())
}

fn metrics(plan: &Arc<dyn ExecutionPlan>, out: &mut Vec<serde_json::Value>) {
    if let Some(m) = plan.metrics() {
        let values = m
            .iter()
            .map(|v| json!({"name":v.value().name(),"value":v.value().as_usize()}))
            .collect::<Vec<_>>();
        out.push(json!({"operator":plan.name(),"metrics":values}));
    }
    for child in plan.children() {
        metrics(child, out);
    }
}

fn run() -> Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args.len() != 3 {
        return Err("usage: boundary_round1 SHAPE GROUPS tiny|measure".into());
    }
    let shape = Shape::parse(&args[0])?;
    let groups = args[1].parse::<usize>()?;
    let tiny = match args[2].as_str() {
        "tiny" => true,
        "measure" => false,
        _ => return Err("invalid mode".into()),
    };
    if (tiny && groups != 19)
        || (!tiny && !matches!(groups, 1_000_000 | 2_000_000))
        || (!tiny && shape == Shape::S2Declaration)
    {
        return Err("outside frozen fixture sizes".into());
    }
    let rows = if tiny { 48 } else { 16_000_000 };
    let batch = if tiny { 8 } else { 8192 };
    let visibility = Arc::new(Mutex::new(Vec::new()));
    let trace = Arc::new(Mutex::new(PoolEffectReadings::new(!tiny, 8192)));
    let mut leaf = None;
    let pool: Arc<dyn MemoryPool> = if tiny {
        Arc::new(Visibility {
            inner: Arc::new(GreedyMemoryPool::new(3 << 30)),
            events: visibility.clone(),
        })
    } else {
        let c = savu::cgroup::read()?.cgroup;
        for (name, expected) in [
            ("memory.max", "4294967296".to_owned()),
            ("memory.swap.max", "0".to_owned()),
            ("cgroup.procs", std::process::id().to_string()),
        ] {
            if std::fs::read_to_string(c.join(name))?.trim() != expected {
                return Err("requires dedicated 4GiB zero-swap cgroup".into());
            }
        }
        leaf = Some(c);
        Arc::new(PoolEffectPool::new(
            Arc::new(PressurePool::new(
                Arc::new(GreedyMemoryPool::new(3 << 30)),
                PressureGuard::new(64 << 20, Duration::from_millis(250))?,
            )),
            trace.clone(),
        ))
    };
    let payload = rows * shape.width()
        + if shape == Shape::S2 {
            rows.div_ceil(8) + 64
        } else {
            0
        };
    let input = admit(&pool, "audit-input", payload + (1 << 20), || {
        original(shape, rows, groups).map_err(|e| std::io::Error::other(e.to_string()))
    })?;
    let copied_payload = rows * shape.width()
        + if shape == Shape::S2 {
            rows.div_ceil(8) + 64 * rows.div_ceil(batch)
        } else {
            0
        };
    let copies = admit(
        &pool,
        "audit-owned-input",
        copied_payload + (1 << 20),
        || owned(input.get(), batch).map_err(|e| std::io::Error::other(e.to_string())),
    )?;
    let weak = Arc::downgrade(input.get().column(0));
    drop(input);
    if weak.upgrade().is_some() {
        return Err("original input survived drop".into());
    }
    let disk = if shape == Shape::S1 {
        DiskManagerBuilder::default()
    } else {
        DiskManagerBuilder::default().with_mode(DiskManagerMode::Disabled)
    };
    let runtime = RuntimeEnvBuilder::new()
        .with_memory_pool(pool.clone())
        .with_disk_manager_builder(disk)
        .build_arc()?;
    let ctx = SessionContext::new_with_config_rt(
        SessionConfig::new()
            .with_target_partitions(1)
            .with_batch_size(rows),
        runtime,
    );
    ctx.register_table(
        "t",
        Arc::new(MemTable::try_new(
            shape.schema(),
            vec![copies.get().clone()],
        )?),
    )?;
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    eprintln!(
        "{}",
        json!({"kind":"boundary_configuration","shape":args[0],"groups":groups,"rows":rows,"batch":batch,"target_partitions":1,"output_batch":rows,"temporary_files":shape==Shape::S1,"measured":!tiny,"sql":shape.sql(),"owned_buffers":true,"original_dropped":true,"release_path":"completion","allocator":"CountingAllocator<System>","pool_effect_limits":["nonzero free is shrink","zero free not observable","caller identity not observable"]})
    );
    let sampler = if let Some(c) = &leaf {
        let p = pool.clone();
        Some(gap::Sampler::start(
            move || p.reserved(),
            c.join("memory.current"),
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
    let plan = rt.block_on(async { ctx.sql(shape.sql()).await?.create_physical_plan().await })?;
    let plan_text = displayable(plan.as_ref()).indent(true).to_string();
    eprintln!("{plan_text}");
    if plan_text.matches("AggregateExec:").count() != 1
        || !plan_text.contains("mode=Single")
        || plan_text.contains("RepartitionExec")
    {
        return Err("not one Single aggregate stream".into());
    }
    let output = rt.block_on(datafusion::physical_plan::collect(
        plan.clone(),
        ctx.task_ctx(),
    ))?;
    validate(&output, shape, rows, groups)?;
    if let Some(c) = &leaf {
        let v = savu::allocator_view().ok_or("allocator unavailable")?;
        println!(
            "{}",
            json!({"kind":"result_held","pool_reserved":pool.reserved(),"allocator_bytes":v.in_use,"allocator_error_bound":v.unsettled_bound(),"memory_current":std::fs::read_to_string(c.join("memory.current"))?.trim().parse::<u64>()?,"output_buffer_bytes":output.iter().flat_map(|b|b.columns()).map(|a|a.get_buffer_memory_size()).sum::<usize>()})
        );
    }
    if !tiny {
        let mut m = Vec::new();
        metrics(&plan, &mut m);
        println!("{}", json!({"kind":"operator_metrics","operators":m}));
    }
    drop(output);
    drop(plan);
    drop(ctx.deregister_table("t")?);
    drop(copies);
    drop(ctx);
    drop(rt);
    if let Some(s) = sampler {
        s.finish()?;
    }
    if let Some(error) = trace.lock().unwrap().error {
        return Err(error.into());
    }
    if tiny {
        let events = visibility.lock().unwrap();
        for op in ["register", "try_grow", "shrink", "unregister"] {
            if !events
                .iter()
                .any(|(o, c)| *o == op && c == "SingleHashAggregateStream[0]")
            {
                return Err("missing aggregate boundary event".into());
            }
        }
        println!(
            "{}",
            json!({"kind":"tiny_visibility","measurement":false,"events":*events})
        );
    }
    println!(
        "{}",
        json!({"kind":"boundary_result","outcome":"correct","shape":args[0],"groups":groups})
    );
    Ok(())
}
fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("boundary failed: {e}");
            std::process::ExitCode::from(4)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn malformed_result_is_rejected() {
        let b = RecordBatch::try_new(
            Arc::new(Schema::new(vec![
                Field::new("key", DataType::Int64, false),
                Field::new("count", DataType::Int64, false),
            ])),
            vec![
                Arc::new(Int64Array::from(vec![0, 1])),
                Arc::new(Int64Array::from(vec![2, 1])),
            ],
        )
        .unwrap();
        assert!(validate(&[b], Shape::Anchor, 4, 2).is_err());
    }
}
