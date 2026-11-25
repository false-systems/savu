//! Closed, experimental fixture runner. Not a production admission API.
//! Sink-owned allocations and host integration are outside its lease.
#![forbid(unsafe_code)]

mod policy;
pub use policy::{Governor, INPUT_SLACK, Mode, Rejected, SLACK, Status};
#[path = "../../../crates/savu/examples/support/string_keys.rs"]
mod string_keys;

use datafusion::{
    arrow::{
        array::{Array, Int64Array, StringArray},
        datatypes::{DataType, Field, Schema},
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
        ExecutionPlan, SendableRecordBatchStream,
        aggregates::{AggregateExec, AggregateMode},
        stream::RecordBatchStreamAdapter,
        streaming::PartitionStream,
    },
    prelude::{SessionConfig, SessionContext},
};
use datafusion_execution::memory_pool::MemoryPool;
use futures::{Future, FutureExt};
use policy::{Lease, QueryPool, Role, error};
use std::{
    any::Any,
    fmt,
    io::{self, Write},
    panic::AssertUnwindSafe,
    pin::Pin,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    task::{Context, Poll},
};

pub const ROWS: usize = 16_000_000;
pub const BATCH: usize = 8192;
pub const LIMIT: usize = 4 << 30;
pub const MARGIN: usize = 64 << 20;
pub const POOL: usize = 3 << 30;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Count,
    Sum,
    Fixed,
    Varying,
}
impl Shape {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "count" => Some(Self::Count),
            "sum" => Some(Self::Sum),
            "fixed" => Some(Self::Fixed),
            "varying" => Some(Self::Varying),
            _ => None,
        }
    }
    pub fn factor(self) -> (usize, usize) {
        match self {
            Self::Count => (67, 30),
            Self::Sum => (75, 38),
            Self::Fixed => (127, 56),
            Self::Varying => (143, 72),
        }
    }
    pub fn batch_byte_bound(self) -> usize {
        match self {
            Self::Count | Self::Sum => 8 * BATCH,
            Self::Fixed => 20 * BATCH + 4,
            Self::Varying => 36 * BATCH + 4,
        }
    }
    fn case(self) -> Option<string_keys::Case> {
        string_keys::Case::parse(match self {
            Self::Fixed => Some("string-fixed"),
            Self::Varying => Some("string-varying"),
            _ => None,
        })
        .expect("static key case")
    }
    pub fn name(self) -> &'static str {
        self.case()
            .map_or(if self == Self::Sum { "sum" } else { "count" }, |c| {
                c.name()
            })
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Request {
    pub shape: Shape,
    pub groups: usize,
    pub batch_rows: usize,
    pub partitions: usize,
    pub spill: bool,
    pub cancel: bool,
}
impl Request {
    pub fn new(shape: Shape, groups: usize) -> Self {
        Self {
            shape,
            groups,
            batch_rows: BATCH,
            partitions: 1,
            spill: false,
            cancel: false,
        }
    }
    fn validate(self, tiny: bool) -> datafusion::common::Result<()> {
        if self.partitions != 1 || self.spill {
            return Err(error("unsupported partitions or spilling"));
        }
        if !tiny
            && !cfg!(all(
                target_os = "linux",
                target_arch = "aarch64",
                target_endian = "little"
            ))
        {
            return Err(error(
                "unsupported target; requires Linux aarch64 little endian",
            ));
        }
        if !tiny && !env!("PINNED_BUILD").eq("yes") {
            return Err(error("unsupported dependency or compiler version"));
        }
        if self.groups == 0 || self.groups > ROWS || self.batch_rows == 0 {
            return Err(error("invalid input dimensions"));
        }
        if !tiny
            && !([1_000_000, 2_000_000, 8_000_000, 16_000_000].contains(&self.groups)
                || self.shape == Shape::Count && [1_048_576, 1_048_577].contains(&self.groups))
        {
            return Err(error("group configuration outside datasheet"));
        }
        if self.cancel && !tiny && (self.shape != Shape::Count || self.groups != 8_000_000) {
            return Err(error("unsupported cancellation path"));
        }
        Ok(())
    }
}

