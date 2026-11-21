//! Reproduce DataFusion's allocation-before-reservation boundary.
//! Modes require a dedicated cgroup with swap disabled: 512 MiB by default,
//! or 4 GiB with the explicit `SAVU_PROBE_LIMITS=scale` profile. `large`
//! currently OOM-kills this process; `bounded` returns a controlled refusal.
//! See docs/pressure-audit.md. This is not a production configuration recipe.
#[path = "support/gap.rs"]
mod gap;
#[path = "support/string_keys.rs"]
mod string_keys;

use datafusion::{
    arrow::{
        array::{Array, Int64Array, StringArray},
        datatypes::{DataType, Field, Schema},
        record_batch::RecordBatch,
    },
    datasource::MemTable,
    execution::{
        disk_manager::{DiskManagerBuilder, DiskManagerMode},
        runtime_env::{RuntimeEnv, RuntimeEnvBuilder},
    },
    prelude::{SessionConfig, SessionContext},
};
use datafusion_execution::memory_pool::{
    GreedyMemoryPool, MemoryConsumer, MemoryLimit, MemoryPool, MemoryReservation,
};
use savu::{PressureError, PressureGuard, PressurePool, admit};
use std::{
    convert::Infallible,
    error::Error,
    fmt,
    process::ExitCode,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

const ROWS: usize = 16_000_000;

#[global_allocator]
static ALLOCATOR: savu::CountingAllocator = savu::CountingAllocator::new(std::alloc::System);

#[derive(Debug)]
struct ObservedPool {
    inner: Arc<dyn MemoryPool>,
    calls: AtomicUsize,
    peak_reserved: AtomicUsize,
}
impl fmt::Display for ObservedPool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.inner.fmt(f)
    }
}
impl MemoryPool for ObservedPool {
    fn name(&self) -> &str {
        "audit"
    }
    fn register(&self, c: &MemoryConsumer) {
        self.inner.register(c);
    }
    fn unregister(&self, c: &MemoryConsumer) {
        self.inner.unregister(c);
    }
    fn grow(&self, r: &MemoryReservation, n: usize) {
        eprintln!(
            "infallible-growth consumer={} bytes={n}",
            r.consumer().name()
        );
        self.inner.grow(r, n);
        self.peak_reserved
            .fetch_max(self.inner.reserved(), Ordering::SeqCst);
    }
    fn shrink(&self, r: &MemoryReservation, n: usize) {
        self.inner.shrink(r, n);
    }
    fn try_grow(&self, r: &MemoryReservation, n: usize) -> datafusion::common::Result<()> {
        let call = self.calls.fetch_add(1, Ordering::SeqCst);
        if call < 8 {
            eprintln!(
                "try-grow call={call} consumer={} bytes={n}",
                r.consumer().name()
            );
        }
        self.inner.try_grow(r, n)?;
        self.peak_reserved
            .fetch_max(self.inner.reserved(), Ordering::SeqCst);
        Ok(())
    }
    fn reserved(&self) -> usize {
        self.inner.reserved()
    }
    fn memory_limit(&self) -> MemoryLimit {
        self.inner.memory_limit()
    }
}

fn batch_configuration(batches: &[RecordBatch], execution_batch_rows: usize) -> serde_json::Value {
    serde_json::json!({
        "kind": "batch_configuration",
        "rows": batches.iter().map(RecordBatch::num_rows).sum::<usize>(),
        "input_batches": batches.len(),
        "largest_input_batch_rows": batches.iter().map(RecordBatch::num_rows).max(),
        "largest_input_batch_value_bytes": batches.iter().map(|b| {
            b.column(0).as_any().downcast_ref::<StringArray>()
                .map_or(b.num_rows() * 8, |a| a.value_data().len())
        }).max(),
        "largest_input_batch_backing_buffer_bytes": batches.iter()
            .map(|b| b.column(0).get_buffer_memory_size()).max(),
        "execution_batch_rows": execution_batch_rows,
    })
}

