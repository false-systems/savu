use crate::{Job, Mode};
use datafusion_datasource::{memory::MemorySourceConfig, source::DataSourceExec};
use std::sync::{Mutex, Weak};

type Witness = Weak<dyn Array>;

#[derive(Debug, Serialize)]
struct Reading {
    stage: &'static str,
    live: i64,
    high_water: u64,
    min_refs: usize,
    max_refs: usize,
}

fn reading(stage: &'static str, w: &Window, refs: &[Witness]) -> Reading {
    let (min_refs, max_refs) = refs
        .iter()
        .map(Weak::strong_count)
        .fold((usize::MAX, 0), |(lo, hi), n| (lo.min(n), hi.max(n)));
    Reading {
        stage,
        live: w.live(),
        high_water: w.peak(),
        min_refs,
        max_refs,
    }
}

// Capture the first successful growth callback that sees each new high.
// A callback can trail the allocating event. It is not a stack trace.
#[derive(Debug, Serialize)]
struct Growth {
    requests: usize,
    witness: Option<Reading>,
    reserved: usize,
}

struct Watch {
    pool: Pool,
    window: Arc<Window>,
    sentinels: [Witness; 3],
    growth: Mutex<Growth>,
}
impl fmt::Debug for Watch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.pool.fmt(f)
    }
}
impl fmt::Display for Watch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.pool, f)
    }
}
impl MemoryPool for Watch {
    fn name(&self) -> &str {
        self.pool.name()
    }
    fn memory_limit(&self) -> MemoryLimit {
        self.pool.memory_limit()
    }
    fn reserved(&self) -> usize {
        self.pool.reserved()
    }
    fn shrink(&self, r: &MemoryReservation, n: usize) {
        self.pool.shrink(r, n)
    }
    fn grow(&self, r: &MemoryReservation, n: usize) {
        self.pool.grow(r, n)
    }
    fn try_grow(&self, r: &MemoryReservation, n: usize) -> EngineResult<()> {
        self.pool.try_grow(r, n)?;
        if n > 0 {
            let mut g = self.growth.lock().unwrap();
            g.requests += 1;
            if g.witness
                .as_ref()
                .is_none_or(|last| last.high_water < self.window.peak())
            {
                g.witness = Some(reading("growth_callback", &self.window, &self.sentinels));
                g.reserved = self.reserved();
            }
        }
        Ok(())
    }
}

fn shares(batches: &[RecordBatch], refs: &[Witness]) -> bool {
    batches.len() == refs.len()
        && batches.iter().zip(refs).all(|(batch, w)| {
            batch.num_columns() == 1 && w.ptr_eq(&Arc::downgrade(batch.column(0)))
        })
}

fn source(plan: &dyn ExecutionPlan) -> Result<&Vec<RecordBatch>> {
    let mut node = plan;
    while let Some(child) = node.children().into_iter().next() {
        node = child.as_ref();
    }
    let scan = node
        .downcast_ref::<DataSourceExec>()
        .ok_or("missing scan")?;
    let memory = scan
        .data_source()
        .downcast_ref::<MemorySourceConfig>()
        .ok_or("missing memory source")?;
    let [partition] = memory.partitions() else {
        return Err("unexpected partitions".into());
    };
    Ok(partition)
}

#[derive(Serialize, Debug)]
pub(super) struct Trace {
    stages: Vec<Reading>,
    built_bytes: i64,
    copy_bytes: i64,
    copy_remaining: i64,
    batch_capacity: usize,
    plan_capacity: usize,
    clone_delta: i64,
    drop_delta: i64,
    growth: Growth,
    engine_peak: usize,
    work_peak: u64,
    total_peak: u64,
    response_bytes: usize,
    final_reserved: usize,
}