/// An execution owns the same lease as its result, failure or cancelled state.
/// It never exposes an engine plan, context, pool, schema or Arrow owner.
/// ```compile_fail
/// fn escape(e: &savu_input_consumer::Execution) { let _ = e.pool(); }
/// ```
/// ```compile_fail
/// fn escape(e: &savu_input_consumer::Execution) { let _ = &e.future; }
/// ```
pub struct Execution {
    future: Pin<Box<dyn Future<Output = Result<ResultHandle, Failure>> + Send>>,
    lease: Arc<Lease>,
}
impl Future for Execution {
    type Output = Result<ResultHandle, Failure>;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        self.future.as_mut().poll(cx)
    }
}
impl Execution {
    pub fn cancel(self) -> Cancelled {
        let Self { future, lease } = self;
        lease.governor.mark("BeforeCancellationDrop");
        drop(future);
        lease.governor.mark("CancelledExecutionDropped");
        Cancelled { lease }
    }
    pub fn cancellation_ready(&self) -> bool {
        // The gate is derived from a reservation event, never a timer.
        self.lease.governor.status().current == 129_048_576 + 369_164_288
    }
}

/// Clones retain the same query. No Arrow owner is accessible.
#[derive(Clone)]
pub struct Cancelled {
    lease: Arc<Lease>,
}
impl Cancelled {
    pub fn charge(&self) -> usize {
        self.lease.governor.status().charge
    }
}

/// Failure payload is private and destroyed before the shared query lease.
/// ```compile_fail
/// fn escape(e: &savu_input_consumer::Failure) { let _ = &e.payload; }
/// ```
pub struct Failure {
    payload: Box<dyn Any + Send>,
    lease: Arc<Lease>,
}
impl fmt::Debug for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}
impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(e) = self
            .payload
            .downcast_ref::<datafusion::common::DataFusionError>()
        {
            write!(f, "{e}")
        } else {
            f.write_str("experimental execution panicked; payload retained")
        }
    }
}
impl Failure {
    pub fn charge(&self) -> usize {
        self.lease.governor.status().charge
    }
}

struct ResultOwner {
    batches: Vec<RecordBatch>,
    request: Request,
    rows: usize,
    lease: Arc<Lease>,
}

/// Only scalar validation and sink writing are exposed. Cloning this handle
/// retains the same owner and lease. Sink-owned memory is outside the lease.
/// ```compile_fail
/// fn escape(r: &savu_input_consumer::ResultHandle) { let _ = r.batches(); }
/// ```
/// ```compile_fail
/// fn escape(r: &savu_input_consumer::ResultHandle) { let _ = r.schema(); }
/// ```
/// ```compile_fail
/// fn escape(r: &savu_input_consumer::ResultHandle) { let _ = &r.0; }
/// ```
/// ```compile_fail
/// fn escape(r: savu_input_consumer::ResultHandle) { let _ = r.into_inner(); }
/// ```
/// ```compile_fail
/// fn escape(r: &savu_input_consumer::ResultHandle) { let _ = &**r; }
/// ```
#[derive(Clone)]
pub struct ResultHandle(Arc<ResultOwner>);

