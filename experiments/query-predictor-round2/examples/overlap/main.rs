//! Trace table replacement on a pinned single-partition Int64 COUNT plan.
#![deny(unsafe_code)]
mod events;
#[allow(dead_code)]
#[path = "../../../query-predictor/src/predictor.rs"]
mod predictor;

use datafusion::{
    arrow::{
        array::{Array, Int64Array},
        datatypes::{DataType, Field, Schema},
        record_batch::RecordBatch,
    },
    common::{DataFusionError, Result as EngineResult},
    datasource::MemTable,
    execution::{
        disk_manager::{DiskManagerBuilder, DiskManagerMode},
        memory_pool::{GreedyMemoryPool, MemoryLimit, MemoryPool, MemoryReservation},
        runtime_env::RuntimeEnvBuilder,
    },
    physical_plan::{
        self, ExecutionPlan, ExecutionPlanProperties,
        aggregates::{AggregateExec, AggregateMode},
    },
    prelude::{SessionConfig, SessionContext},
};
use predictor::{Estimate, Forecast, Input};
use savu::admit_with_completion;
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    convert::Infallible,
    env, fmt, fs,
    sync::{Arc, Mutex},
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Job {
    input: Input,
    groups: u64,
    first: u64,
}

fn base(i: &Input) -> Result<Estimate> {
    predictor::predict(vec![i.clone()])?;
    if i.budget_pct != 100 || i.strict || !cfg!(all(target_arch = "x86_64", target_os = "linux")) {
        return Err("unsupported policy or target".into());
    }
    let Forecast::Estimated(e) = predictor::forecast(i) else {
        return Err("unsupported plan".into());
    };
    if e.group_cap < 65536 {
        return Err("outside large-table model".into());
    }
    Ok(e)
}

// The worker grants the dimensions-only estimate. Neither order nor realized
// distinct count is available here. The fixed allowance remains empirical.
fn grant(i: &Input) -> Result<Estimate> {
    let mut e = base(i)?;
    let cap = e.group_cap;
    let b = (8 * cap).div_ceil(7).next_power_of_two() / 2;
    let result = 8 * (cap.next_power_of_two() + 2 * (cap - 1));
    e.stable = e.stable - e.result_capacity + result;
    e.engine_pool = e.engine_pool - e.result_capacity + result;
    e.result_capacity = result;
    e.overlap = e.overlap - 8 * b + 16 * (7 * b / 8 - 1);
    let batches = i.rows.div_ceil(i.batch_rows);
    let meta = 240 * batches + 40 * batches.max(4).next_power_of_two();
    e.work = e.input + e.stable.max(e.overlap) + e.scratch + e.allowance + meta;
    e.total = e.work + e.response_bound;
    e.budget = e.total;
    Ok(e)
}

impl Job {
    fn validate(&self) -> Result<()> {
        let n = self.input.batch_rows;
        if self.groups < 65536
            || self.groups > self.input.domain.unwrap_or(self.input.rows)
            || self.groups > self.input.rows
            || self.groups * 8 != self.input.rows
            || self.first < n / 8
            || self.first > n / 4
        {
            return Err("invalid histogram".into());
        }
        Ok(())
    }
    // Turn the first D runs of eight equal keys into eight runs of D keys.
    // The second batch ends beyond this prefix, so all later histories agree.
    fn key(&self, r: u64) -> i64 {
        (if r < 8 * self.first {
            r % self.first
        } else {
            r / 8
        }) as i64
    }
}

#[derive(Debug)]
struct Pool {
    inner: GreedyMemoryPool,
    readings: Mutex<Vec<(usize, usize)>>,
}
impl fmt::Display for Pool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("overlap")
    }
}
impl MemoryPool for Pool {
    fn name(&self) -> &str {
        "overlap"
    }
    fn memory_limit(&self) -> MemoryLimit {
        self.inner.memory_limit()
    }
    fn reserved(&self) -> usize {
        self.inner.reserved()
    }
    fn shrink(&self, r: &MemoryReservation, n: usize) {
        self.inner.shrink(r, n)
    }
    fn grow(&self, _: &MemoryReservation, _: usize) {
        panic!("infallible growth")
    }
    fn try_grow(&self, r: &MemoryReservation, n: usize) -> EngineResult<()> {
        if n > 0 && r.consumer().name() != "SingleHashAggregateStream[0]" {
            return Err(DataFusionError::Plan("unknown consumer".into()));
        }
        self.inner.try_grow(r, n)?;
        if n > 0 {
            self.readings
                .lock()
                .unwrap()
                .push((events::seq(), self.reserved()));
        }
        Ok(())
    }
}

