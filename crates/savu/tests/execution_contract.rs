//! Run with cargo test --test execution_contract. A standalone process keeps
//! unrelated test threads out of the allocator observations.
#![forbid(unsafe_code)]

use std::{
    convert::Infallible,
    fmt,
    io::{BufWriter, Write},
    sync::{Arc, Mutex, Weak},
};

use datafusion::{
    arrow::{
        array::{Array, Int64Array},
        datatypes::{DataType, Field, Schema},
        record_batch::RecordBatch,
    },
    execution::{
        disk_manager::{DiskManagerBuilder, DiskManagerMode},
        runtime_env::RuntimeEnvBuilder,
    },
    prelude::{CsvReadOptions, SessionConfig, SessionContext},
};
use datafusion_common::{DataFusionError, Result as EngineResult};
use datafusion_execution::memory_pool::{
    GreedyMemoryPool, MemoryConsumer, MemoryLimit, MemoryPool, MemoryReservation,
};
use savu::{AdmissionError, Admitted, AllocatorView, CountingAllocator, admit, allocator_view};

#[path = "execution_contract/concurrent.rs"]
mod concurrent;

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator::new(std::alloc::System);

const ROWS: usize = 65_536;
const SQL: &str = "SELECT key, COUNT(*) AS n FROM hits GROUP BY key";
// The engine's reporting pool is a sublimit inside one prepaid host grant.
// Each query has its own engine pool. Only the host pool is shared.
const QUERY: usize = 16 << 20;
const LIMIT: usize = QUERY + (8 << 20);
const RESPONSE: usize = ROWS * 16; // Two little-endian i64s per group.

#[derive(Debug)]
struct Reading {
    low: i128,
    high: i128,
    granted: usize,
}

impl Reading {
    fn new(start: AllocatorView, granted: usize) -> Self {
        let now = allocator_view().unwrap();
        let delta = i128::from(now.in_use) - i128::from(start.in_use);
        let uncertainty = i128::from(now.unsettled_bound()) + i128::from(start.unsettled_bound());
        Self {
            low: delta - uncertainty,
            high: delta + uncertainty,
            granted,
        }
    }

    fn assert_covered(&self) {
        assert!(
            self.high <= self.granted as i128,
            "uncovered or inconclusive: {self:?}"
        );
    }
}

// The probe must neither keep a query alive nor credit it for unrelated grants.
#[derive(Debug)]
struct Trace {
    start: AllocatorView,
    permit: Weak<Admitted<()>>,
    first: Option<Reading>,
    registrations: usize,
    grant_at_unregister: Option<usize>,
}

impl Trace {
    fn new() -> Self {
        Self {
            start: allocator_view().unwrap(),
            permit: Weak::new(),
            first: None,
            registrations: 0,
            grant_at_unregister: None,
        }
    }

    fn grant(&self) -> usize {
        self.permit.upgrade().map_or(0, |p| p.reserved())
    }
}

#[derive(Debug)]
struct Probe {
    host: Arc<dyn MemoryPool>,
    engine: GreedyMemoryPool,
    trace: Mutex<Trace>,
}

impl fmt::Display for Probe {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.engine.fmt(f)
    }
}

impl MemoryPool for Probe {
    fn name(&self) -> &str {
        "contract-probe"
    }
    fn memory_limit(&self) -> MemoryLimit {
        self.engine.memory_limit()
    }
    fn reserved(&self) -> usize {
        self.engine.reserved()
    }
    fn register(&self, c: &MemoryConsumer) {
        self.trace.lock().unwrap().registrations += 1;
        self.engine.register(c);
    }
    fn unregister(&self, c: &MemoryConsumer) {
        if c.name() == "SingleHashAggregateStream[0]" {
            let mut trace = self.trace.lock().unwrap();
            trace.grant_at_unregister = Some(trace.grant());
        }
        self.engine.unregister(c);
    }
    fn shrink(&self, r: &MemoryReservation, n: usize) {
        self.engine.shrink(r, n);
    }
    fn grow(&self, _: &MemoryReservation, _: usize) {
        panic!("infallible growth bypassed admission");
    }
    fn try_grow(&self, r: &MemoryReservation, n: usize) -> EngineResult<()> {
        if n > 0 {
            let mut trace = self.trace.lock().unwrap();
            let grant = trace.grant();
            if trace.first.is_none() {
                assert_eq!(r.consumer().name(), "SingleHashAggregateStream[0]");
                assert_eq!(self.reserved(), 0);
                trace.first = Some(Reading::new(trace.start, grant));
            }
            // Catch a bypass at the first cooperative boundary. The allocator
            // observation above can already show excess by this point.
            if grant < QUERY {
                return Err(DataFusionError::ResourcesExhausted(
                    "missing query permit".into(),
                ));
            }
        }
        self.engine.try_grow(r, n)
    }
}