struct InputOwner {
    batches: savu::Admitted<Vec<RecordBatch>>,
    lease: Arc<Lease>,
}
/// Opaque owned input. No Arrow owner or schema can be borrowed or extracted.
/// ```compile_fail
/// fn escape(i: &savu_input_consumer::InputHandle) { let _ = &i.0; }
/// ```
/// ```compile_fail
/// fn escape(i: &savu_input_consumer::InputHandle) { let _ = i.batches(); }
/// ```
/// ```compile_fail
/// fn escape(i: &savu_input_consumer::InputHandle) { let _ = i.schema(); }
/// ```
/// ```compile_fail
/// fn escape(i: savu_input_consumer::InputHandle) { let _ = i.into_inner(); }
/// ```
#[derive(Clone)]
pub struct InputHandle(Arc<InputOwner>);
impl InputHandle {
    pub fn row_count(&self) -> usize {
        self.0.batches.get().iter().map(RecordBatch::num_rows).sum()
    }
    pub fn charge(&self) -> usize {
        self.0.lease.governor.status().charge
    }
}
impl ResultHandle {
    pub fn row_count(&self) -> usize {
        self.0.batches.iter().map(RecordBatch::num_rows).sum()
    }
    pub fn charge(&self) -> usize {
        self.0.lease.governor.status().charge
    }
    /// Checks every key, count, optional sum and uniqueness. Temporary validation
    /// storage is destroyed before returning; it cannot escape through this API.
    pub fn validate(&self) -> Result<(), String> {
        let groups = self.0.request.groups;
        let mut seen = vec![false; groups];
        let mut count = 0;
        for b in &self.0.batches {
            let counts = b
                .column(1)
                .as_any()
                .downcast_ref::<Int64Array>()
                .ok_or("count type")?;
            let sums = if self.0.request.shape == Shape::Sum {
                Some(
                    b.column(2)
                        .as_any()
                        .downcast_ref::<Int64Array>()
                        .ok_or("sum type")?,
                )
            } else {
                None
            };
            for row in 0..b.num_rows() {
                let key = key_number(b, row, self.0.request.shape)?;
                if key >= groups || seen[key] {
                    return Err("missing or duplicate key".into());
                }
                seen[key] = true;
                count += 1;
                let expected =
                    (self.0.rows / groups + usize::from(key < self.0.rows % groups)) as i64;
                if counts.is_null(row)
                    || counts.value(row) != expected
                    || sums.is_some_and(|s| s.is_null(row) || s.value(row) != expected * key as i64)
                {
                    return Err("incorrect aggregate value".into());
                }
            }
        }
        if count != groups {
            return Err("wrong group count".into());
        }
        Ok(())
    }
    /// Writes headerless CSV for these four numeric/ASCII schemas. No Arrow
    /// owner is lent to the sink. Allocation by the sink belongs to its caller
    /// and is not charged to or covered by this query lease.
    pub fn write_to(&self, sink: &mut impl Write) -> io::Result<()> {
        for b in &self.0.batches {
            let counts = b
                .column(1)
                .as_any()
                .downcast_ref::<Int64Array>()
                .expect("validated schema");
            for row in 0..b.num_rows() {
                if self.0.request.shape.case().is_some() {
                    write!(
                        sink,
                        "{}",
                        b.column(0)
                            .as_any()
                            .downcast_ref::<StringArray>()
                            .expect("validated schema")
                            .value(row)
                    )?;
                } else {
                    write!(
                        sink,
                        "{}",
                        b.column(0)
                            .as_any()
                            .downcast_ref::<Int64Array>()
                            .expect("validated schema")
                            .value(row)
                    )?;
                }
                write!(sink, ",{}", counts.value(row))?;
                if self.0.request.shape == Shape::Sum {
                    write!(
                        sink,
                        ",{}",
                        b.column(2)
                            .as_any()
                            .downcast_ref::<Int64Array>()
                            .expect("validated schema")
                            .value(row)
                    )?;
                }
                writeln!(sink)?;
            }
        }
        Ok(())
    }
}
fn key_number(b: &RecordBatch, row: usize, shape: Shape) -> Result<usize, String> {
    if let Some(case) = shape.case() {
        let a = b
            .column(0)
            .as_any()
            .downcast_ref::<StringArray>()
            .ok_or("key type")?;
        if a.is_null(row) {
            return Err("null key".into());
        }
        case.decode(a.value(row)).map_err(|e| e.to_string())
    } else {
        let a = b
            .column(0)
            .as_any()
            .downcast_ref::<Int64Array>()
            .ok_or("key type")?;
        if a.is_null(row) {
            return Err("null key".into());
        }
        usize::try_from(a.value(row)).map_err(|e| e.to_string())
    }
}

pub fn start(governor: &Arc<Governor>, request: Request) -> Result<Execution, Rejected> {
    begin(governor, request, false).map_err(|e| Rejected(e.to_string()))
}
fn begin(
    governor: &Arc<Governor>,
    request: Request,
    tiny: bool,
) -> datafusion::common::Result<Execution> {
    request.validate(tiny)?;
    if !tiny && !governor.profile_limits() {
        return Err(error("limits outside experimental profile"));
    }
    let lease = governor.register(request.shape.factor())?;
    let keep = lease.clone();
    let future = async move {
        match AssertUnwindSafe(workload(request, tiny, keep.clone()))
            .catch_unwind()
            .await
        {
            Ok(Ok(batches)) => {
                keep.governor.result_metadata(
                    batches.iter().map(RecordBatch::num_rows).sum(),
                    batches
                        .iter()
                        .flat_map(|b| b.columns())
                        .map(|a| a.get_buffer_memory_size())
                        .sum(),
                );
                keep.watch(&batches);
                Ok(ResultHandle(Arc::new(ResultOwner {
                    batches,
                    request,
                    rows: if tiny { 48 } else { ROWS },
                    lease: keep,
                })))
            }
            Ok(Err(e)) => Err(Failure {
                payload: Box::new(e),
                lease: keep,
            }),
            Err(payload) => Err(Failure {
                payload,
                lease: keep,
            }),
        }
    };
    Ok(Execution {
        future: Box::pin(future),
        lease,
    })
}