fn verify_owned_batches(
    original: &Int64Array,
    batches: &[RecordBatch],
) -> Result<(), Box<dyn Error>> {
    let original_start = original.values().as_ptr() as usize;
    let original_end = original_start + original.values().inner().capacity();
    if original.values().inner().strong_count() != 1 {
        return Err("original buffer is still shared".into());
    }
    let mut ranges = Vec::with_capacity(batches.len());
    let mut offset = 0;
    for batch in batches {
        let values = batch
            .column(0)
            .as_any()
            .downcast_ref::<Int64Array>()
            .ok_or("expected Int64 input")?;
        let buffer = values.values().inner();
        let start = buffer.as_ptr() as usize;
        let end = start + buffer.capacity();
        if buffer.strong_count() != 1 || buffer.capacity() != batch.num_rows() * 8 {
            return Err("batch buffer is shared or retains excess capacity".into());
        }
        if start < original_end && original_start < end {
            return Err("batch overlaps the original buffer".into());
        }
        let next = offset + batch.num_rows();
        if original.values().get(offset..next) != Some(values.values().as_ref()) {
            return Err("copied input values differ".into());
        }
        ranges.push((start, end));
        offset = next;
    }
    ranges.sort_unstable();
    if ranges.windows(2).any(|pair| pair[0].1 > pair[1].0) || offset != original.len() {
        return Err("batch buffers overlap or input rows are missing".into());
    }
    Ok(())
}

fn owned_batches(
    schema: &Arc<Schema>,
    original: &Int64Array,
    batch_rows: usize,
) -> Result<Vec<RecordBatch>, Box<dyn Error>> {
    let batches = original
        .values()
        .chunks(batch_rows)
        .map(|chunk| {
            RecordBatch::try_new(
                schema.clone(),
                vec![Arc::new(Int64Array::from(chunk.to_vec()))],
            )
        })
        .collect::<Result<Vec<_>, _>>()?;
    verify_owned_batches(original, &batches)?;
    Ok(batches)
}

fn probe_runtime(
    pool: Arc<dyn MemoryPool>,
    temporary_files: bool,
) -> datafusion::common::Result<Arc<RuntimeEnv>> {
    let builder = RuntimeEnvBuilder::new().with_memory_pool(pool);
    let builder = if temporary_files {
        builder
    } else {
        builder.with_disk_manager_builder(
            DiskManagerBuilder::default().with_mode(DiskManagerMode::Disabled),
        )
    };
    builder.build_arc()
}

#[derive(Clone, Copy, Debug)]
struct ProbeLimits {
    cgroup_bytes: u64,
    pool_bytes: usize,
    guard_margin_bytes: u64,
}

impl ProbeLimits {
    fn from_profile(profile: Option<&str>) -> Result<Self, &'static str> {
        match profile {
            None => Ok(Self {
                cgroup_bytes: 512 << 20,
                pool_bytes: 448 << 20,
                guard_margin_bytes: 32 << 20,
            }),
            Some("scale") => Ok(Self {
                cgroup_bytes: 4 << 30,
                pool_bytes: 3 << 30,
                guard_margin_bytes: 64 << 20,
            }),
            Some(_) => Err("SAVU_PROBE_LIMITS must be unset or scale"),
        }
    }

    fn validate_cgroup(self, memory_max: &str, swap_max: &str) -> Result<(), Box<dyn Error>> {
        if memory_max.trim().parse::<u64>()? != self.cgroup_bytes || swap_max.trim() != "0" {
            return Err("probe cgroup must match its exact limit profile with zero swap".into());
        }
        Ok(())
    }
}

fn count_sum_enabled(value: Option<&str>) -> Result<bool, &'static str> {
    match value {
        None => Ok(false),
        Some("count-sum") => Ok(true),
        Some(_) => Err("SAVU_PROBE_QUERY must be unset or count-sum"),
    }
}

fn validate_sums(batch: &RecordBatch) -> Result<(), Box<dyn Error>> {
    if batch.num_columns() != 3 {
        return Err("COUNT plus SUM result must have three columns".into());
    }
    let column = |index| {
        batch
            .column(index)
            .as_any()
            .downcast_ref::<Int64Array>()
            .ok_or("COUNT plus SUM result must use Int64 columns")
    };
    for ((key, count), sum) in column(0)?
        .iter()
        .zip(column(1)?.iter())
        .zip(column(2)?.iter())
    {
        let expected = key
            .ok_or("null key")?
            .checked_mul(count.ok_or("null count")?)
            .ok_or("expected sum overflow")?;
        if sum != Some(expected) {
            return Err("incorrect grouped sum".into());
        }
    }
    Ok(())
}