pub(super) fn trace(job: &Job, e: &Estimate) -> Result<Trace> {
    let Job {
        input,
        fixture: f,
        mode,
    } = job;
    let n = input.rows.div_ceil(input.batch_rows) as usize;
    // Witness storage exists before the measurement window. No sampler thread
    // can perturb a clone/drop delta. Weak handles never retain payloads.
    let mut refs = Vec::with_capacity(n);
    let mut stages = Vec::with_capacity(12);
    let host: Arc<dyn MemoryPool> = Arc::new(GreedyMemoryPool::new(e.budget as usize));
    let w = Arc::new(Window::start());
    let (work, finish) = admit_with_completion(
        &host,
        "owner trace",
        e.work as usize,
        e.response_bound as usize,
        || Ok::<_, Infallible>(()),
    )?;
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let schema = Arc::new(Schema::new(vec![Field::new("key", DataType::Int64, false)]));
    let start = w.live();
    let mut input_batches = if *mode == Mode::Exact {
        Vec::with_capacity(n)
    } else {
        Vec::new()
    };
    for start in (0..input.rows).step_by(input.batch_rows as usize) {
        let keys: Vec<i64> = (start..input.rows.min(start + input.batch_rows))
            .map(|r| f.key(r, input.rows))
            .collect();
        input_batches.push(RecordBatch::try_new(
            schema.clone(),
            vec![Arc::new(Int64Array::from(keys))],
        )?);
    }
    let built_bytes = w.live() - start;
    let batch_capacity = input_batches.capacity();
    refs.extend(input_batches.iter().map(|b| Arc::downgrade(b.column(0))));
    stages.push(reading("built", &w, &refs));
    // Isolate a single list clone on every path. Drop it before the intervention.
    let before = w.live();
    let witness = input_batches.clone();
    let copy_bytes = w.live() - before;
    if !shares(&witness, &refs) || witness.capacity() != n {
        return Err("witness did not share input arrays".into());
    }
    drop(witness);
    let copy_remaining = w.live() - before;
    let before = w.live();
    let mut extra = matches!(mode, Mode::Hold | Mode::Early).then(|| input_batches.clone());
    let clone_delta = w.live() - before;
    if extra
        .as_ref()
        .is_some_and(|b| !shares(b, &refs) || b.capacity() != n)
    {
        return Err("clone changed identity or capacity".into());
    }
    stages.push(reading("cloned", &w, &refs));
    let pool = Arc::new(Watch {
        pool: Pool {
            inner: GreedyMemoryPool::new(work.reserved()),
            peak: AtomicUsize::new(0),
        },
        window: w.clone(),
        sentinels: [0, n / 2, n - 1].map(|i| refs[i].clone()),
        growth: Mutex::new(Growth {
            requests: 0,
            witness: None,
            reserved: 0,
        }),
    });
    let runtime = RuntimeEnvBuilder::new()
        .with_memory_pool(pool.clone())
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
    let table = Arc::new(MemTable::try_new(schema, vec![input_batches])?);
    ctx.register_table("t", table.clone())?;
    {
        let list = table.batches[0].blocking_read();
        if !shares(&list, &refs) || list.capacity() != batch_capacity {
            return Err("registered list changed".into());
        }
    }
    drop(table);
    stages.push(reading("registered", &w, &refs));
    let plan = rt.block_on(async { ctx.sql(SQL).await?.create_physical_plan().await })?;
    check_plan(plan.as_ref())?;
    let list = source(plan.as_ref())?;
    if !shares(list, &refs) {
        return Err("planned inputs changed".into());
    }
    let plan_capacity = list.capacity();
    stages.push(reading("planned", &w, &refs));
    let stream = rt.block_on(async { physical_plan::execute_stream(plan, ctx.task_ctx()) })?;
    stages.push(reading("opened", &w, &refs));
    let mut drop_delta = 0;
    if *mode == Mode::Early {
        let before = w.live();
        drop(extra.take());
        drop_delta = w.live() - before;
    }
    stages.push(reading("before_poll", &w, &refs));
    let result = rt.block_on(physical_plan::common::collect(stream))?;
    stages.push(reading("collected", &w, &refs));
    if *mode == Mode::Hold {
        let before = w.live();
        drop(extra.take());
        drop_delta = w.live() - before;
    }
    stages.push(reading("released", &w, &refs));
    drop(ctx);
    stages.push(reading("context_dropped", &w, &refs));
    if pool.reserved() != 0 {
        return Err("engine retained bytes".into());
    }
    let engine_peak = pool.pool.peak.load(SeqCst);
    let growth = Arc::try_unwrap(pool)
        .map_err(|_| "pool retained")?
        .growth
        .into_inner()
        .unwrap();
    refs.clear();
    let work_peak = w.peak();
    let reply = finish
        .build(|| encode(&result, f, input.rows))
        .map_err(|e| format!("encode: {e:?}"))?;
    let response_bytes = reply.get().len();
    drop((result, rt, work));
    if host.reserved() != e.response_bound as usize {
        return Err("response lost reservation".into());
    }
    drop(reply);
    let total_peak = w.peak();
    Ok(Trace {
        stages,
        built_bytes,
        copy_bytes,
        copy_remaining,
        batch_capacity,
        plan_capacity,
        clone_delta,
        drop_delta,
        growth,
        engine_peak,
        work_peak,
        total_peak,
        response_bytes,
        final_reserved: host.reserved(),
    })
}
#[test]
fn tiny_trace_checks_real_plan_and_output() {
    for mode in [Mode::Push, Mode::Exact, Mode::Hold, Mode::Early] {
        let job = Job {
            input: crate::predictor::Input {
                id: "tiny".into(),
                shape: "int64_count".into(),
                rows: 3073,
                batch_rows: 1024,
                domain: Some(19),
                budget_pct: 100,
                strict: false,
            },
            fixture: Fixture {
                id: "tiny".into(),
                groups: 19,
                order: Order::Cyclic,
            },
            mode,
        };
        let report = trace(&job, &crate::estimate(&job.input).unwrap()).unwrap();
        assert_eq!(report.response_bytes, 19 * 16);
        assert!(report.growth.requests > 0);
        assert_eq!(report.final_reserved, 0);
        assert_eq!(report.stages.last().unwrap().max_refs, 0);
    }
}
