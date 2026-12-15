//! Two independent DataFusion sessions contend for one host pool. At EOF
//! both have consumed the CSV but neither can release its aggregate yet.
use super::{Probe, QUERY, RESPONSE, Refusal, Reply, collect, context, run, verify};
use datafusion::{
    arrow::datatypes::SchemaRef,
    catalog::streaming::StreamingTable,
    execution::TaskContext,
    physical_plan::{
        ExecutionPlan, SendableRecordBatchStream, execution_plan::reset_plan_states,
        stream::RecordBatchStreamAdapter, streaming::PartitionStream,
    },
    prelude::SessionContext,
};
use datafusion_execution::memory_pool::{GreedyMemoryPool, MemoryPool};
use futures::{StreamExt, stream};
use savu::{AdmissionError, admit, admit_with_completion};
use std::{
    convert::Infallible,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};
use tokio::{
    sync::{Barrier, Notify},
    task::JoinSet,
};

#[derive(Debug)]
struct GatedCsv {
    schema: SchemaRef,
    scan: Arc<dyn ExecutionPlan>,
    paused: Arc<Notify>,
    resume: Arc<Notify>,
    scans: AtomicUsize,
}

impl PartitionStream for GatedCsv {
    fn schema(&self) -> &SchemaRef {
        &self.schema
    }

    fn execute(&self, ctx: Arc<TaskContext>) -> SendableRecordBatchStream {
        self.scans.fetch_add(1, Ordering::SeqCst);
        // CSV plans share an unopened-file queue within one execution.
        // A replay must start with a fresh queue even after cancellation.
        let scan = reset_plan_states(self.scan.clone()).unwrap();
        let input = scan.execute(0, ctx).unwrap();
        let paused = self.paused.clone();
        let resume = self.resume.clone();
        // Delay only EOF, without sleeping or blocking a runtime thread.
        let eof = stream::once(async move {
            paused.notify_one();
            resume.notified().await;
            stream::empty()
        })
        .flatten();
        Box::pin(RecordBatchStreamAdapter::new(
            self.schema.clone(),
            input.chain(eof),
        ))
    }
}

struct Worker {
    ctx: SessionContext,
    probe: Arc<Probe>,
    gate: Arc<GatedCsv>,
}

impl Worker {
    async fn new(host: &Arc<dyn MemoryPool>, path: &str) -> Self {
        let probe = Arc::new(Probe::new(host.clone()));
        let ctx = context(probe.clone(), path).await;
        let scan = ctx
            .table("hits")
            .await
            .unwrap()
            .create_physical_plan()
            .await
            .unwrap();
        assert_eq!(scan.properties().output_partitioning().partition_count(), 1);
        let gate = Arc::new(GatedCsv {
            schema: scan.schema(),
            scan,
            paused: Arc::default(),
            resume: Arc::default(),
            scans: AtomicUsize::new(0),
        });
        let table = StreamingTable::try_new(gate.schema.clone(), vec![gate.clone()]).unwrap();
        ctx.deregister_table("hits").unwrap();
        ctx.register_table("hits", Arc::new(table)).unwrap();
        Self { ctx, probe, gate }
    }

    async fn wait_until_live(&self) -> usize {
        self.gate.paused.notified().await;
        let bytes = self.probe.reserved();
        assert!(bytes > 0, "paused without live aggregate state");
        // Allocator deltas include the competing query. Only inspect grants.
        assert_eq!(self.probe.first_growth().granted, QUERY);
        bytes
    }

    fn check_released(&self) {
        assert_eq!(self.probe.reserved(), 0);
        let trace = self.probe.trace.lock().unwrap();
        assert_eq!(trace.grant_at_unregister, Some(QUERY));
        assert_eq!(trace.grant(), 0);
    }

    async fn deliver(&self) -> Result<Reply, Refusal> {
        self.probe.begin();
        let (permit, finish) = admit_with_completion(
            &self.probe.host,
            "query and response",
            QUERY,
            RESPONSE,
            || Ok(()),
        )?;
        let rows = collect(&self.ctx, &self.probe, permit).await;
        // The output is an independent copy. No new pool request is needed
        // during the overlap, and only the output grant follows the client.
        let reply = finish.build(|| rows.body())?;
        drop(rows);
        Ok(Arc::new(reply))
    }
}