async fn execute(j: &Job, pool: Arc<Pool>, arrivals: &mut Vec<u64>) -> Result<Vec<RecordBatch>> {
    let i = &j.input;
    let runtime = RuntimeEnvBuilder::new()
        .with_memory_pool(pool)
        .with_disk_manager_builder(
            DiskManagerBuilder::default().with_mode(DiskManagerMode::Disabled),
        )
        .build_arc()?;
    let ctx = SessionContext::new_with_config_rt(
        SessionConfig::new()
            .with_target_partitions(1)
            .with_batch_size(i.rows as usize),
        runtime,
    );
    let schema = Arc::new(Schema::new(vec![Field::new("key", DataType::Int64, false)]));
    let mut input = Vec::new();
    let mut seen = 0;
    for start in (0..i.rows).step_by(i.batch_rows as usize) {
        let keys: Vec<_> = (start..i.rows.min(start + i.batch_rows))
            .map(|r| j.key(r))
            .collect();
        for &key in &keys {
            if key as u64 > seen {
                return Err("out of order".into());
            }
            seen += u64::from(key as u64 == seen);
        }
        arrivals.push(seen);
        input.push(RecordBatch::try_new(
            schema.clone(),
            vec![Arc::new(Int64Array::from(keys))],
        )?);
    }
    ctx.register_table("t", Arc::new(MemTable::try_new(schema, vec![input])?))?;
    let plan = ctx
        .sql(predictor::SQL)
        .await?
        .create_physical_plan()
        .await?;
    let root = if plan.name() == "ProjectionExec" && plan.children().len() == 1 {
        plan.children()[0].as_ref()
    } else {
        plan.as_ref()
    };
    let agg = root
        .downcast_ref::<AggregateExec>()
        .ok_or("missing aggregate")?;
    if agg.mode() != &AggregateMode::Single
        || agg.group_expr().expr().len() != 1
        || agg.aggr_expr().len() != 1
        || agg.children().len() != 1
        || agg.children()[0].name() != "DataSourceExec"
        || !agg.children()[0].children().is_empty()
        || plan.output_partitioning().partition_count() != 1
    {
        return Err("unexpected plan".into());
    }
    Ok(physical_plan::collect(plan, ctx.task_ctx()).await?)
}

fn columns(results: &[RecordBatch], groups: u64) -> Result<[&Int64Array; 2]> {
    let [batch] = results else {
        return Err("expected one output".into());
    };
    if batch.num_columns() != 2 || batch.num_rows() != groups as usize {
        return Err("bad shape".into());
    }
    let col = |idx| -> Result<&Int64Array> {
        let a = batch
            .column(idx)
            .as_any()
            .downcast_ref::<Int64Array>()
            .ok_or("bad output type")?;
        if a.null_count() != 0 || a.values().inner().ptr_offset() != 0 {
            return Err("null or sliced".into());
        }
        Ok(a)
    };
    Ok([col(0)?, col(1)?])
}

fn encode([keys, counts]: [&Int64Array; 2]) -> Result<Vec<u8>> {
    let mut body = vec![0; keys.len() * 16];
    for (&k, &c) in keys.values().iter().zip(counts.values()) {
        if k < 0 || k as usize >= keys.len() || c != 8 {
            return Err("wrong result".into());
        }
        let offset = k as usize * 16;
        if body[offset + 8] != 0 {
            return Err("duplicate".into());
        }
        body[offset..offset + 8].copy_from_slice(&k.to_le_bytes());
        body[offset + 8..offset + 16].copy_from_slice(&c.to_le_bytes());
    }
    Ok(body)
}

