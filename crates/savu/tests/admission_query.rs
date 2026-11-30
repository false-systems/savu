//! Real SQL and an application buffer compete for the same finite pool.

use std::collections::TryReserveError;
use std::convert::Infallible;
use std::error::Error;
use std::sync::Arc;

use datafusion::arrow::array::Int64Array;
use datafusion::arrow::datatypes::{DataType, Field, Schema};
use datafusion::arrow::record_batch::RecordBatch;
use datafusion::common::DataFusionError;
use datafusion::datasource::MemTable;
use datafusion::execution::runtime_env::RuntimeEnvBuilder;
use datafusion::prelude::{SessionConfig, SessionContext};
use datafusion_execution::memory_pool::{GreedyMemoryPool, MemoryPool};
use savu::{AdmissionError, admit};

const BUDGET: usize = 32 << 20;
const ROWS: usize = 100_000;
const GROUPS: usize = 25_000;
const SQL: &str = "SELECT key, SUM(value) AS total FROM input GROUP BY key";

#[cfg(all(feature = "linux", target_os = "linux"))]
struct KernelProbe(std::path::PathBuf);

#[cfg(all(feature = "linux", target_os = "linux"))]
impl KernelProbe {
    fn new() -> Self {
        let probe = Self(savu::cgroup::read().expect("real cgroup view").cgroup);
        let limit = std::fs::read_to_string(probe.0.join("memory.max")).unwrap();
        let swap = std::fs::read_to_string(probe.0.join("memory.swap.max")).unwrap();
        // The isolated Linux experiment supplies this extra assertion. Normal
        // cargo test does not require the host to configure a particular limit.
        if let Ok(expected) = std::env::var("SAVU_TEST_MEMORY_MAX") {
            assert_eq!(limit.trim(), expected);
            assert_eq!(swap.trim(), "0");
        }
        println!(
            "cgroup={} memory.max={} memory.swap.max={}",
            probe.0.display(),
            limit.trim(),
            swap.trim()
        );
        probe
    }

    fn sample(&self, phase: &str) -> u64 {
        let view = savu::cgroup::read().expect("real cgroup view");
        assert_eq!(view.cgroup, self.0);
        let peak = std::fs::read_to_string(self.0.join("memory.peak")).unwrap();
        let events = std::fs::read_to_string(self.0.join("memory.events")).unwrap();
        let oom_kills: u64 = events
            .lines()
            .find_map(|line| {
                let (key, value) = line.split_once(' ')?;
                (key == "oom_kill").then(|| value.parse().expect("numeric oom_kill"))
            })
            .expect("oom_kill counter present");
        println!(
            "{phase}: kernel={} kernel_peak={} oom_kill={oom_kills}",
            view.current,
            peak.trim()
        );
        oom_kills
    }
}

fn context(pool: Arc<dyn MemoryPool>) -> SessionContext {
    let runtime = RuntimeEnvBuilder::new()
        .with_memory_pool(pool)
        .build_arc()
        .unwrap();
    let ctx =
        SessionContext::new_with_config_rt(SessionConfig::new().with_target_partitions(1), runtime);
    let schema = Arc::new(Schema::new(vec![
        Field::new("key", DataType::Int64, false),
        Field::new("value", DataType::Int64, false),
    ]));
    // Input is deliberately a small, fixed unmanaged baseline. This test is
    // not a claim that MemTable or every DataFusion allocation uses its pool.
    let batch = RecordBatch::try_new(
        Arc::clone(&schema),
        vec![
            Arc::new(Int64Array::from_iter_values(
                (0..ROWS).map(|i| (i % GROUPS) as i64),
            )),
            Arc::new(Int64Array::from(vec![1i64; ROWS])),
        ],
    )
    .unwrap();
    ctx.register_table(
        "input",
        Arc::new(MemTable::try_new(schema, vec![vec![batch]]).unwrap()),
    )
    .unwrap();
    ctx
}