impl Probe {
    fn new(host: Arc<dyn MemoryPool>) -> Self {
        Self {
            host,
            engine: GreedyMemoryPool::new(QUERY),
            trace: Mutex::new(Trace::new()),
        }
    }

    fn begin(&self) {
        assert_eq!(self.reserved(), 0);
        let mut trace = self.trace.lock().unwrap();
        assert_eq!(trace.grant(), 0, "previous query is still live");
        *trace = Trace::new();
    }

    fn first_growth(&self) -> Reading {
        self.trace
            .lock()
            .unwrap()
            .first
            .take()
            .expect("expected real single hash aggregate growth")
    }

    fn reading(&self, response: Option<&Admitted<Vec<u8>>>) -> Reading {
        let trace = self.trace.lock().unwrap();
        Reading::new(
            trace.start,
            trace.grant() + response.map_or(0, Admitted::reserved),
        )
    }
}

// Field order keeps the permit through destruction of the last result batch.
struct Rows {
    batches: Vec<RecordBatch>,
    _permit: Arc<Admitted<()>>,
}

type Refusal = AdmissionError<Infallible>;
type Reply = Arc<Admitted<Vec<u8>>>;

async fn run(ctx: &SessionContext, probe: &Probe) -> Result<Rows, Refusal> {
    probe.begin();
    let permit = admit(&probe.host, "query", QUERY, || Ok(()))?;
    Ok(collect(ctx, probe, permit).await)
}

async fn collect(ctx: &SessionContext, probe: &Probe, permit: Admitted<()>) -> Rows {
    let permit = Arc::new(permit);
    probe.trace.lock().unwrap().permit = Arc::downgrade(&permit);
    let batches = ctx.sql(SQL).await.unwrap().collect().await.unwrap();
    Rows {
        batches,
        _permit: permit,
    }
}

impl Rows {
    fn encode(&self, pool: &Arc<dyn MemoryPool>) -> Result<Reply, Refusal> {
        admit(pool, "response", RESPONSE, || self.body()).map(Arc::new)
    }

    fn body(&self) -> Result<Vec<u8>, Infallible> {
        let mut out = vec![0; RESPONSE];
        let mut chunks = out.chunks_exact_mut(16);
        for batch in &self.batches {
            let ints = |i| {
                batch
                    .column(i)
                    .as_any()
                    .downcast_ref::<Int64Array>()
                    .unwrap()
            };
            let (keys, counts) = (ints(0), ints(1));
            assert_eq!((keys.null_count(), counts.null_count()), (0, 0));
            for (key, count) in keys.values().iter().zip(counts.values()) {
                let pair = chunks.next().expect("too many groups");
                pair[..8].copy_from_slice(&key.to_le_bytes());
                pair[8..].copy_from_slice(&count.to_le_bytes());
            }
        }
        assert!(chunks.next().is_none(), "missing groups");
        Ok(out)
    }
}

fn verify(body: &[u8]) {
    assert_eq!(body.len(), RESPONSE);
    let mut seen = vec![false; ROWS];
    for pair in body.chunks_exact(16) {
        let key = i64::from_le_bytes(pair[..8].try_into().unwrap()) as usize;
        assert!(!std::mem::replace(&mut seen[key], true), "duplicate key");
        assert_eq!(i64::from_le_bytes(pair[8..].try_into().unwrap()), 1);
    }
    assert!(seen.into_iter().all(|present| present));
}

