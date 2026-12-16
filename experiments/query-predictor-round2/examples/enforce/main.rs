//! Exercise admission against an independently supplied finite host budget.
#![deny(unsafe_code)]
#[cfg(all(target_os = "linux", target_env = "gnu"))]
mod arenas;
mod handoff;
#[allow(dead_code)]
#[path = "../../../query-predictor/src/observer.rs"]
mod observer;
mod parallel;
mod phases;
mod policy;
#[allow(dead_code)]
#[path = "../../../query-predictor/src/predictor.rs"]
mod predictor;
mod retention;
mod wave;

use datafusion::execution::memory_pool::{GreedyMemoryPool, MemoryLimit, MemoryPool};
use policy::Plan;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{env, sync::Arc};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Order {
    Eight,
    LastNew,
    LastDuplicate,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Job {
    input: predictor::Input,
    budget: u64,
    order: Order,
    handoff: Option<Scenario>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Scenario {
    Wave(wave::Setup),
    Race(handoff::Setup),
    Retention(retention::Setup),
    Pair(parallel::Setup),
    Sustained(parallel::sustained::Setup),
}

#[derive(Default, Serialize)]
struct Steps {
    #[serde(skip)]
    phases: Option<Arc<phases::Trace>>,
    factory: usize,
    rows: u64,
    executions: usize,
    encodes: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    timing: Option<parallel::Timing>,
}

#[allow(dead_code)]
mod sql {
    // Reuse the frozen single-aggregate plan guard and pool observer.
    include!("../../../query-predictor/src/runner.rs");
    use crate::{Job, Steps};

    pub(super) struct Output {
        batches: Vec<RecordBatch>,
        pub(super) engine_peak: usize,
        pub(super) engine_limit: usize,
        pub(super) key_bytes: usize,
        pub(super) count_bytes: usize,
    }

    // LastNew and LastDuplicate have identical key frequencies and differ
    // only by swapping the final two rows. The last key occurs exactly once.
    fn key(j: &Job, r: u64) -> i64 {
        let n = j.input.rows;
        if r < n - 8 || matches!(j.order, crate::Order::Eight) {
            return (r / 8) as i64;
        }
        let last = if matches!(j.order, crate::Order::LastNew) {
            n - 1
        } else {
            n - 2
        };
        if r == last { (n / 8 - 1) as i64 } else { 0 }
    }

    pub(super) fn query(j: &Job, limit: usize, steps: &mut Steps) -> Result<Output> {
        let i = &j.input;
        if !i.rows.is_multiple_of(8) || i.domain.is_some_and(|m| m < i.rows / 8) {
            return Err("fixture violates declared constraints".into());
        }
        let pool = Arc::new(Pool {
            inner: GreedyMemoryPool::new(limit),
            peak: AtomicUsize::new(0),
        });
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?;
        let batches = rt.block_on(async {
            let runtime = RuntimeEnvBuilder::new()
                .with_memory_pool(pool.clone())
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
            for start in (0..i.rows).step_by(i.batch_rows as usize) {
                let keys: Vec<i64> = (start..i.rows.min(start + i.batch_rows))
                    .map(|r| key(j, r))
                    .collect();
                steps.rows += keys.len() as u64;
                input.push(RecordBatch::try_new(
                    schema.clone(),
                    vec![Arc::new(Int64Array::from(keys))],
                )?);
            }
            ctx.register_table("t", Arc::new(MemTable::try_new(schema, vec![input])?))?;
            let plan = ctx.sql(SQL).await?.create_physical_plan().await?;
            check_plan(plan.as_ref())?;
            let plan = if let Some(trace) = &steps.phases {
                trace.stage("planned")?;
                crate::phases::instrument(plan, trace.clone(), pool.clone(), i.batch_rows as usize)?
            } else {
                plan
            };
            steps.executions += 1;
            let task = ctx.task_ctx();
            if let Some(timing) = &mut steps.timing {
                timing.begin()?;
            }
            let batches = physical_plan::collect(plan, task).await?;
            if let Some(timing) = &mut steps.timing {
                timing.end()?;
            }
            if let Some(trace) = &steps.phases {
                trace.stage("collected")?;
            }
            Ok::<_, Box<dyn std::error::Error>>(batches)
        })?;
        let [batch] = batches.as_slice() else {
            return Err("unexpected batch count".into());
        };
        if batch.num_columns() != 2 || batch.num_rows() as u64 != i.rows / 8 || pool.reserved() != 0
        {
            return Err("unexpected shape or engine balance".into());
        }
        let bytes = |index| -> Result<usize> {
            let a = batch
                .column(index)
                .as_any()
                .downcast_ref::<Int64Array>()
                .ok_or("wrong output type")?;
            if a.null_count() != 0 || a.values().inner().ptr_offset() != 0 {
                return Err("invalid buffer".into());
            }
            Ok(a.values().inner().capacity())
        };
        let (key_bytes, count_bytes) = (bytes(0)?, bytes(1)?);
        let MemoryLimit::Finite(engine_limit) = pool.memory_limit() else {
            return Err("unlimited engine".into());
        };
        Ok(Output {
            batches,
            key_bytes,
            count_bytes,
            engine_limit,
            engine_peak: pool.peak.load(SeqCst),
        })
    }

    pub(super) fn response(o: &Output, order: crate::Order) -> Result<Vec<u8>> {
        let batch = &o.batches[0];
        let col = |index| {
            batch
                .column(index)
                .as_any()
                .downcast_ref::<Int64Array>()
                .unwrap()
        };
        let mut body = vec![0; batch.num_rows() * 16];
        for (&key, &count) in col(0).values().iter().zip(col(1).values()) {
            let k = usize::try_from(key)?;
            if k >= batch.num_rows() {
                return Err("key outside fixture".into());
            }
            let want = match order {
                crate::Order::Eight => 8,
                _ if k == 0 => 15,
                _ if k + 1 == batch.num_rows() => 1,
                _ => 8,
            };
            let pair = &mut body[k * 16..k * 16 + 16];
            if count != want || pair[8] != 0 {
                return Err("bad count or duplicate key".into());
            }
            pair[..8].copy_from_slice(&key.to_le_bytes());
            pair[8..].copy_from_slice(&count.to_le_bytes());
        }
        Ok(body)
    }
}

type Reply = Arc<savu::Admitted<Vec<u8>>>;

#[derive(Serialize)]
struct Attempt {
    steps: Steps,
    outcome: &'static str,
    #[serde(flatten)]
    completion: Option<Completion>,
    #[serde(skip)]
    reply: Option<Reply>,
}

#[derive(Serialize)]
struct Completion {
    at_factory: usize,
    at_output: usize,
    at_encode: usize,
    work_grant: usize,
    response_grant: usize,
    response_bytes: usize,
    engine_limit: usize,
    engine_peak: usize,
    key_bytes: usize,
    count_bytes: usize,
    work_peak: u64,
}

// The host is the sole admission authority. The held snapshot is a check
// after admission, valid for schedules with room for at most one winner.
fn execute(
    j: &Job,
    host: &Arc<dyn MemoryPool>,
    plan: &Plan,
    held: usize,
    w: &observer::Window,
) -> Result<Attempt> {
    execute_with(j, host, plan, held, w, Steps::default(), || Ok(()))
}

// A parallel pair meets after both individual grants have succeeded.
// The expected prior charge includes the peer's full grant at that point.
fn execute_with(
    j: &Job,
    host: &Arc<dyn MemoryPool>,
    plan: &Plan,
    held: usize,
    w: &observer::Window,
    mut steps: Steps,
    on_admission: impl FnOnce() -> Result<()>,
) -> Result<Attempt> {
    let mut at_factory = 0;
    let admission = plan.admit(host, |limit| {
        steps.factory += 1;
        on_admission()?;
        at_factory = host.reserved();
        if at_factory != held + plan.total() {
            return Err("query began without full grant".into());
        }
        if let Some(trace) = &steps.phases {
            trace.stage("admitted")?;
        }
        sql::query(j, limit, &mut steps)
    });
    let (work, finish) = match admission {
        Ok(pair) => pair,
        Err(savu::AdmissionError::Reservation(_)) => {
            return Ok(Attempt {
                steps,
                outcome: "refused",
                completion: None,
                reply: None,
            });
        }
        Err(err) => return Err(format!("admission or execution failed: {err}").into()),
    };
    let work_peak = w.peak();
    if let Some(trace) = &steps.phases {
        trace.stage("output")?;
    }
    let at_output = host.reserved();
    let work_bytes = work.reserved();
    let output = work.get();
    let engine = (output.engine_limit, output.engine_peak);
    let buffers = (output.key_bytes, output.count_bytes);
    let reply = finish
        .build(|| {
            steps.encodes += 1;
            sql::response(output, j.order)
        })
        .map_err(|e| format!("encoding: {e:?}"))?;
    if let Some(trace) = &steps.phases {
        trace.stage("encoded")?;
        trace.before_drop()?;
    }
    let at_encode = host.reserved();
    drop(work);
    if let Some(trace) = &steps.phases {
        trace.stage("work_dropped")?;
    }
    let client = Arc::new(reply);
    let alias = client.clone();
    drop(client);
    Ok(Attempt {
        steps,
        outcome: "complete",
        completion: Some(Completion {
            at_factory,
            at_output,
            at_encode,
            work_grant: work_bytes,
            response_grant: alias.reserved(),
            response_bytes: alias.get().len(),
            engine_limit: engine.0,
            engine_peak: engine.1,
            key_bytes: buffers.0,
            count_bytes: buffers.1,
            work_peak,
        }),
        reply: Some(alias),
    })
}

fn run(j: &Job) -> Result<Value> {
    let host: Arc<dyn MemoryPool> = Arc::new(GreedyMemoryPool::new(j.budget as usize));
    let MemoryLimit::Finite(host_limit) = host.memory_limit() else {
        return Err("unlimited host".into());
    };
    let steps = Steps::default();
    let plan = match Plan::estimate(&j.input) {
        Ok(p) => p,
        Err(reason) => {
            return Ok(
                json!({"host_limit":host_limit,"outcome":reason,"steps":steps,"final_reserved":host.reserved()}),
            );
        }
    };
    let w = observer::Window::start();
    let mut attempt = execute(j, &host, &plan, 0, &w)?;
    let held = host.reserved();
    drop(attempt.reply.take());
    let total_peak = w.peak();
    let mut value = serde_json::to_value(&attempt)?;
    value["host_limit"] = json!(host_limit);
    value["plan"] = json!(plan);
    if attempt.completion.is_some() {
        value["held"] = json!(held);
        value["total_peak"] = json!(total_peak);
    }
    value["final_reserved"] = json!(host.reserved());
    Ok(value)
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let value = match args.as_slice() {
        [cmd, raw] if cmd == "forecast" => match Plan::estimate(&serde_json::from_str(raw)?) {
            Ok(plan) => json!({"classification":"estimated","plan":plan}),
            Err(reason) => json!({"refused":reason}),
        },
        #[cfg(all(target_os = "linux", target_env = "gnu"))]
        [cmd, raw, setting] if cmd == "measure" => return arenas::launch(raw, setting),
        [cmd, raw] if cmd == "trace" || cmd == "arena-trace" => {
            #[cfg(not(all(target_os = "linux", target_env = "gnu")))]
            if cmd == "arena-trace" {
                return Err("arena study requires Linux with glibc".into());
            }
            let job: Job = serde_json::from_str(raw)?;
            if job.budget > 2 << 30 {
                return Err("budget outside study".into());
            }
            let limit = (64 << 20) + job.budget.div_ceil(65536) * 65536;
            if !observer::Isolation::read()?.valid(limit) {
                return Err("unexpected isolation".into());
            }
            let mut result = match &job.handoff {
                Some(Scenario::Wave(setup)) => wave::run(&job, setup)?,
                Some(Scenario::Race(setup)) => handoff::run(&job, setup)?,
                Some(Scenario::Retention(setup)) => retention::run(&job, setup)?,
                Some(Scenario::Pair(setup)) => parallel::run(&job, setup)?,
                Some(Scenario::Sustained(setup)) => parallel::sustained::run(&job, setup)?,
                None => run(&job)?,
            };
            result["isolation"] = json!(observer::Isolation::read()?);
            #[cfg(all(target_os = "linux", target_env = "gnu"))]
            if cmd == "arena-trace" {
                result["allocator"] = arenas::report()?;
            }
            result
        }
        _ => return Err("expected forecast INPUT, trace JOB or measure JOB SETTING".into()),
    };
    println!("{value}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tiny_histogram_and_finite_engine() {
        let mut job = Job {
            input: predictor::Input {
                id: "tiny".into(),
                shape: "int64_count".into(),
                rows: 8192,
                batch_rows: 2048,
                domain: Some(1024),
                budget_pct: 100,
                strict: false,
            },
            order: Order::LastNew,
            budget: 0,
            handoff: None,
        };
        let mut steps = Steps::default();
        let left = sql::query(&job, 1 << 20, &mut steps).unwrap();
        job.order = Order::LastDuplicate;
        let right = sql::query(&job, 1 << 20, &mut steps).unwrap();
        assert_eq!(
            sql::response(&left, Order::LastNew).unwrap(),
            sql::response(&right, job.order).unwrap()
        );
        assert!(sql::query(&job, 1, &mut steps).is_err());
    }
}