async fn race(path: &str) {
    let host: Arc<dyn MemoryPool> = Arc::new(GreedyMemoryPool::new(2 * QUERY));
    // A previous response leaves room for just one of the two racers.
    let slow_client = {
        let probe = Arc::new(Probe::new(host.clone()));
        let ctx = context(probe.clone(), path).await;
        run(&ctx, &probe).await.unwrap().encode(&host).unwrap()
    };
    assert_eq!(host.reserved(), RESPONSE);

    let workers = Arc::new([
        Worker::new(&host, path).await,
        Worker::new(&host, path).await,
    ]);
    let start = Arc::new(Barrier::new(2));
    let mut tasks = JoinSet::new();
    for index in 0..2 {
        let workers = workers.clone();
        let start = start.clone();
        tasks.spawn(async move {
            let worker = &workers[index];
            start.wait().await;
            (index, run(&worker.ctx, &worker.probe).await)
        });
    }

    // Only the refused task can finish while both EOF gates are closed.
    let (loser, result) = tasks.join_next().await.unwrap().unwrap();
    assert!(matches!(result, Err(AdmissionError::Reservation(_))));
    assert_eq!(workers[loser].probe.trace.lock().unwrap().registrations, 0);
    let winner = &workers[1 - loser];
    winner.wait_until_live().await;
    assert_eq!(host.reserved(), QUERY + RESPONSE);

    verify(slow_client.get());
    drop(slow_client);
    assert_eq!(host.reserved(), QUERY);
    let retry = {
        let workers = workers.clone();
        tokio::spawn(async move {
            let worker = &workers[loser];
            run(&worker.ctx, &worker.probe).await.unwrap()
        })
    };
    let other = &workers[loser];
    let still_live = other.wait_until_live().await;
    assert_eq!(host.reserved(), 2 * QUERY);
    assert!(winner.probe.reserved() > 0);

    // Cancel with the table still populated. Wait for actual task destruction
    // before checking reclamation.
    tasks.abort_all();
    assert!(matches!(tasks.join_next().await, Some(Err(e)) if e.is_cancelled()));
    winner.check_released();
    assert_eq!(host.reserved(), QUERY);
    assert_eq!(other.probe.reserved(), still_live);
    assert_eq!(other.probe.trace.lock().unwrap().grant(), QUERY);

    // Negative control: immediately reuse the cancelled session and its
    // budget. Both queries can complete, but neither result can be encoded.
    winner.gate.resume.notify_one();
    let replacement = run(&winner.ctx, &winner.probe).await.unwrap();
    other.gate.resume.notify_one();
    let rows = retry.await.unwrap();
    assert_eq!(winner.probe.reserved(), 0);
    assert_eq!(other.probe.reserved(), 0);
    for result in [&rows, &replacement] {
        assert_eq!(
            result.batches.iter().map(|b| b.num_rows()).sum::<usize>(),
            super::ROWS
        );
        assert!(matches!(
            result.encode(&host),
            Err(AdmissionError::Reservation(_))
        ));
        assert_eq!(host.reserved(), 2 * QUERY);
    }

    // Shed the read-only replacement. Give the survivor's encoding priority
    // over replay, retaining its response throughout that replay.
    drop(replacement);
    winner.check_released();
    assert_eq!(host.reserved(), QUERY);
    let reply = rows.encode(&host).unwrap();
    drop(rows);
    other.check_released();
    assert_eq!(host.reserved(), RESPONSE);
    winner.gate.resume.notify_one();
    let replay = run(&winner.ctx, &winner.probe).await.unwrap();
    let second = replay.encode(&host).unwrap();
    drop(replay);
    winner.check_released();
    assert_eq!(host.reserved(), 2 * RESPONSE);
    verify(reply.get());
    verify(second.get());
    drop(reply);
    assert_eq!(host.reserved(), RESPONSE);
    drop(second);
    assert_eq!(host.reserved(), 0);
    println!("concurrent admission: one refusal, two live aggregates after retry, one cancelled");
    println!("both encoders refused at capacity, both replies verified after shedding and replay");
}