#[derive(Debug)]
struct GatedInput {
    schema: Arc<Schema>,
    batches: Vec<RecordBatch>,
    cancel: Arc<AtomicBool>,
}
impl PartitionStream for GatedInput {
    fn schema(&self) -> &Arc<Schema> {
        &self.schema
    }
    fn execute(&self, _: Arc<TaskContext>) -> SendableRecordBatchStream {
        let mut batches = self.batches.clone().into_iter();
        let cancel = self.cancel.clone();
        Box::pin(RecordBatchStreamAdapter::new(
            self.schema.clone(),
            futures::stream::poll_fn(move |_| {
                if cancel.load(Ordering::Acquire) {
                    Poll::Pending
                } else {
                    Poll::Ready(batches.next().map(Ok))
                }
            }),
        ))
    }
}

fn check_batch(b: &RecordBatch, shape: Shape, tiny: bool) -> datafusion::common::Result<()> {
    if b.num_columns() != 1 || b.column(0).null_count() != 0 {
        return Err(error("unsupported schema"));
    }
    let expected = if shape.case().is_some() {
        DataType::Utf8
    } else {
        DataType::Int64
    };
    if b.column(0).data_type() != &expected || b.schema().field(0).is_nullable() {
        return Err(error("unsupported key type/nullability"));
    }
    // This includes full backing allocation capacities, not the visible slice.
    if b.column(0).get_buffer_memory_size() > shape.batch_byte_bound() {
        return Err(error("input backing bytes exceed profile bound"));
    }
    if !tiny && b.num_rows() > BATCH {
        return Err(error("input rows exceed profile bound"));
    }
    Ok(())
}

async fn workload(
    request: Request,
    tiny: bool,
    lease: Arc<Lease>,
) -> datafusion::common::Result<Vec<RecordBatch>> {
    let rows = if tiny { 48 } else { ROWS };
    let shape = request.shape;
    let groups = request.groups;
    let batch = request.batch_rows;
    // Reject the oversized fixture before constructing or handing off a batch.
    let max_bytes = if shape.case().is_some() {
        batch
            .checked_mul(if shape == Shape::Fixed { 20 } else { 36 })
            .and_then(|n| n.checked_add(4))
    } else {
        batch.checked_mul(8)
    };
    if max_bytes.is_none_or(|n| n > shape.batch_byte_bound()) {
        return Err(error("input backing bytes exceed profile bound"));
    }
    if !tiny && batch != BATCH {
        return Err(error("unsupported batch configuration"));
    }
    let input_pool: Arc<dyn MemoryPool> =
        Arc::new(QueryPool::new(lease.clone(), Role::Input, None));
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
    let input = savu::admit(
        &input_pool,
        "query-original-input",
        original_bytes + (1 << 20),
        || {
            let array: Arc<dyn Array> = if let Some(c) = shape.case() {
                Arc::new(c.original(rows, groups))
            } else {
                Arc::new(Int64Array::from(
                    (0..rows).map(|i| (i % groups) as i64).collect::<Vec<_>>(),
                ))
            };
            RecordBatch::try_new(schema.clone(), vec![array])
        },
    )
    .map_err(|e| error(&e.to_string()))?;
    lease.watch(std::slice::from_ref(input.get()));
    let copied_bytes = value_bytes
        + if shape.case().is_some() {
            4 * (rows + rows.div_ceil(batch))
        } else {
            0
        };
    let copies = savu::admit(
        &input_pool,
        "query-owned-input",
        copied_bytes + (1 << 20),
        || {
            let batches = if shape.case().is_some() {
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
                .map_err(|e| error(&e.to_string()))?
            } else {
                let original = input
                    .get()
                    .column(0)
                    .as_any()
                    .downcast_ref::<Int64Array>()
                    .unwrap();
                (0..rows)
                    .step_by(batch)
                    .map(|start| {
                        let values = original.values()[start..(start + batch).min(rows)].to_vec();
                        RecordBatch::try_new(
                            schema.clone(),
                            vec![Arc::new(Int64Array::from(values))],
                        )
                        .map_err(Into::into)
                    })
                    .collect::<datafusion::common::Result<Vec<_>>>()?
            };
            for b in &batches {
                check_batch(b, shape, tiny)?;
            }
            Ok::<_, datafusion::common::DataFusionError>(batches)
        },
    )
    .map_err(|e| error(&e.to_string()))?;
    lease.watch(copies.get());
    let copies = InputHandle(Arc::new(InputOwner {
        batches: copies,
        lease: lease.clone(),
    }));
    drop(input);
    lease.governor.mark("OriginalInputDropped");
    lease.register_query()?;
    let qp = Arc::new(QueryPool::new(
        lease.clone(),
        Role::Query,
        request.cancel.then_some(369_164_288),
    ));
    let cancel = qp.cancel.clone();
    let pool: Arc<dyn MemoryPool> = qp;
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
    if request.cancel {
        ctx.register_table(
            "t",
            Arc::new(StreamingTable::try_new(
                schema.clone(),
                vec![Arc::new(GatedInput {
                    schema: schema.clone(),
                    batches: copies.0.batches.get().clone(),
                    cancel,
                })],
            )?),
        )?;
    } else {
        ctx.register_table(
            "t",
            Arc::new(MemTable::try_new(
                schema.clone(),
                vec![copies.0.batches.get().clone()],
            )?),
        )?;
    }
    let sql = if shape == Shape::Sum {
        "SELECT key, COUNT(*), SUM(key) FROM t GROUP BY key"
    } else {
        "SELECT key, COUNT(*) FROM t GROUP BY key"
    };
    let plan = ctx.sql(sql).await?.create_physical_plan().await?;
    check_plan(plan.as_ref(), shape, request.cancel)?;
    eprintln!(
        "{}",
        datafusion::physical_plan::displayable(plan.as_ref()).indent(true)
    );
    let output = datafusion::physical_plan::collect(plan, ctx.task_ctx()).await?;
    if request.cancel {
        return Err(error("completed before cancellation trigger"));
    }
    drop(ctx.deregister_table("t")?);
    drop(ctx);
    drop(copies);
    drop(schema);
    drop(pool);
    Ok(output)
}

