//! Optional batch boundaries inside the already checked single aggregate.
//! Each worker owns separate counters and preallocated storage. No allocator hooks.
use crate::Result;
use datafusion::{
    arrow::{datatypes::SchemaRef, record_batch::RecordBatch},
    common::{DataFusionError, Result as EngineResult, tree_node::TreeNodeRecursion},
    execution::{TaskContext, memory_pool::MemoryPool},
    physical_plan::{
        ChildrenPropertiesMode, DisplayAs, DisplayFormatType, ExecutionPlan, PhysicalExpr,
        PlanProperties, RecordBatchStream, ReplaceChildrenOptions, SendableRecordBatchStream,
    },
};
use futures_core::Stream;
use serde::Serialize;
use std::{
    fmt,
    fs::File,
    io,
    os::unix::fs::FileExt,
    pin::Pin,
    sync::{Arc, Mutex, OnceLock, mpsc},
    task::{Context, Poll},
    time::{Duration, Instant},
};

#[derive(Debug, Serialize)]
struct Mark {
    stage: &'static str,
    completed: usize,
    engine: usize,
    start_ns: u128,
    current: u64,
    peak: u64,
    end_ns: u128,
}

// Only the large worker signals. Capacity one keeps it independent of the
// small worker even in controls, where the receiver never waits.
const BOUNDARY: usize = 224;

#[derive(Debug)]
enum Release {
    Large(mpsc::SyncSender<()>),
    Small {
        signal: Mutex<mpsc::Receiver<()>>,
        hold: bool,
    },
}

impl Release {
    fn pair(hold: bool) -> [Self; 2] {
        let (send, receive) = mpsc::sync_channel(1);
        [
            Self::Small {
                signal: Mutex::new(receive),
                hold,
            },
            Self::Large(send),
        ]
    }

    fn completed(&self, count: usize) -> io::Result<()> {
        if count == BOUNDARY
            && let Self::Large(send) = self
        {
            send.try_send(()).map_err(io::Error::other)?;
        }
        Ok(())
    }

    fn before_drop(&self, timeout: Duration) -> Result<()> {
        if let Self::Small { signal, hold: true } = self {
            signal
                .lock()
                .map_err(|_| "release lock poisoned")?
                .recv_timeout(timeout)?;
        }
        Ok(())
    }
}

#[derive(Debug, Serialize)]
pub(crate) struct Trace {
    #[serde(skip)]
    clock: OnceLock<Instant>,
    #[serde(skip)]
    current: File,
    #[serde(skip)]
    peak: File,
    #[serde(skip)]
    wave: Option<crate::wave::Boundary>,
    #[serde(skip)]
    release: Option<Release>,
    marks: Mutex<Vec<Mark>>,
}

fn counter(file: &File) -> io::Result<u64> {
    let mut buf = [0; 32];
    let len = file.read_at(&mut buf, 0)?;
    std::str::from_utf8(&buf[..len])
        .ok()
        .and_then(|s| s.trim().parse().ok())
        .ok_or_else(|| io::ErrorKind::InvalidData.into())
}

impl Trace {
    pub fn pair(indices: [usize; 2], hold: Option<bool>) -> Result<[Arc<Self>; 2]> {
        let [a, b] = match hold {
            None => [None, None],
            Some(hold) => {
                let [small, large] = Release::pair(hold).map(Some);
                match indices {
                    [0, 1] => [small, large],
                    [1, 0] => [large, small],
                    _ => return Err("work release requires a mixed pair".into()),
                }
            }
        };
        Ok([Self::new(a, None)?, Self::new(b, None)?])
    }

    pub fn wave(boundary: crate::wave::Boundary) -> Result<Arc<Self>> {
        Self::new(None, Some(boundary))
    }

    fn new(release: Option<Release>, wave: Option<crate::wave::Boundary>) -> Result<Arc<Self>> {
        let path = savu::cgroup::read().map_err(|e| format!("{e:?}"))?.cgroup;
        Ok(Arc::new(Self {
            wave,
            release,
            clock: OnceLock::new(),
            current: File::open(path.join("memory.current"))?,
            peak: File::open(path.join("memory.peak"))?,
            marks: Mutex::new(Vec::with_capacity(460)),
        }))
    }

    pub fn start(&self, epoch: Instant) -> Result<()> {
        self.clock
            .set(epoch)
            .map_err(|_| "trace already started".into())
    }

    fn record(&self, stage: &'static str, completed: usize, engine: usize) -> io::Result<()> {
        let clock = self.clock.get().ok_or(io::ErrorKind::InvalidInput)?;
        let mark = Mark {
            stage,
            completed,
            engine,
            start_ns: clock.elapsed().as_nanos(),
            current: counter(&self.current)?,
            peak: counter(&self.peak)?,
            end_ns: clock.elapsed().as_nanos(),
        };
        let mut marks = self.marks.lock().map_err(|_| io::ErrorKind::Other)?;
        if marks.len() == marks.capacity() {
            return Err(io::ErrorKind::StorageFull.into());
        }
        marks.push(mark);
        Ok(())
    }