fn run(
    rows: usize,
    batch_rows: usize,
    execution_batch_rows: usize,
    owned_groups: Option<usize>,
    temporary_files: bool,
) -> Result<(), Box<dyn Error>> {
    let query_profile = match std::env::var("SAVU_PROBE_QUERY") {
        Ok(value) => Some(value),
        Err(std::env::VarError::NotPresent) => None,
        Err(error) => return Err(error.into()),
    };
    let count_sum = count_sum_enabled(query_profile.as_deref())?;
    let key_profile = match std::env::var("SAVU_PROBE_KEY") {
        Ok(value) => Some(value),
        Err(std::env::VarError::NotPresent) => None,
        Err(error) => return Err(error.into()),
    };
    let string_case = string_keys::Case::parse(key_profile.as_deref())?;
    if string_case.is_some() && (count_sum || owned_groups.is_none() || temporary_files) {
        return Err("string keys require COUNT-only owned-no-spill mode".into());
    }
    if count_sum && (owned_groups.is_none() || temporary_files) {
        return Err("COUNT plus SUM requires owned-no-spill mode".into());
    }
    let profile = match std::env::var("SAVU_PROBE_LIMITS") {
        Ok(value) => Some(value),
        Err(std::env::VarError::NotPresent) => None,
        Err(error) => return Err(error.into()),
    };
    let limits = ProbeLimits::from_profile(profile.as_deref())?;
    let guard = PressureGuard::new(limits.guard_margin_bytes, Duration::from_millis(250))?;
    // Fail closed before allocating the fixture. Do not run the destructive
    // control in a shared service cgroup or against an unspecified limit.
    guard.status()?;
    let leaf = savu::cgroup::read()?.cgroup;
    let read = |name: &str| {
        let path = leaf.join(name);
        std::fs::read_to_string(&path).map_err(|error| savu::cgroup::KernelUnavailable::Read {
            path,
            error: error.to_string(),
        })
    };
    limits.validate_cgroup(&read("memory.max")?, &read("memory.swap.max")?)?;
    let members: Vec<u32> = read("cgroup.procs")?
        .lines()
        .map(str::parse)
        .collect::<Result<_, _>>()?;
    if members != [std::process::id()] {
        return Err("probe requires a dedicated single-process cgroup".into());
    }
    let observed = Arc::new(ObservedPool {
        inner: Arc::new(PressurePool::new(
            Arc::new(GreedyMemoryPool::new(limits.pool_bytes)),
            guard.clone(),
        )),
        calls: AtomicUsize::new(0),
        peak_reserved: AtomicUsize::new(0),
    });
    let pool: Arc<dyn MemoryPool> = observed.clone();
    let schema = Arc::new(Schema::new(vec![Field::new(
        "key",
        if string_case.is_some() {
            DataType::Utf8
        } else {
            DataType::Int64
        },
        false,
    )]));
    let input_value_bytes = string_case.map_or(rows * 8, |case| {
        case.value_bytes(rows, owned_groups.unwrap())
    });
    let original_bytes = input_value_bytes
        + if string_case.is_some() {
            4 * (rows + 1)
        } else {
            0
        };
    let input = admit(&pool, "audit-input", original_bytes + (1 << 20), || {
        let groups = owned_groups.unwrap_or(rows);
        if let Some(case) = string_case {
            return Ok::<_, Infallible>(
                RecordBatch::try_new(
                    Arc::clone(&schema),
                    vec![Arc::new(case.original(rows, groups))],
                )
                .unwrap(),
            );
        }
        let values: Vec<i64> = (0..rows).map(|i| (i % groups) as i64).collect();
        Ok::<_, Infallible>(
            RecordBatch::try_new(
                Arc::clone(&schema),
                vec![Arc::new(Int64Array::from(values))],
            )
            .unwrap(),
        )
    })?;
    let (batches, _source_owner, _owned_owner) = if let Some(groups) = owned_groups {
        // Both original and copies have reservations while they coexist.
        // Dropping the original releases its reservation before sampling.
        let copied_bytes = input_value_bytes
            + if string_case.is_some() {
                4 * (rows + rows.div_ceil(batch_rows))
            } else {
                0
            };
        let copies = admit(&pool, "audit-owned-input", copied_bytes + (1 << 20), || {
            if string_case.is_some() {
                let original = input
                    .get()
                    .column(0)
                    .as_any()
                    .downcast_ref::<StringArray>()
                    .unwrap();
                return string_keys::owned_batches(&schema, original, batch_rows)
                    .map_err(|error| std::io::Error::other(error.to_string()));
            }
            let original = input
                .get()
                .column(0)
                .as_any()
                .downcast_ref::<Int64Array>()
                .unwrap();
            owned_batches(&schema, original, batch_rows)
                .map_err(|error| std::io::Error::other(error.to_string()))
        })?;
        let original_weak = Arc::downgrade(input.get().column(0));
        drop(input);
        if original_weak.upgrade().is_some() {
            return Err("original array is still alive".into());
        }
        let mut ownership = serde_json::json!({"kind":"ownership_proof",
            "batches_checked":copies.get().len(), "rows_checked":rows,
            "pairwise_disjoint":true, "disjoint_from_original":true,
            "one_buffer_owner_before_registration":true,
            "buffer_capacity_equals_value_bytes":true, "copied_values_equal":true,
            "original_array_dropped":true, "original_buffer_owners_before_drop":1,
            "total_input_value_bytes":input_value_bytes, "distinct_groups":groups,
            "key_type":if string_case.is_some() { "Utf8" } else { "Int64" },
            "pool_reserved_after_original_drop":pool.reserved()});
        if string_case.is_some() {
            ownership
                .as_object_mut()
                .unwrap()
                .remove("buffer_capacity_equals_value_bytes");
            ownership["buffer_capacity_equals_logical_buffer_bytes"] = true.into();
            ownership["buffers_per_batch"] = 2.into();
            ownership["total_input_offset_bytes"] = (4 * (rows + rows.div_ceil(batch_rows))).into();
        }
        eprintln!("{ownership}");
        (copies.get().clone(), None, Some(copies))
    } else {
        let batches = (0..rows)
            .step_by(batch_rows)
            .map(|offset| input.get().slice(offset, batch_rows.min(rows - offset)))
            .collect();
        (batches, Some(input), None)
    };
    let mut configuration = batch_configuration(&batches, execution_batch_rows);
    configuration["distinct_groups"] = owned_groups.unwrap_or(rows).into();
    configuration["owned_buffers"] = owned_groups.is_some().into();
    configuration["cgroup_limit_bytes"] = limits.cgroup_bytes.into();
    configuration["pool_limit_bytes"] = limits.pool_bytes.into();
    configuration["guard_margin_bytes"] = limits.guard_margin_bytes.into();
    configuration["query_shape"] = if count_sum { "count-sum" } else { "count" }.into();
    if let Some(case) = string_case {
        configuration["key_case"] = case.name().into();
        configuration["key_type"] = "Utf8".into();
        configuration["group_number_base"] = 0.into();
        configuration["filler_byte"] = "x".into();
    }
    let runtime = probe_runtime(Arc::clone(&pool), temporary_files)?;
    let actual_temporary_files = runtime.disk_manager.tmp_files_enabled();
    if actual_temporary_files != temporary_files {
        return Err("temporary-file configuration was not applied".into());
    }
    configuration["temporary_files_enabled"] = actual_temporary_files.into();
    eprintln!("{configuration}");
    let ctx = SessionContext::new_with_config_rt(
        SessionConfig::new()
            .with_target_partitions(1)
            .with_batch_size(execution_batch_rows),
        runtime,
    );
    ctx.register_table(
        if count_sum || string_case.is_some() {
            "t"
        } else {
            "input"
        },
        Arc::new(MemTable::try_new(schema, vec![batches])?),
    )?;
    let status = guard.status()?;
    eprintln!(
        "before-query rows={rows} batch_rows={batch_rows} kernel={} pending={} available={}",
        status.observation.current, status.pending, status.available
    );
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let sampler = if std::env::var_os("SAVU_SAMPLE_MEMORY").is_some() {
        let sampled_pool = pool.clone();
        Some(gap::Sampler::start(
            move || sampled_pool.reserved(),
            leaf.join("memory.current"),
            || {
                savu::allocator_view()
                    .map(|view| gap::Allocated {
                        bytes: view.in_use,
                        error_bound: Some(view.unsettled_bound()),
                    })
                    .ok_or_else(|| "counting allocator unavailable".into())
            },
        )?)
    } else {
        None
    };
    let result = rt.block_on(async {
        let frame = ctx
            .sql(if count_sum {
                "SELECT key, COUNT(*), SUM(key) FROM t GROUP BY key"
            } else if string_case.is_some() {
                "SELECT key, COUNT(*) FROM t GROUP BY key"
            } else {
                "SELECT key, COUNT(*) AS n FROM input GROUP BY key"
            })
            .await?;
        let plan = frame.create_physical_plan().await?;
        if string_case.is_some() {
            if plan.schema().field(0).data_type() != &DataType::Utf8 {
                return Err(datafusion::common::DataFusionError::Execution("expected plain Utf8 physical output".into()));
            }
            eprintln!("physical-key-type=Utf8; source-selected GroupValuesBytes<i32> (group_values/mod.rs:180-182)");
        }
        eprintln!(
            "{}",
            datafusion::physical_plan::displayable(plan.as_ref()).indent(true)
        );
        datafusion::physical_plan::collect(plan, ctx.task_ctx()).await
    });
    if let Some(sampler) = sampler {
        sampler.finish()?;
    }
    eprintln!(
        "{}",
        serde_json::json!({"kind":"reservation_peak",
        "bytes":observed.peak_reserved.load(Ordering::SeqCst),
        "coverage":"successful growth callbacks from fixture construction through query completion"})
    );
    eprintln!(
        "after-query growth_calls={} logical_reserved={}",
        observed.calls.load(Ordering::SeqCst),
        pool.reserved()
    );
    match result {
        Ok(batches) => {
            let actual_rows: usize = batches.iter().map(RecordBatch::num_rows).sum();
            let groups = owned_groups.unwrap_or(rows);
            if actual_rows != groups {
                return Err("incorrect result row count".into());
            }
            if owned_groups.is_some() {
                // Outside the sampled window: verify each group exactly once,
                // with the expected count, not merely the output row count.
                let mut seen = vec![false; groups];
                for batch in &batches {
                    let integer_keys = batch.column(0).as_any().downcast_ref::<Int64Array>();
                    let utf8_keys = batch.column(0).as_any().downcast_ref::<StringArray>();
                    let counts = batch
                        .column(1)
                        .as_any()
                        .downcast_ref::<Int64Array>()
                        .ok_or("wrong count type")?;
                    for (row, count) in counts.iter().enumerate() {
                        let key = if let Some(case) = string_case {
                            let keys = utf8_keys.ok_or("wrong Utf8 result key type")?;
                            if keys.is_null(row) {
                                return Err("null string key".into());
                            }
                            case.decode(keys.value(row))?
                        } else {
                            let keys = integer_keys.ok_or("wrong key type")?;
                            if keys.is_null(row) {
                                return Err("null key".into());
                            }
                            usize::try_from(keys.value(row))?
                        };
                        if key >= groups
                            || seen[key]
                            || count
                                != Some((rows / groups + usize::from(key < rows % groups)) as i64)
                        {
                            return Err("incorrect grouped result".into());
                        }
                        seen[key] = true;
                    }
                    if count_sum {
                        validate_sums(batch)?;
                    }
                }
                if seen.iter().any(|seen| !seen) {
                    return Err("missing output group".into());
                }
            }
            eprintln!("completed rows={rows}");
            Ok(())
        }
        Err(error) => Err(error.into()),
    }
    // input remains alive while the context and any query results use its buffer.
}
pub(crate) fn main() -> ExitCode {
    let result = (|| {
        let rows =
            std::env::var("SAVU_PROBE_ROWS").map_or(Ok(ROWS), |value| value.parse::<usize>())?;
        if !(1..=ROWS).contains(&rows) {
            return Err("SAVU_PROBE_ROWS must be between 1 and 16000000".into());
        }
        let mode = std::env::args().nth(1);
        let (batch_rows, execution_batch_rows) = match mode.as_deref() {
            Some("large") => (rows, rows),
            Some("bounded") => (8192, 8192),
            Some("batch" | "owned" | "owned-no-spill") => {
                let size = std::env::args()
                    .nth(2)
                    .ok_or("expected batch ROWS")?
                    .parse::<usize>()?;
                if !(1..=rows).contains(&size) {
                    return Err("batch rows must be between 1 and input rows".into());
                }
                (size, rows)
            }
            _ => {
                return Err(
                    "expected large, bounded, batch ROWS, owned ROWS GROUPS, or owned-no-spill ROWS GROUPS"
                        .into(),
                );
            }
        };
        let owned_groups = if matches!(mode.as_deref(), Some("owned" | "owned-no-spill")) {
            let groups = std::env::args()
                .nth(3)
                .ok_or("expected owned ROWS GROUPS")?
                .parse::<usize>()?;
            if !(1..=rows).contains(&groups) {
                return Err("groups must be between 1 and input rows".into());
            }
            Some(groups)
        } else {
            None
        };
        run(
            rows,
            batch_rows,
            execution_batch_rows,
            owned_groups,
            mode.as_deref() != Some("owned-no-spill"),
        )
    })();
    match result {
        Ok(()) => {
            println!(
                "{}",
                serde_json::json!({"kind":"query_result", "outcome":"correct"})
            );
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("audit outcome: {error}");
            let mut cause = Some(error.as_ref());
            while let Some(error) = cause {
                if error.is::<gap::Unavailable>()
                    || error
                        .downcast_ref::<savu::cgroup::KernelUnavailable>()
                        .is_some()
                    || matches!(
                        error.downcast_ref::<PressureError>(),
                        Some(
                            PressureError::Unavailable(_)
                                | PressureError::StaleObservation { .. }
                                | PressureError::FutureObservation
                        )
                    )
                {
                    println!(
                        "{}",
                        serde_json::json!({"kind":"query_result", "outcome":"telemetry_unavailable"})
                    );
                    return ExitCode::from(4);
                }
                if matches!(
                    error.downcast_ref::<PressureError>(),
                    Some(PressureError::InsufficientHeadroom { .. })
                ) {
                    println!(
                        "{}",
                        serde_json::json!({"kind":"query_result", "outcome":"physical_refusal"})
                    );
                    return ExitCode::from(2);
                }
                cause = error.source();
            }
            println!(
                "{}",
                serde_json::json!({"kind":"query_result", "outcome":"unexpected_error"})
            );
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn reservation_peak_includes_released_commitments_not_refused_requests() {
        use super::*;
        let observed = Arc::new(ObservedPool {
            inner: Arc::new(GreedyMemoryPool::new(64)),
            calls: AtomicUsize::new(0),
            peak_reserved: AtomicUsize::new(0),
        });
        let pool: Arc<dyn MemoryPool> = observed.clone();
        let reservation = MemoryConsumer::new("peak-test").register(&pool);
        reservation.try_grow(40).unwrap();
        reservation.shrink(30);
        reservation.try_grow(20).unwrap();
        assert!(reservation.try_grow(100).is_err());
        assert_eq!(observed.peak_reserved.load(Ordering::SeqCst), 40);
        assert_eq!(observed.reserved(), 30);
    }

    #[test]
    fn sum_validation_rejects_wrong_and_null_results() {
        use super::*;
        use datafusion::arrow::array::ArrayRef;
        let make = |sums: Vec<Option<i64>>| {
            RecordBatch::try_from_iter([
                ("key", Arc::new(Int64Array::from(vec![0, 1, 2])) as ArrayRef),
                (
                    "count",
                    Arc::new(Int64Array::from(vec![3, 2, 2])) as ArrayRef,
                ),
                ("sum", Arc::new(Int64Array::from(sums)) as ArrayRef),
            ])
            .unwrap()
        };
        assert!(validate_sums(&make(vec![Some(0), Some(2), Some(4)])).is_ok());
        assert!(validate_sums(&make(vec![Some(0), Some(2), Some(5)])).is_err());
        assert!(validate_sums(&make(vec![Some(0), None, Some(4)])).is_err());
        assert!(!count_sum_enabled(None).unwrap());
        assert!(count_sum_enabled(Some("count-sum")).unwrap());
        assert!(count_sum_enabled(Some("typo")).is_err());
    }

    #[test]
    fn scale_profile_preserves_exact_cgroup_and_zero_swap_requirements() {
        use super::*;
        let standard = ProbeLimits::from_profile(None).unwrap();
        let scale = ProbeLimits::from_profile(Some("scale")).unwrap();
        assert!(standard.validate_cgroup("536870912\n", "0\n").is_ok());
        assert!(standard.validate_cgroup("4294967296", "0").is_err());
        assert!(scale.validate_cgroup("4294967296\n", "0\n").is_ok());
        assert!(scale.validate_cgroup("536870912", "0").is_err());
        assert!(scale.validate_cgroup("4294967296", "1").is_err());
        assert!(scale.validate_cgroup("max", "0").is_err());
        assert!(ProbeLimits::from_profile(Some("typo")).is_err());
        assert_eq!(scale.pool_bytes, 3_221_225_472);
        assert_eq!(scale.guard_margin_bytes, 67_108_864);
        assert_eq!(standard.pool_bytes, 469_762_048);
        assert_eq!(standard.guard_margin_bytes, 33_554_432);
    }

    #[test]
    fn diagnostic_runtime_applies_temporary_file_mode_without_changing_pool() {
        use super::*;
        for temporary_files in [true, false] {
            let pool: Arc<dyn MemoryPool> = Arc::new(GreedyMemoryPool::new(448 << 20));
            let runtime = probe_runtime(Arc::clone(&pool), temporary_files).unwrap();
            assert_eq!(runtime.disk_manager.tmp_files_enabled(), temporary_files);
            assert!(Arc::ptr_eq(&runtime.memory_pool, &pool));
        }
    }

    #[test]
    fn owned_batches_preserve_values_without_retaining_or_sharing_buffers() {
        use super::*;
        let schema = Arc::new(Schema::new(vec![Field::new("key", DataType::Int64, false)]));
        let original = Int64Array::from_iter_values((0..17).map(|i| i % 3));
        let batches = owned_batches(&schema, &original, 4).unwrap();
        let values: Vec<_> = batches
            .iter()
            .flat_map(|b| {
                b.column(0)
                    .as_any()
                    .downcast_ref::<Int64Array>()
                    .unwrap()
                    .values()
                    .iter()
                    .copied()
            })
            .collect();
        assert_eq!(values, (0..17).map(|i| i % 3).collect::<Vec<_>>());
        assert_eq!(
            batch_configuration(&batches, 17)["largest_input_batch_backing_buffer_bytes"],
            32
        );
    }

    #[test]
    fn ownership_check_rejects_slices_and_duplicate_buffers() {
        use super::*;
        let schema = Arc::new(Schema::new(vec![Field::new("key", DataType::Int64, false)]));
        let original = Int64Array::from_iter_values(0..8);
        let slice =
            RecordBatch::try_new(schema.clone(), vec![Arc::new(original.slice(0, 4))]).unwrap();
        assert!(verify_owned_batches(&original, &[slice]).is_err());
        let copy = RecordBatch::try_new(
            schema.clone(),
            vec![Arc::new(Int64Array::from(vec![0, 1, 2, 3]))],
        )
        .unwrap();
        let repeated = Int64Array::from(vec![0, 1, 2, 3, 0, 1, 2, 3]);
        assert!(verify_owned_batches(&repeated, &[copy.clone(), copy]).is_err());
    }

    #[test]
    fn sliced_batches_report_visible_and_retained_bytes_separately() {
        use super::*;
        let schema = Arc::new(Schema::new(vec![Field::new("key", DataType::Int64, false)]));
        let input =
            RecordBatch::try_new(schema, vec![Arc::new(Int64Array::from_iter_values(0..16))])
                .unwrap();
        let batches: Vec<_> = (0..16)
            .step_by(4)
            .map(|offset| input.slice(offset, 4))
            .collect();
        let report = batch_configuration(&batches, 16);
        assert_eq!(report["rows"], 16);
        assert_eq!(report["input_batches"], 4);
        assert_eq!(report["largest_input_batch_rows"], 4);
        assert_eq!(report["largest_input_batch_value_bytes"], 32);
        assert_eq!(report["largest_input_batch_backing_buffer_bytes"], 128);
        assert_eq!(report["execution_batch_rows"], 16);
        let values: Vec<_> = batches
            .iter()
            .flat_map(|b| {
                b.column(0)
                    .as_any()
                    .downcast_ref::<Int64Array>()
                    .unwrap()
                    .values()
                    .iter()
                    .copied()
            })
            .collect();
        assert_eq!(values, (0..16).collect::<Vec<_>>());
    }

    #[test]
    #[ignore = "known failure: expected cgroup OOM-kill, needs its own 512 MiB zero-swap cgroup"]
    fn known_failure_large_batch_ooms_before_query_reservation() {
        use super::*;
        // This is an unmet acceptance requirement, not #[should_panic]. A
        // signal, telemetry error or arbitrary query error is not a safety pass.
        let error =
            run(ROWS, ROWS, ROWS, None, true).expect_err("oversized fixture must be refused");
        let mut cause = Some(error.as_ref());
        while let Some(error) = cause {
            if matches!(
                error.downcast_ref::<PressureError>(),
                Some(PressureError::InsufficientHeadroom { .. })
            ) {
                return;
            }
            cause = error.source();
        }
        panic!("expected controlled physical-pressure refusal, got {error}");
    }
}