fn isolation(limit: u64) -> Result<Value> {
    let path = savu::cgroup::read().map_err(|e| format!("{e:?}"))?.cgroup;
    let number = |name| -> Result<u64> { Ok(fs::read_to_string(path.join(name))?.trim().parse()?) };
    let max = number("memory.max")?;
    let swap = number("memory.swap.max")?;
    let peak = number("memory.peak")?;
    let events = fs::read_to_string(path.join("memory.events"))?;
    if max != limit || swap != 0 || peak == 0 || !events.lines().any(|v| v == "oom_kill 0") {
        return Err("wrong isolation or kill".into());
    }
    Ok(json!({"max":max,"swap_max":swap,"peak":peak,"oom_kill":0}))
}

fn run(j: Job) -> Result<Value> {
    let e = grant(&j.input)?;
    j.validate()?;
    let limit = Forecast::Estimated(e.clone()).physical_limit();
    isolation(limit)?;
    let n = j.input.rows.div_ceil(j.input.batch_rows) as usize;
    let mut arrivals = Vec::with_capacity(n);
    let readings = Mutex::new(Vec::with_capacity(n));
    let host: Arc<dyn MemoryPool> = Arc::new(GreedyMemoryPool::new(e.budget as usize));
    events::start();
    let (permit, finish) = admit_with_completion(
        &host,
        "overlap",
        e.work as usize,
        e.response_bound as usize,
        || Ok::<_, Infallible>(()),
    )?;
    let pool = Arc::new(Pool {
        inner: GreedyMemoryPool::new(permit.reserved()),
        readings,
    });
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let results = rt.block_on(execute(&j, pool.clone(), &mut arrivals))?;
    if pool.reserved() != 0 {
        return Err("engine leak".into());
    }
    let cols = columns(&results, j.groups)?;
    let addresses = cols.map(|a| a.values().inner().as_ptr().addr());
    let [key_bytes, count_bytes] = cols.map(|a| a.values().inner().capacity());
    let mark = events::seq();
    let work_peak = events::peak();
    let reply = finish
        .build(|| encode(cols))
        .map_err(|e| format!("encode: {e:?}"))?;
    let response_bytes = reply.get().len();
    let callbacks = std::mem::take(&mut *pool.readings.lock().unwrap());
    drop((results, rt, pool, permit));
    if host.reserved() != e.response_bound as usize {
        return Err("missing response grant".into());
    }
    drop(reply);
    let total_peak = events::peak();
    let log = events::finish(mark, addresses)?;
    let (ticks, reservations): (Vec<_>, Vec<_>) = callbacks.into_iter().unzip();
    let trace = json!({"arrivals":arrivals,"reservations":reservations,"ticks":ticks,
        "work_peak":work_peak,"total_peak":total_peak,"response_bytes":response_bytes,
        "final_reserved":host.reserved(),"key_bytes":key_bytes,"count_bytes":count_bytes,
        "mark":mark,"log":log});
    Ok(json!({"trace":trace,"grant":e,"isolation":isolation(limit)?}))
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let value = match args.as_slice() {
        [cmd, raw] if cmd == "forecast" => json!(base(&serde_json::from_str(raw)?)?),
        [cmd, raw] if cmd == "trace" => run(serde_json::from_str(raw)?)?,
        _ => return Err("expected forecast INPUT or trace JOB".into()),
    };
    println!("{value}");
    Ok(())
}

#[test]
fn tiny_plan_and_histogram() {
    for first in [128, 191, 256] {
        let j = Job {
            input: Input {
                id: "tiny".into(),
                shape: "int64_count".into(),
                rows: 10240,
                batch_rows: 1024,
                domain: Some(1280),
                budget_pct: 100,
                strict: false,
            },
            groups: 1280,
            first,
        };
        let pool = Arc::new(Pool {
            inner: GreedyMemoryPool::new(1 << 20),
            readings: Mutex::new(Vec::new()),
        });
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let mut a = Vec::new();
        let r = rt.block_on(execute(&j, pool, &mut a)).unwrap();
        assert_eq!(&a[..2], &[first, 256]);
        assert_eq!(encode(columns(&r, 1280).unwrap()).unwrap().len(), 1280 * 16);
    }
}