async fn progress(path: &str, capacity: usize) {
    let host: Arc<dyn MemoryPool> = Arc::new(GreedyMemoryPool::new(capacity));
    let workers = Arc::new([
        Worker::new(&host, path).await,
        Worker::new(&host, path).await,
    ]);
    let start = Arc::new(Barrier::new(2));
    let mut tasks = JoinSet::new();
    for index in 0..2 {
        let workers = workers.clone();
        let start = start.clone();
        tasks.spawn(async move {
            start.wait().await;
            (index, workers[index].deliver().await)
        });
    }

    let (slow_client, next) = if capacity == 2 * QUERY {
        finish_in_turn(&host, &workers, &mut tasks).await
    } else {
        // At exactly 34 MiB both can hold their work and output grants.
        for worker in workers.iter() {
            worker.wait_until_live().await;
        }
        assert_eq!(host.reserved(), capacity);
        for worker in workers.iter() {
            worker.gate.resume.notify_one();
        }
        let (_, first) = tasks.join_next().await.unwrap().unwrap();
        let (_, second) = tasks.join_next().await.unwrap().unwrap();
        (first.unwrap(), second.unwrap())
    };
    assert_eq!(host.reserved(), 2 * RESPONSE);
    for worker in workers.iter() {
        worker.check_released();
        assert_eq!(worker.gate.scans.load(Ordering::SeqCst), 1);
    }
    verify(slow_client.get());
    verify(next.get());
    drop(next);
    assert_eq!(host.reserved(), RESPONSE);
    drop(slow_client);
    assert_eq!(host.reserved(), 0);
    println!(
        "prepaid completion ({} MiB): two scans, two verified replies, no discarded result or replay",
        capacity >> 20
    );
}

// Same 32 MiB as the negative control. Keep at most one waiting request
// and retry it once, only after the admitted task has handed off its reply.
async fn finish_in_turn(
    host: &Arc<dyn MemoryPool>,
    workers: &[Worker; 2],
    tasks: &mut JoinSet<(usize, Result<Reply, Refusal>)>,
) -> (Reply, Reply) {
    let (waiting, result) = tasks.join_next().await.unwrap().unwrap();
    assert!(matches!(result, Err(AdmissionError::Reservation(_))));
    let second = &workers[waiting];
    assert_eq!(second.probe.trace.lock().unwrap().registrations, 0);
    assert_eq!(second.gate.scans.load(Ordering::SeqCst), 0);
    let first = &workers[1 - waiting];
    first.wait_until_live().await;
    assert_eq!(host.reserved(), QUERY + RESPONSE);

    // Take every remaining byte before allowing the aggregate to complete.
    // Any attempt to acquire a fresh response grant here must fail.
    let busy = admit(host, "background", QUERY - RESPONSE, || {
        Ok::<_, Infallible>(())
    })
    .unwrap();
    assert_eq!(host.reserved(), 2 * QUERY);
    first.gate.resume.notify_one();
    let (_, reply) = tasks.join_next().await.unwrap().unwrap();
    let slow_client = reply.unwrap();
    first.check_released();
    assert_eq!(host.reserved(), QUERY);
    drop(busy);
    assert_eq!(host.reserved(), RESPONSE);

    // Keep the first client's bytes alive throughout the second query.
    second.gate.resume.notify_one();
    (slow_client, second.deliver().await.unwrap())
}

async fn cancel_prepaid(path: &str) {
    let host: Arc<dyn MemoryPool> = Arc::new(GreedyMemoryPool::new(QUERY + RESPONSE));
    let worker = Arc::new(Worker::new(&host, path).await);
    let active = worker.clone();
    let task = tokio::spawn(async move { active.deliver().await });
    worker.wait_until_live().await;
    assert_eq!(host.reserved(), QUERY + RESPONSE);
    task.abort();
    assert!(matches!(task.await, Err(e) if e.is_cancelled()));
    worker.check_released();
    assert_eq!(
        host.reserved(),
        0,
        "cancelled task leaked its completion grant"
    );
}

pub(super) fn check(path: &str) {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            tokio::time::timeout(Duration::from_secs(30), async {
                race(path).await;
                progress(path, 2 * QUERY).await;
                progress(path, 2 * (QUERY + RESPONSE)).await;
                cancel_prepaid(path).await;
            })
            .await
            .expect("concurrent query stalled at an admission or EOF boundary");
        });
}
