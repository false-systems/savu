// SPDX-License-Identifier: Apache-2.0
//! A single-partition GROUP BY at a hash-table capacity boundary.
//! No Savu, storage access, cgroup or allocator instrumentation required.
use datafusion::{
    arrow::{
        array::{Array, Int64Array},
        datatypes::{DataType, Field, Schema},
        record_batch::RecordBatch,
    },
    common::{DataFusionError, Result},
    datasource::MemTable,
    execution::{
        disk_manager::{DiskManagerBuilder, DiskManagerMode},
        memory_pool::{GreedyMemoryPool, MemoryLimit, MemoryPool, MemoryReservation},
        runtime_env::RuntimeEnvBuilder,
    },
    physical_plan::{self, displayable},
    prelude::{SessionConfig, SessionContext},
};
use std::fmt;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering::SeqCst},
};

const GROUPS: usize = 229_376;
const ROWS: usize = GROUPS * 8;
const BATCH: usize = 4096;

#[derive(Debug)]
struct Pool {
    inner: GreedyMemoryPool,
    peak: AtomicUsize,
    refused: AtomicUsize,
}

impl fmt::Display for Pool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.inner.fmt(f)
    }
}

impl MemoryPool for Pool {
    fn name(&self) -> &str {
        "observed"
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
    fn grow(&self, r: &MemoryReservation, n: usize) {
        self.inner.grow(r, n);
        self.peak.fetch_max(self.reserved(), SeqCst);
    }
    fn try_grow(&self, r: &MemoryReservation, n: usize) -> Result<()> {
        self.inner.try_grow(r, n).inspect_err(|_| {
            self.refused.fetch_add(1, SeqCst);
        })?;
        self.peak.fetch_max(self.reserved(), SeqCst);
        Ok(())
    }
}

async fn execute(pool: Arc<Pool>, duplicate_last: bool) -> Result<Vec<RecordBatch>> {
    let runtime = RuntimeEnvBuilder::new()
        .with_memory_pool(pool)
        .with_disk_manager_builder(
            DiskManagerBuilder::default().with_mode(DiskManagerMode::Disabled),
        )
        .build_arc()?;
    let ctx = SessionContext::new_with_config_rt(
        SessionConfig::new()
            .with_target_partitions(1)
            .with_batch_size(ROWS),
        runtime,
    );
    let schema = Arc::new(Schema::new(vec![Field::new("key", DataType::Int64, false)]));
    let mut batches = Vec::new();
    for start in (0..ROWS).step_by(BATCH) {
        let mut keys: Vec<i64> = (start..start + BATCH).map(|i| (i / 8) as i64).collect();
        if start + BATCH == ROWS {
            keys[BATCH - 8..].fill(0);
            keys[BATCH - 1 - usize::from(duplicate_last)] = (GROUPS - 1) as i64;
        }
        batches.push(RecordBatch::try_new(
            schema.clone(),
            vec![Arc::new(Int64Array::from(keys))],
        )?);
    }
    ctx.register_table("t", Arc::new(MemTable::try_new(schema, vec![batches])?))?;
    let plan = ctx
        .sql("SELECT key, COUNT(*) AS n FROM t GROUP BY key")
        .await?
        .create_physical_plan()
        .await?;
    let tree = displayable(plan.as_ref()).indent(false).to_string();
    assert_eq!(
        tree.matches("AggregateExec: mode=Single,").count(),
        1,
        "{tree}"
    );
    physical_plan::collect(plan, ctx.task_ctx()).await
}

fn trial(duplicate_last: bool, limit: usize) -> Result<()> {
    let pool = Arc::new(Pool {
        inner: GreedyMemoryPool::new(limit),
        peak: AtomicUsize::new(0),
        refused: AtomicUsize::new(0),
    });
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let result = runtime.block_on(execute(pool.clone(), duplicate_last));
    let peak = pool.peak.load(SeqCst);
    let refused = pool.refused.load(SeqCst);
    assert_eq!(pool.reserved(), 0);
    let order = if duplicate_last {
        "last-duplicate"
    } else {
        "last-new"
    };
    if limit == 1 || (limit == 9 << 20 && result.is_err()) {
        let error = result.unwrap_err();
        assert!(
            refused > 0 && matches!(error.find_root(), DataFusionError::ResourcesExhausted(_)),
            "{error}"
        );
        println!("{order} limit={limit} peak={peak} refused={refused} final=0");
        return Ok(());
    }
    let output = result?;
    assert!(peak > 0 && peak <= limit);
    assert_eq!(refused, 0);
    let mut seen = vec![false; GROUPS];
    for batch in &output {
        let column = |i| {
            batch
                .column(i)
                .as_any()
                .downcast_ref::<Int64Array>()
                .unwrap()
        };
        assert_eq!(column(0).null_count(), 0);
        assert_eq!(column(1).null_count(), 0);
        for (&key, &count) in column(0).values().iter().zip(column(1).values()) {
            let k = key as usize;
            assert!(!std::mem::replace(&mut seen[k], true));
            assert_eq!(
                count,
                if k == 0 {
                    15
                } else if k == GROUPS - 1 {
                    1
                } else {
                    8
                }
            );
        }
    }
    assert!(seen.into_iter().all(|v| v));
    let first = output[0]
        .column(0)
        .as_any()
        .downcast_ref::<Int64Array>()
        .unwrap();
    assert!(first.len() > 1);
    let capacity = first.values().inner().capacity();
    let slice = first.slice(0, 1);
    let value = slice.value(0);
    assert_eq!(
        first.values().inner().as_ptr(),
        slice.values().inner().as_ptr()
    );
    drop(output);
    assert_eq!(slice.value(0), value);
    assert_eq!(slice.values().inner().capacity(), capacity);
    assert_eq!(pool.reserved(), 0);
    println!("{order} limit={limit} peak={peak} final=0 slice_bytes=8 backing_capacity={capacity}");
    Ok(())
}

#[test]
fn reservation_lifetime_and_order() -> Result<()> {
    // The middle budget is diagnostic. An implementation may change the peak.
    for limit in [64 << 20, 9 << 20, 1] {
        trial(false, limit)?;
        trial(true, limit)?;
    }
    Ok(())
}