fn assert_results(batches: &[RecordBatch]) {
    let mut seen = vec![false; GROUPS];
    for batch in batches {
        let keys = batch
            .column(0)
            .as_any()
            .downcast_ref::<Int64Array>()
            .unwrap();
        let sums = batch
            .column(1)
            .as_any()
            .downcast_ref::<Int64Array>()
            .unwrap();
        for (key, sum) in keys.values().iter().zip(sums.values()) {
            let key = usize::try_from(*key).unwrap();
            assert!(key < GROUPS);
            assert!(!seen[key], "duplicate group {key}");
            seen[key] = true;
            assert_eq!(*sum, (ROWS / GROUPS) as i64);
        }
    }
    assert!(
        seen.into_iter().all(|present| present),
        "missing query groups"
    );
}

fn is_resource_exhaustion(mut error: &(dyn Error + 'static)) -> bool {
    loop {
        if matches!(
            error.downcast_ref::<DataFusionError>(),
            Some(DataFusionError::ResourcesExhausted(_))
        ) {
            return true;
        }
        match error.source() {
            Some(source) => error = source,
            None => return false,
        }
    }
}

#[test]
fn sql_is_refused_while_application_owns_budget_and_recovers_after_release() {
    #[cfg(all(feature = "linux", target_os = "linux"))]
    let kernel = KernelProbe::new();
    #[cfg(all(feature = "linux", target_os = "linux"))]
    let initial_oom_kills = kernel.sample("baseline");
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let pool: Arc<dyn MemoryPool> = Arc::new(GreedyMemoryPool::new(BUDGET));
    let ctx = context(Arc::clone(&pool));
    rt.block_on(async {
        let result = ctx.sql(SQL).await.unwrap().collect().await.unwrap();
        assert_results(&result);
        drop(result);
        assert_eq!(pool.reserved(), 0);

        let buffer = admit(&pool, "application-buffer", BUDGET, || {
            let mut bytes = Vec::new();
            bytes.try_reserve_exact(BUDGET)?;
            bytes.resize(BUDGET, 0xA5u8);
            Ok::<_, TryReserveError>(bytes)
        })
        .unwrap();
        assert_eq!(buffer.get().len(), BUDGET);
        assert!(buffer.get().iter().all(|byte| *byte == 0xA5));
        assert_eq!(pool.reserved(), BUDGET);
        #[cfg(all(feature = "linux", target_os = "linux"))]
        assert_eq!(kernel.sample("application-buffer-live"), initial_oom_kills);
        assert!(matches!(
            admit(&pool, "oversized", 1, || -> Result<(), Infallible> {
                panic!("refused application allocation ran")
            }),
            Err(AdmissionError::Reservation(_))
        ));

        let error = ctx.sql(SQL).await.unwrap().collect().await.unwrap_err();
        assert!(
            is_resource_exhaustion(&error),
            "wrong query failure: {error}"
        );
        assert_eq!(
            pool.reserved(),
            BUDGET,
            "failed query leaked or stole a grant"
        );
        println!("SQL refused with application holding {BUDGET} bytes: {error}");

        drop(buffer);
        assert_eq!(pool.reserved(), 0);
        let result = ctx.sql(SQL).await.unwrap().collect().await.unwrap();
        assert_results(&result);
        drop(result);
        assert_eq!(pool.reserved(), 0);
        println!("SQL recovered: {ROWS} rows, {GROUPS} groups, all sums verified, pool=0");
        #[cfg(all(feature = "linux", target_os = "linux"))]
        assert_eq!(kernel.sample("recovered"), initial_oom_kills);
    });
}

// Run explicitly in a dedicated 512 MiB cgroup, never in the ordinary suite.
#[cfg(all(feature = "linux", target_os = "linux"))]
mod pressure {
    use super::*;
    use datafusion::physical_plan::SendableRecordBatchStream;
    use savu::{GrowthPermit, PressureError, PressureGuard, PressurePool};
    use std::future::{pending, poll_fn};
    use std::time::{Duration, Instant};

    #[global_allocator]
    static ALLOCATOR: savu::CountingAllocator = savu::CountingAllocator::new(std::alloc::System);

    const LIMIT: usize = 512 << 20;
    const POOL: usize = 448 << 20;
    const BASE: usize = 384 << 20;
    const SECONDS: u64 = 120;
    const SORT: &str = "SELECT key, value FROM input ORDER BY key DESC";

    fn is_pressure_refusal(error: &DataFusionError) -> bool {
        let mut cause: &(dyn Error + 'static) = error.find_root();
        loop {
            if let Some(error) = cause.downcast_ref::<PressureError>() {
                return matches!(error, PressureError::InsufficientHeadroom { .. });
            }
            match cause.source() {
                Some(source) => cause = source,
                None => return false,
            }
        }
    }

    fn growth(
        guard: Option<&PressureGuard>,
        bytes: usize,
    ) -> Result<Option<GrowthPermit>, PressureError> {
        guard
            .map(|guard| guard.try_reserve(bytes as u64))
            .transpose()
    }

    fn touched(bytes: usize) -> Vec<u8> {
        let mut buffer = Vec::new();
        buffer.try_reserve_exact(bytes).unwrap();
        buffer.resize(bytes, 0xA5u8);
        buffer
    }

    fn counter(kernel: &KernelProbe, file: &str, key: Option<&str>) -> u64 {
        let text = std::fs::read_to_string(kernel.0.join(file)).unwrap();
        let value = match key {
            None => text.trim(),
            Some(key) => text
                .lines()
                .find_map(|line| {
                    let (name, value) = line.split_once(' ')?;
                    (name == key).then_some(value)
                })
                .expect("required kernel counter missing"),
        };
        value.parse().expect("required numeric kernel counter")
    }

    async fn settles_to(pool: &Arc<dyn MemoryPool>, bytes: usize) {
        tokio::time::timeout(Duration::from_secs(10), async {
            while pool.reserved() != bytes {
                tokio::time::sleep(Duration::from_millis(1)).await;
            }
        })
        .await
        .expect("reservations did not settle after cancellation/release");
    }

    async fn abort_live_query(
        ctx: &SessionContext,
        pool: &Arc<dyn MemoryPool>,
        guard: Option<&PressureGuard>,
    ) {
        let before = pool.reserved();
        let before_growth = guard.map(|guard| guard.pending().unwrap());
        let ctx = ctx.clone();
        let (ready, started) = tokio::sync::oneshot::channel();
        let task = tokio::spawn(async move {
            let mut stream = ctx.sql(SORT).await.unwrap().execute_stream().await.unwrap();
            let first = poll_fn(|cx| stream.as_mut().poll_next(cx))
                .await
                .unwrap()
                .unwrap();
            assert!(first.num_rows() > 0 && first.num_rows() < ROWS);
            ready.send(()).unwrap();
            pending::<()>().await;
            drop((first, stream));
        });
        tokio::time::timeout(Duration::from_secs(10), started)
            .await
            .unwrap()
            .unwrap();
        assert!(
            pool.reserved() > before,
            "cancelled query must own a live reservation"
        );
        task.abort();
        assert!(
            tokio::time::timeout(Duration::from_secs(10), task)
                .await
                .expect("aborted query did not finish")
                .unwrap_err()
                .is_cancelled()
        );
        settles_to(pool, before).await;
        assert_eq!(guard.map(|guard| guard.pending().unwrap()), before_growth);
        println!("live SQL task aborted; reservations recovered to {before}");
    }

    async fn queries(
        ctx: SessionContext,
        until: Instant,
        armed: Option<(
            SendableRecordBatchStream,
            tokio::sync::oneshot::Receiver<()>,
        )>,
    ) -> (u64, u64, u64, u64) {
        let (mut completed, mut refused, mut cancelled) = (0, 0, 0);
        let mut pressure_refused = 0;
        let mut iteration = 0usize;
        if let Some((stream, cancel)) = armed {
            // The sampler signals only after concurrent workers reach physical
            // pressure. New sorts may all be refused then; cancellation must
            // still release work that was already admitted, without fresh room.
            tokio::time::timeout(Duration::from_secs(10), cancel)
                .await
                .expect("workload never reached pressure for cancellation")
                .expect("pressure sampler did not signal cancellation");
            drop(stream);
            cancelled += 1;
            println!("pre-admitted partial SQL stream cancelled during measured pressure");
        }
        while Instant::now() < until {
            // Cancel a real partially consumed result stream, not an unpolled future.
            let result = if iteration.is_multiple_of(8) {
                async {
                    let mut stream = ctx.sql(SORT).await.unwrap().execute_stream().await?;
                    let batch = poll_fn(|cx| stream.as_mut().poll_next(cx)).await.unwrap()?;
                    assert!(batch.num_rows() > 0 && batch.num_rows() < ROWS);
                    cancelled += 1;
                    // The remaining stream and its reservations drop here.
                    Ok(())
                }
                .await
            } else {
                ctx.sql(SQL).await.unwrap().collect().await.map(|batches| {
                    assert_results(&batches);
                    completed += 1;
                })
            };
            if let Err(error) = result {
                if is_pressure_refusal(&error) {
                    pressure_refused += 1;
                } else {
                    assert!(
                        is_resource_exhaustion(&error),
                        "unexpected query failure: {error}"
                    );
                    refused += 1;
                }
            }
            iteration += 1;
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
        (completed, refused, cancelled, pressure_refused)
    }

    fn allocations(
        pool: Arc<dyn MemoryPool>,
        worker: usize,
        until: Instant,
        guard: Option<PressureGuard>,
    ) -> (u64, u64, u64, u64) {
        let (mut completed, mut failed, mut refused) = (0, 0, 0);
        let mut pressure_refused = 0;
        let mut iteration = worker;
        while Instant::now() < until {
            let bytes = (8 << 20) << (iteration % 4);
            let growth = match growth(guard.as_ref(), bytes) {
                Ok(permit) => permit,
                Err(PressureError::InsufficientHeadroom { .. }) => {
                    pressure_refused += 1;
                    std::thread::sleep(Duration::from_millis(5 + (iteration % 4) as u64));
                    iteration += 1;
                    continue;
                }
                Err(error) => panic!("pressure observation failed: {error}"),
            };
            let allocation = admit(&pool, "pressure-buffer", bytes, || {
                assert!(pool.reserved() <= POOL);
                let buffer = touched(bytes);
                if iteration.is_multiple_of(5) {
                    Err(buffer)
                } else {
                    Ok(buffer)
                }
            });
            // Every returned buffer/error is fully touched; no later growth is
            // permitted without another growth permit. The logical grant stays.
            drop(growth);
            match &allocation {
                Ok(owner) => {
                    assert_eq!(owner.get().len(), owner.reserved());
                    completed += 1;
                }
                Err(AdmissionError::Build(owner)) => {
                    assert_eq!(owner.get().len(), owner.reserved());
                    failed += 1;
                }
                Err(AdmissionError::Reservation(_)) => refused += 1,
                Err(error) => panic!("unexpected admission failure: {error:?}"),
            }
            // Keep successful values AND partial-construction errors live while
            // other workers contend; dropping an error must not grant room early.
            std::thread::sleep(Duration::from_millis(5 + (iteration % 4) as u64));
            drop(allocation);
            iteration += 1;
        }
        (completed, failed, refused, pressure_refused)
    }

    #[test]
    #[ignore = "requires its own 512 MiB Linux cgroup, swap disabled; runs for 120 seconds"]
    fn sustained_pressure_refuses_recovers_and_cancels() {
        run(None);
    }

    #[test]
    #[ignore = "requires its own 512 MiB Linux cgroup, swap disabled; runs for 120 seconds"]
    fn guarded_pressure_refuses_recovers_and_cancels() {
        // Explicit workload policy, not a product default. 32 MiB covers the
        // fixture's small unmanaged baseline plus observation/allocator slack;
        // query growth is admitted incrementally by the native pool adapter.
        run(Some(
            PressureGuard::new(32 << 20, Duration::from_millis(250)).unwrap(),
        ));
    }

    fn run(guard: Option<PressureGuard>) {
        let kernel = KernelProbe::new();
        assert_eq!(counter(&kernel, "memory.max", None), LIMIT as u64);
        assert_eq!(counter(&kernel, "memory.swap.max", None), 0);
        let processes = std::fs::read_to_string(kernel.0.join("cgroup.procs")).unwrap();
        let pids: Vec<u32> = processes.lines().map(|pid| pid.parse().unwrap()).collect();
        assert_eq!(pids, vec![std::process::id()], "use a dedicated cgroup");
        let initial_oom = counter(&kernel, "memory.events", Some("oom"));
        let initial_kills = counter(&kernel, "memory.events", Some("oom_kill"));
        let initial_max = counter(&kernel, "memory.events", Some("max"));
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(4)
            .enable_all()
            .build()
            .unwrap();
        let pool: Arc<dyn MemoryPool> = Arc::new(GreedyMemoryPool::new(POOL));
        let query_pool: Arc<dyn MemoryPool> = match &guard {
            Some(guard) => Arc::new(PressurePool::new(Arc::clone(&pool), guard.clone())),
            None => Arc::clone(&pool),
        };
        let ctx = context(query_pool);
        rt.block_on(async {
            assert_results(&ctx.sql(SQL).await.unwrap().collect().await.unwrap());
            settles_to(&pool, 0).await;
            let base_growth = growth(guard.as_ref(), BASE).unwrap();
            let base = admit(&pool, "long-lived-cache", BASE, || Ok::<_, Infallible>(touched(BASE))).unwrap();
            drop(base_growth);
            abort_live_query(&ctx, &pool, guard.as_ref()).await;

            let partial_growth = growth(guard.as_ref(), POOL - BASE).unwrap();
            let partial = admit(&pool, "failed-construction", POOL - BASE,
                || Err::<(), _>(touched(POOL - BASE))).unwrap_err();
            drop(partial_growth);
            assert!(matches!(&partial, AdmissionError::Build(owner) if owner.get().len() == POOL - BASE));
            assert_eq!(pool.reserved(), POOL, "live construction error lost its grant");
            assert!(matches!(admit(&pool, "over-capacity", 1, || -> Result<(), Infallible> {
                panic!("refused factory ran")
            }), Err(AdmissionError::Reservation(_))));
            let mut refused_queries = Vec::new();
            for _ in 0..4 {
                let ctx = ctx.clone();
                refused_queries.push(tokio::spawn(async move {
                    let error = ctx.sql(SQL).await.unwrap().collect().await.unwrap_err();
                    // Both enforcing layers may refuse a full-budget query;
                    // unavailable observations or unrelated errors must fail.
                    if !is_pressure_refusal(&error) {
                        assert!(is_resource_exhaustion(&error), "unexpected failure: {error}");
                    }
                }));
            }
            for query in refused_queries { query.await.unwrap(); }
            assert_eq!(pool.reserved(), POOL);
            let full_charge = counter(&kernel, "memory.current", None);
            assert!(full_charge >= (LIMIT * 4 / 5) as u64,
                "workload did not actually approach its physical limit: {full_charge}");
            println!("full-budget: pool={} kernel={full_charge}; four concurrent queries refused", pool.reserved());
            drop(partial);
            assert_eq!(pool.reserved(), BASE);

            // Arm an actual partial result before contention. Relying solely on
            // a new sort being admitted during pressure is probabilistic: all
            // sorts may correctly refuse while smaller aggregations succeed.
            // Keep the original opportunistic sort/cancel attempts below too.
            let mut armed_stream = ctx.sql(SORT).await.unwrap().execute_stream().await.unwrap();
            let first = poll_fn(|cx| armed_stream.as_mut().poll_next(cx)).await.unwrap().unwrap();
            assert!(first.num_rows() > 0 && first.num_rows() < ROWS);
            drop(first);
            assert!(pool.reserved() > BASE, "armed stream must hold a live reservation");
            let (cancel, when_pressured) = tokio::sync::oneshot::channel();
            let mut cancel = Some(cancel);
            let mut armed = Some((armed_stream, when_pressured));
            let start = Instant::now();
            let until = start + Duration::from_secs(SECONDS);
            let mut app_workers = Vec::new();
            let mut query_workers = Vec::new();
            for worker in 0..4 {
                let pool = Arc::clone(&pool);
                let app_guard = guard.clone();
                app_workers.push(std::thread::spawn(move || allocations(pool, worker, until, app_guard)));
                query_workers.push(tokio::spawn(queries(ctx.clone(), until, armed.take())));
            }
            let mut sampled_pool_peak = BASE;
            let mut next_report = 0;
            while Instant::now() < until {
                let reserved = pool.reserved();
                assert!(reserved <= POOL, "sampled reservation overgrant");
                sampled_pool_peak = sampled_pool_peak.max(reserved);
                assert_eq!(counter(&kernel, "memory.events", Some("oom")), initial_oom);
                assert_eq!(counter(&kernel, "memory.events", Some("oom_kill")), initial_kills);
                let elapsed = start.elapsed().as_secs();
                if cancel.is_some() && elapsed >= 1
                    && counter(&kernel, "memory.current", None) >= (LIMIT * 4 / 5) as u64
                    && let Some(cancel) = cancel.take()
                {
                    cancel.send(()).expect("armed cancellation worker disappeared");
                }
                if elapsed < 5 || elapsed >= next_report {
                    let allocator = savu::allocator_view().expect("counting allocator installed");
                    println!("elapsed_ms={} pool={reserved} allocator={} allocator_bound={} kernel={} kernel_peak={}",
                        start.elapsed().as_millis(), allocator.in_use, allocator.unsettled_bound(),
                        counter(&kernel, "memory.current", None), counter(&kernel, "memory.peak", None));
                    next_report = elapsed + 10;
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
            assert!(cancel.is_none(), "partial stream was never cancelled under pressure");
            let (mut app_ok, mut app_failed, mut app_refused) = (0, 0, 0);
            let mut app_pressure_refused = 0;
            for worker in app_workers {
                let (ok, failed, refused, pressure_refused) = worker.join().unwrap();
                app_ok += ok; app_failed += failed; app_refused += refused;
                app_pressure_refused += pressure_refused;
            }
            let (mut query_ok, mut query_refused, mut query_cancelled) = (0, 0, 0);
            let mut query_pressure_refused = 0;
            for worker in query_workers {
                let (ok, refused, cancelled, pressure_refused) = tokio::time::timeout(Duration::from_secs(10), worker).await.unwrap().unwrap();
                query_ok += ok; query_refused += refused; query_cancelled += cancelled;
                query_pressure_refused += pressure_refused;
            }
            println!("outcomes: app_ok={app_ok} app_failed={app_failed} app_refused={app_refused} \
                app_pressure_refused={app_pressure_refused} query_ok={query_ok} query_refused={query_refused} \
                query_cancelled={query_cancelled} query_pressure_refused={query_pressure_refused}");
            assert!(app_ok > 0 && app_failed > 0);
            assert!(query_ok > 0 && query_cancelled > 0);
            if let Some(guard) = &guard {
                assert!(app_pressure_refused > 0 && query_pressure_refused > 0);
                assert_eq!(guard.pending().unwrap(), 0);
            } else {
                assert!(app_refused > 0 && query_refused > 0);
            }
            settles_to(&pool, BASE).await;
            if guard.is_none() { abort_live_query(&ctx, &pool, None).await; }
            drop(base);
            settles_to(&pool, 0).await;
            if guard.is_some() { abort_live_query(&ctx, &pool, guard.as_ref()).await; }
            for _ in 0..4 {
                assert_results(&ctx.sql(SQL).await.unwrap().collect().await.unwrap());
            }
            settles_to(&pool, 0).await;
            assert_eq!(counter(&kernel, "memory.events", Some("oom")), initial_oom);
            assert_eq!(counter(&kernel, "memory.events", Some("oom_kill")), initial_kills);
            let final_allocator = savu::allocator_view().expect("counting allocator installed");
            println!("duration={}s app_ok={app_ok} app_failed={app_failed} app_refused={app_refused} \
                query_ok={query_ok} query_refused={query_refused} query_cancelled={query_cancelled} \
                app_pressure_refused={app_pressure_refused} query_pressure_refused={query_pressure_refused} \
                sampled_pool_peak={sampled_pool_peak} kernel_peak={} final_kernel={} final_pool={} \
                final_allocator={} allocator_bound={} max_events_delta={} oom_delta=0 oom_kill_delta=0",
                start.elapsed().as_secs(), counter(&kernel, "memory.peak", None),
                counter(&kernel, "memory.current", None), pool.reserved(),
                final_allocator.in_use, final_allocator.unsettled_bound(),
                counter(&kernel, "memory.events", Some("max")) - initial_max);
        });
    }
}
