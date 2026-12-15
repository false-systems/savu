use crate::{
    Result,
    observer::{Kernel, Sampler, Window},
    predictor::{Estimate, Forecast, Input, SQL},
};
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
use savu::{AdmissionError, admit_with_completion};
use serde::{Deserialize, Serialize};
use std::{
    any::Any,
    convert::Infallible,
    fmt,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering::SeqCst},
    },
    time::Instant,
};

#[derive(Debug, Deserialize, Serialize, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub enum Order {
    Cyclic,
    Sorted,
    Hot,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Fixture {
    pub id: String,
    pub groups: u64,
    pub order: Order,
}

impl Fixture {
    pub fn validate(&self, input: &Input) -> Result<()> {
        if self.id != input.id
            || self.groups == 0
            || self.groups > input.rows.min(input.domain.unwrap_or(input.rows))
        {
            return Err(format!("invalid fixture or broken domain promise: {}", self.id).into());
        }
        Ok(())
    }
    fn key(&self, row: u64, rows: u64) -> i64 {
        let g = self.groups;
        let key = match self.order {
            Order::Cyclic => row % g,
            Order::Sorted => row * g / rows,
            Order::Hot => {
                if row < g {
                    row
                } else {
                    0
                }
            }
        };
        key as i64
    }
    fn expected(&self, k: u64, rows: u64) -> u64 {
        let g = self.groups;
        match self.order {
            Order::Cyclic => rows / g + u64::from(k < rows % g),
            Order::Sorted => ((k + 1) * rows).div_ceil(g) - (k * rows).div_ceil(g),
            Order::Hot => {
                if k == 0 {
                    rows - g + 1
                } else {
                    1
                }
            }
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Metrics {
    pub work_peak: u64,
    pub allocator_peak: u64,
    pub engine_peak: u64,
    pub result_capacity: u64,
    pub response_bytes: u64,
    pub result_held: i64,
    pub response_held: i64,
    pub after_drop: i64,
    pub kernel: Option<Kernel>,
    pub elapsed_us: u64,
    pub verified_groups: u64,
    pub final_reserved: usize,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Outcome {
    Unsupported,
    StrictRefusal,
    BudgetRefusal,
    Complete(Metrics),
    Failed(String),
}

// The plan has one partition. Observe the reported reservation after every
// successful growth. Its limit is inside the prepaid work allowance.
#[derive(Debug)]
struct Pool {
    inner: GreedyMemoryPool,
    peak: AtomicUsize,
}
impl fmt::Display for Pool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.inner.fmt(f)
    }
}
impl MemoryPool for Pool {
    fn name(&self) -> &str {
        "predictor"
    }
    fn memory_limit(&self) -> MemoryLimit {
        self.inner.memory_limit()
    }
    fn reserved(&self) -> usize {
        self.inner.reserved()
    }
    fn shrink(&self, r: &MemoryReservation, n: usize) {
        self.inner.shrink(r, n);
    }
    fn grow(&self, _: &MemoryReservation, _: usize) {
        panic!("unexpected infallible growth");
    }
    fn try_grow(&self, r: &MemoryReservation, n: usize) -> EngineResult<()> {
        if n != 0 && r.consumer().name() != "SingleHashAggregateStream[0]" {
            return Err(DataFusionError::Plan("unexpected consumer".into()));
        }
        self.inner.try_grow(r, n)?;
        self.peak.fetch_max(self.reserved(), SeqCst);
        Ok(())
    }
}

async fn execute(input: &Input, fixture: &Fixture, pool: Arc<Pool>) -> Result<Vec<RecordBatch>> {
    let runtime = RuntimeEnvBuilder::new()
        .with_memory_pool(pool)
        .with_disk_manager_builder(
            DiskManagerBuilder::default().with_mode(DiskManagerMode::Disabled),
        )
        .build_arc()?;
    let ctx = SessionContext::new_with_config_rt(
        SessionConfig::new()
            .with_target_partitions(1)
            .with_batch_size(input.rows as usize),
        runtime,
    );
    let schema = Arc::new(Schema::new(vec![Field::new("key", DataType::Int64, false)]));
    let mut batches = Vec::new();
    for start in (0..input.rows).step_by(input.batch_rows as usize) {
        let keys: Vec<i64> = (start..input.rows.min(start + input.batch_rows))
            .map(|r| fixture.key(r, input.rows))
            .collect();
        batches.push(RecordBatch::try_new(
            schema.clone(),
            vec![Arc::new(Int64Array::from(keys))],
        )?);
    }
    ctx.register_table("t", Arc::new(MemTable::try_new(schema, vec![batches])?))?;
    let plan = ctx.sql(SQL).await?.create_physical_plan().await?;
    check_plan(plan.as_ref())?;
    Ok(physical_plan::collect(plan, ctx.task_ctx()).await?)
}

fn check_plan(plan: &dyn ExecutionPlan) -> Result<()> {
    let root = if plan.name() == "ProjectionExec" && plan.children().len() == 1 {
        plan.children()[0].as_ref()
    } else {
        plan
    };
    let agg = (root as &dyn Any)
        .downcast_ref::<AggregateExec>()
        .ok_or("expected aggregate")?;
    let children = agg.children();
    if agg.mode() != &AggregateMode::Single
        || agg.group_expr().expr().len() != 1
        || agg.aggr_expr().len() != 1
        || children.len() != 1
        || children[0].name() != "DataSourceExec"
        || !children[0].children().is_empty()
        || plan.output_partitioning().partition_count() != 1
    {
        return Err("unsupported aggregate or scan path".into());
    }
    Ok(())
}

// The wire representation is indexed by key, so a zero count marks an
// unwritten slot. Check every group without another per-group allocation.
fn encode(batches: &[RecordBatch], f: &Fixture, rows: u64) -> Result<Vec<u8>> {
    let mut body = vec![0; f.groups as usize * 16];
    let mut written = 0;
    for batch in batches {
        let column = |i| {
            batch
                .column(i)
                .as_any()
                .downcast_ref::<Int64Array>()
                .ok_or("wrong output type")
        };
        let (keys, counts) = (column(0)?, column(1)?);
        if batch.num_columns() != 2 || keys.null_count() != 0 || counts.null_count() != 0 {
            return Err("unexpected schema or null output".into());
        }
        for (&key, &count) in keys.values().iter().zip(counts.values()) {
            let k = u64::try_from(key)?;
            if k >= f.groups || count <= 0 || count as u64 != f.expected(k, rows) {
                return Err("incorrect key or count".into());
            }
            let start = k as usize * 16;
            let pair = &mut body[start..start + 16];
            if pair[8..] != [0; 8] {
                return Err("duplicate key".into());
            }
            pair[..8].copy_from_slice(&key.to_le_bytes());
            pair[8..].copy_from_slice(&count.to_le_bytes());
            written += 1;
        }
    }
    if written != f.groups {
        return Err("missing key".into());
    }
    Ok(body)
}

pub fn run(input: &Input, f: &Fixture) -> Result<Outcome> {
    f.validate(input)?;
    let Forecast::Estimated(e) = crate::predictor::forecast(input) else {
        return Ok(Outcome::Unsupported);
    };
    if input.strict {
        return Ok(Outcome::StrictRefusal);
    }
    measure(input, f, &e)
}

fn measure(input: &Input, f: &Fixture, e: &Estimate) -> Result<Outcome> {
    let host: Arc<dyn MemoryPool> = Arc::new(GreedyMemoryPool::new(e.budget as usize));
    let window = Window::start();
    let start = Instant::now();
    let (permit, finish) = match admit_with_completion(
        &host,
        "group by",
        e.work as usize,
        e.response_bound as usize,
        || Ok::<_, Infallible>(()),
    ) {
        Ok(pair) => pair,
        Err(AdmissionError::Reservation(_)) if host.reserved() == 0 => {
            return Ok(Outcome::BudgetRefusal);
        }
        Err(err) => return Err(err.into()),
    };
    let sampler = Sampler::start();
    let pool = Arc::new(Pool {
        inner: GreedyMemoryPool::new(permit.reserved()),
        peak: AtomicUsize::new(0),
    });
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let batches = runtime.block_on(execute(input, f, pool.clone()))?;
    let engine_peak = pool.peak.load(SeqCst) as u64;
    if pool.reserved() != 0 || engine_peak == 0 {
        return Err("missing engine growth or leaked reservation".into());
    }
    let result_capacity = batches
        .iter()
        .flat_map(|b| b.columns())
        .map(|c| c.get_buffer_memory_size() as u64)
        .sum();
    let result_held = window.live();
    let work_peak = window.peak();
    let response = finish
        .build(|| encode(&batches, f, input.rows))
        .map_err(|e| format!("encoding: {e:?}"))?;
    let response_bytes = response.get().len() as u64;
    drop(batches);
    drop(runtime);
    drop(pool);
    drop(permit);
    if host.reserved() as u64 != e.response_bound {
        return Err("response lost its grant".into());
    }
    let response_held = window.live();
    drop(response);
    let elapsed_us = start.elapsed().as_micros() as u64;
    let kernel = sampler.and_then(Sampler::finish);
    let after_drop = window.live();
    let allocator_peak = window.peak();
    Ok(Outcome::Complete(Metrics {
        work_peak,
        allocator_peak,
        engine_peak,
        result_capacity,
        response_bytes,
        result_held,
        response_held,
        after_drop,
        kernel,
        elapsed_us,
        verified_groups: f.groups,
        final_reserved: host.reserved(),
    }))
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Trial {
    pub id: String,
    pub isolation: Option<crate::observer::Isolation>,
    pub outcome: Outcome,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn run_tiny_unmeasured_plans_and_reject_bad_output() {
        let i = Input {
            id: "tiny".into(),
            rows: 203,
            batch_rows: 1024,
            shape: "int64_count".into(),
            domain: Some(19),
            strict: false,
            budget_pct: 100,
        };
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        for order in [Order::Cyclic, Order::Sorted, Order::Hot] {
            let f = Fixture {
                id: i.id.clone(),
                groups: 19,
                order,
            };
            f.validate(&i).unwrap();
            let pool = Arc::new(Pool {
                inner: GreedyMemoryPool::new(1 << 20),
                peak: AtomicUsize::new(0),
            });
            let mut rows = rt.block_on(execute(&i, &f, pool)).unwrap();
            assert_eq!(encode(&rows, &f, i.rows).unwrap().len(), 19 * 16);
            rows.push(rows[0].clone());
            assert!(encode(&rows, &f, i.rows).is_err());
            assert!(Fixture { groups: 20, ..f }.validate(&i).is_err());
        }
    }
}