async fn exercise(ctx: &SessionContext, probe: &Probe) {
    let pool = &probe.host;
    // Negative control. A caller bypasses the host and goes straight to SQL.
    // An equal-sized grant belonging to someone else must not authorize it.
    probe.begin();
    let unrelated = admit(pool, "unrelated", QUERY, || Ok::<_, Infallible>(())).unwrap();
    let err = ctx.sql(SQL).await.unwrap().collect().await.unwrap_err();
    assert!(err.to_string().contains("missing query permit"), "{err}");
    let early = probe.first_growth();
    assert_eq!(early.granted, 0);
    assert!(
        early.low > 0,
        "expected a clear pre-grant excess: {early:?}"
    );
    assert_eq!(probe.reserved(), 0);
    println!("bypass rejected, before first grant: {early:?}");
    drop(unrelated);

    // Negative control. A host detaches the Arrow batches from the permit.
    let rows = run(ctx, probe).await.unwrap();
    let escaped = rows.batches.clone();
    drop(rows);
    let detached = probe.reading(None);
    assert_eq!(detached.granted, 0);
    assert!(detached.low > 0, "missed detached result: {detached:?}");
    assert_eq!(
        escaped.iter().map(RecordBatch::num_rows).sum::<usize>(),
        ROWS
    );
    println!("detached result detected: {detached:?}");
    drop(escaped);

    let rows = run(ctx, probe).await.unwrap();
    let first = probe.first_growth();
    assert_eq!(first.granted, QUERY);
    first.assert_covered();
    assert_eq!(probe.reserved(), 0, "operator has released its reservation");
    assert_eq!(pool.reserved(), QUERY);
    let held = probe.reading(None);
    held.assert_covered();
    println!("prepaid, before first grant: {first:?}, result held: {held:?}");

    let response = rows.encode(pool).unwrap();
    assert_eq!(pool.reserved(), QUERY + RESPONSE);
    probe.reading(Some(&response)).assert_covered();
    drop(rows);
    let slow_client = response.clone();
    drop(response);
    assert_eq!(pool.reserved(), RESPONSE);
    verify(slow_client.get());

    // Background work leaves exactly enough for a query once the last
    // response owner goes away. Refusal must happen before engine entry.
    let busy = admit(
        pool,
        "background",
        LIMIT - QUERY,
        || Ok::<_, Infallible>(()),
    )
    .unwrap();
    assert!(matches!(
        run(ctx, probe).await,
        Err(AdmissionError::Reservation(_))
    ));
    assert_eq!(probe.trace.lock().unwrap().registrations, 0);
    assert_eq!(pool.reserved(), LIMIT - QUERY + RESPONSE);
    drop(slow_client);
    assert_eq!(pool.reserved(), LIMIT - QUERY);
    // Keep background pressure unchanged. Only the last client drop made
    // this query eligible. Encoding now has to wait for its own grant.
    let recovered = run(ctx, probe).await.unwrap();
    let retry = probe.first_growth();
    assert_eq!(retry.granted, QUERY);
    retry.assert_covered();
    assert_eq!(pool.reserved(), LIMIT);
    assert!(matches!(
        recovered.encode(pool),
        Err(AdmissionError::Reservation(_))
    ));
    assert_eq!(pool.reserved(), LIMIT);
    drop(busy);
    verify(recovered.encode(pool).unwrap().get());
    drop(recovered);
    assert_eq!(pool.reserved(), 0);
    println!("slow client blocked admission, recovery passed");
}

async fn context(probe: Arc<Probe>, file: &str) -> SessionContext {
    let runtime = RuntimeEnvBuilder::new()
        .with_memory_pool(probe)
        .with_disk_manager_builder(
            DiskManagerBuilder::default().with_mode(DiskManagerMode::Disabled),
        )
        .build_arc()
        .unwrap();
    let config = SessionConfig::new()
        .with_target_partitions(1)
        .with_batch_size(ROWS);
    let ctx = SessionContext::new_with_config_rt(config, runtime);
    let schema = Schema::new(vec![Field::new("key", DataType::Int64, false)]);
    ctx.register_csv("hits", file, CsvReadOptions::new().schema(&schema))
        .await
        .unwrap();
    ctx
}

fn main() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("hits.csv");
    {
        let mut out = BufWriter::new(std::fs::File::create(&file).unwrap());
        writeln!(out, "key").unwrap();
        for key in 0..ROWS {
            writeln!(out, "{key}").unwrap();
        }
        out.flush().unwrap();
    }
    let path = file.to_str().unwrap();
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            let probe = Arc::new(Probe::new(Arc::new(GreedyMemoryPool::new(LIMIT))));
            let ctx = context(probe.clone(), path).await;
            exercise(&ctx, &probe).await;
        });
    concurrent::check(path);
}