fn check_plan(
    plan: &dyn ExecutionPlan,
    shape: Shape,
    cancel: bool,
) -> datafusion::common::Result<()> {
    let aggregate = if plan.name() == "ProjectionExec" {
        let children = plan.children();
        if children.len() != 1 {
            return Err(error("unsupported projection"));
        }
        children[0].as_ref()
    } else {
        plan
    };
    let a = (aggregate as &dyn Any)
        .downcast_ref::<AggregateExec>()
        .ok_or_else(|| error("not a single aggregate"))?;
    if a.mode() != &AggregateMode::Single
        || a.group_expr().expr().len() != 1
        || a.aggr_expr().len() != if shape == Shape::Sum { 2 } else { 1 }
    {
        return Err(error("unsupported aggregate mode or arity"));
    }
    let children = a.children();
    if children.len() != 1
        || children[0].name()
            != if cancel {
                "StreamingTableExec"
            } else {
                "DataSourceExec"
            }
        || !children[0].children().is_empty()
    {
        return Err(error("unsupported input physical plan"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_four_tiny_results_and_clone_retirement() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        for (mode, shape) in [Mode::Unified, Mode::Split].into_iter().flat_map(|mode| {
            [Shape::Count, Shape::Sum, Shape::Fixed, Shape::Varying].map(|shape| (mode, shape))
        }) {
            let g = Governor::with_mode(mode, LIMIT, MARGIN, false).unwrap();
            let mut request = Request::new(shape, 19);
            request.batch_rows = 8;
            let r = rt.block_on(begin(&g, request, true).unwrap()).unwrap();
            let weak: Vec<_> =
                r.0.batches
                    .iter()
                    .flat_map(|b| b.columns().iter().map(Arc::downgrade))
                    .collect();
            *g.retirement_check.lock().unwrap() = Some(Box::new(move || {
                assert!(
                    weak.iter().all(|w| w.upgrade().is_none()),
                    "result array survives retirement"
                );
            }));
            assert_eq!(r.row_count(), 19);
            r.validate().unwrap();
            let mut sink = Vec::new();
            r.write_to(&mut sink).unwrap();
            assert_eq!(sink.iter().filter(|b| **b == b'\n').count(), 19);
            let other = r.clone();
            drop(r);
            assert!(g.status().live);
            drop(other);
            assert!(!g.status().live);
            assert_eq!(g.status().current, 0);
            assert_eq!(
                g.status().retirements,
                if mode == Mode::Split { 2 } else { 1 }
            );
        }
    }
    #[test]
    fn input_clones_retain_the_session_and_hide_the_owner() {
        let g = Governor::new(LIMIT, MARGIN, false).unwrap();
        let lease = g.register((1, 1)).unwrap();
        let p: Arc<dyn MemoryPool> = Arc::new(QueryPool::new(lease.clone(), Role::Input, None));
        let batches = savu::admit(&p, "fixture", 4096, || {
            let schema = Arc::new(Schema::new(vec![Field::new("key", DataType::Int64, false)]));
            RecordBatch::try_new(schema, vec![Arc::new(Int64Array::from(vec![1, 2]))])
                .map(|b| vec![b])
        })
        .unwrap();
        lease.watch(batches.get());
        let input = InputHandle(Arc::new(InputOwner {
            batches,
            lease: lease.clone(),
        }));
        let weak = Arc::downgrade(input.0.batches.get()[0].column(0));
        let other = input.clone();
        drop(input);
        drop(p);
        drop(lease);
        assert_eq!(other.row_count(), 2);
        assert!(g.status().live);
        assert!(weak.upgrade().is_some());
        drop(other);
        assert!(weak.upgrade().is_none());
        assert!(!g.status().live);
    }
    #[test]
    fn cancelled_and_failed_owners_keep_lease() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let g = Governor::new(LIMIT, MARGIN, false).unwrap();
        let mut req = Request::new(Shape::Count, 19);
        req.batch_rows = 8;
        let c = begin(&g, req, true).unwrap().cancel();
        let c2 = c.clone();
        drop(c);
        assert!(g.status().live);
        drop(c2);
        assert!(!g.status().live);
        req.batch_rows = ROWS;
        let failed = rt.block_on(begin(&g, req, true).unwrap()).err().unwrap();
        assert!(g.status().live);
        assert!(failed.to_string().contains("backing bytes"));
        drop(failed);
        assert!(!g.status().live);
    }
    #[test]
    fn slice_cannot_evade_byte_bound() {
        let a = Int64Array::from(vec![0; BATCH + 1]);
        let slice = a.slice(0, 1);
        let schema = Arc::new(Schema::new(vec![Field::new("key", DataType::Int64, false)]));
        let batch = RecordBatch::try_new(schema, vec![Arc::new(slice)]).unwrap();
        assert!(check_batch(&batch, Shape::Count, false).is_err());
    }
    #[test]
    fn unsupported_configuration_is_refused() {
        let mut req = Request::new(Shape::Count, 19);
        req.partitions = 2;
        assert!(req.validate(true).is_err());
        req.partitions = 1;
        req.spill = true;
        assert!(req.validate(true).is_err());
        assert_eq!(Shape::parse("join"), None);
    }
    #[test]
    fn tiny_cancellation_plan_uses_the_allowed_streaming_leaf() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let g = Governor::new(LIMIT, MARGIN, false).unwrap();
        let mut r = Request::new(Shape::Count, 19);
        r.batch_rows = 8;
        r.cancel = true;
        let failed = rt.block_on(begin(&g, r, true).unwrap()).err().unwrap();
        assert!(
            failed
                .to_string()
                .contains("completed before cancellation trigger")
        );
        drop(failed);
        assert!(!g.status().live);
    }
    #[test]
    fn cancellation_and_error_destroy_payload_before_retirement() {
        struct Payload {
            g: Arc<Governor>,
            dropped: Arc<AtomicBool>,
        }
        impl Drop for Payload {
            fn drop(&mut self) {
                assert!(self.g.status().live);
                self.dropped.store(true, Ordering::Release);
            }
        }
        let g = Governor::new(LIMIT, MARGIN, false).unwrap();
        let dropped = Arc::new(AtomicBool::new(false));
        let lease = g.register((1, 1)).unwrap();
        let payload = Payload {
            g: g.clone(),
            dropped: dropped.clone(),
        };
        let future = async move {
            let _payload = payload;
            std::future::pending::<Result<ResultHandle, Failure>>().await
        };
        let mut execution = Execution {
            future: Box::pin(future),
            lease,
        };
        let mut cx = Context::from_waker(futures::task::noop_waker_ref());
        assert!(Pin::new(&mut execution).poll(&mut cx).is_pending());
        let cancelled = execution.cancel();
        assert!(dropped.load(Ordering::Acquire));
        assert!(g.status().live);
        drop(cancelled);
        assert!(!g.status().live);
        dropped.store(false, Ordering::Release);
        let lease = g.register((1, 1)).unwrap();
        let failure = Failure {
            payload: Box::new(Payload {
                g: g.clone(),
                dropped: dropped.clone(),
            }),
            lease,
        };
        drop(failure);
        assert!(dropped.load(Ordering::Acquire));
        assert!(!g.status().live);
    }
}