    pub fn before_drop(&self) -> Result<()> {
        if let Some(release @ Release::Small { .. }) = &self.release {
            release.before_drop(Duration::from_secs(2))?;
            self.stage("before_drop")?;
        }
        Ok(())
    }

    pub fn stage(&self, name: &'static str) -> io::Result<()> {
        self.record(name, 0, 0)?;
        if let Some(wave) = &self.wave {
            wave.stage(name)?;
        }
        Ok(())
    }
}

// Install directly above the existing scan, after the normal plan guard.
// Projection, aggregate, source, ordering and partitioning are retained.
pub fn instrument(
    plan: Arc<dyn ExecutionPlan>,
    trace: Arc<Trace>,
    pool: Arc<dyn MemoryPool>,
    batch: usize,
) -> EngineResult<Arc<dyn ExecutionPlan>> {
    if plan.name() == "DataSourceExec" {
        return Ok(Arc::new(Boundary {
            input: plan,
            trace,
            pool,
            batch,
        }));
    }
    let child = plan.children()[0].clone();
    plan.replace_children(
        vec![instrument(child, trace, pool, batch)?],
        ReplaceChildrenOptions::new(ChildrenPropertiesMode::Keep),
    )
}

#[derive(Debug)]
struct Boundary {
    input: Arc<dyn ExecutionPlan>,
    trace: Arc<Trace>,
    pool: Arc<dyn MemoryPool>,
    batch: usize,
}

impl DisplayAs for Boundary {
    fn fmt_as(&self, _: DisplayFormatType, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl ExecutionPlan for Boundary {
    fn name(&self) -> &'static str {
        "BatchBoundary"
    }
    fn properties(&self) -> &Arc<PlanProperties> {
        self.input.properties()
    }
    fn children(&self) -> Vec<&Arc<dyn ExecutionPlan>> {
        vec![&self.input]
    }
    fn apply_expressions(
        &self,
        _: &mut dyn FnMut(&Arc<dyn PhysicalExpr>) -> EngineResult<TreeNodeRecursion>,
    ) -> EngineResult<TreeNodeRecursion> {
        Ok(TreeNodeRecursion::Continue)
    }
    fn with_new_children(
        self: Arc<Self>,
        _: Vec<Arc<dyn ExecutionPlan>>,
    ) -> EngineResult<Arc<dyn ExecutionPlan>> {
        Err(DataFusionError::Plan(
            "cannot rewrite the observed scan".into(),
        ))
    }
    fn execute(
        &self,
        partition: usize,
        context: Arc<TaskContext>,
    ) -> EngineResult<SendableRecordBatchStream> {
        Ok(Box::pin(Observed {
            input: self.input.execute(partition, context)?,
            trace: self.trace.clone(),
            pool: self.pool.clone(),
            batch: self.batch,
            delivered: 0,
            finished: false,
        }))
    }
}

struct Observed {
    input: SendableRecordBatchStream,
    trace: Arc<Trace>,
    pool: Arc<dyn MemoryPool>,
    batch: usize,
    delivered: usize,
    finished: bool,
}

impl RecordBatchStream for Observed {
    fn schema(&self) -> SchemaRef {
        self.input.schema()
    }
}

impl Stream for Observed {
    type Item = EngineResult<RecordBatch>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        if self.finished {
            return Poll::Ready(None);
        }
        let next = std::task::ready!(self.input.as_mut().poll_next(cx));
        // At end of input the last batch has been consumed but output has not
        // been requested. Never count another boundary for a pending poll.
        if let Some(wave) = &self.trace.wave {
            if wave.before_sample(self.delivered)? {
                self.trace
                    .record("batch", self.delivered, self.pool.reserved())?;
                wave.after_sample(self.delivered)?;
            }
        } else {
            self.trace
                .record("batch", self.delivered, self.pool.reserved())?;
        }
        if let Some(release) = &self.trace.release {
            release.completed(self.delivered)?;
        }
        if let Some(Ok(ref b)) = next {
            if b.num_rows() != self.batch {
                return Poll::Ready(Some(Err(DataFusionError::Plan(
                    "unexpected input batch".into(),
                ))));
            }
            self.delivered += 1;
        } else {
            self.finished = true;
        }
        Poll::Ready(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_large_completed_boundary_permits_release() {
        let [small, large] = Release::pair(true);
        small.completed(224).unwrap();
        large.completed(223).unwrap();
        assert!(small.before_drop(Duration::ZERO).is_err());
        large.completed(224).unwrap();
        small.before_drop(Duration::ZERO).unwrap();
        assert!(small.before_drop(Duration::ZERO).is_err());
    }

    #[test]
    fn control_does_not_wait_and_signal_does_not_block() {
        let [small, large] = Release::pair(false);
        small.before_drop(Duration::ZERO).unwrap();
        large.completed(224).unwrap();
        assert!(Trace::pair([1, 1], Some(true)).is_err());
    }
}
