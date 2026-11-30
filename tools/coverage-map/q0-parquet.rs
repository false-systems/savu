use std::error::Error;
use std::fs::{self, OpenOptions};
use std::io::{Seek, SeekFrom, Write};
use std::path::Path;

use datafusion::common::ScalarValue;
use datafusion::parquet::file::metadata::ParquetMetaDataReader;
use datafusion::physical_expr::expressions::Literal;
use datafusion::physical_plan::projection::ProjectionExec;
use datafusion::physical_plan::{ExecutionPlan, displayable};
use datafusion::prelude::{ParquetReadOptions, SessionConfig, SessionContext};
use serde_json::{Value, json};

const FILE_BYTES: u64 = 14_779_976_446;
const FOOTER_BYTES: u32 = 2_439_316;
const SQL: &str = "SELECT COUNT(*) FROM hits";
const VIEW: &str = "CREATE VIEW hits AS SELECT * EXCEPT (\"EventDate\"), \
    CAST(CAST(\"EventDate\" AS INTEGER) AS DATE) AS \"EventDate\" FROM hits_raw";

fn contains(plan: &dyn ExecutionPlan, name: &str) -> bool {
    plan.name() == name
        || plan
            .children()
            .iter()
            .any(|child| contains(child.as_ref(), name))
}

async fn plan(
    mirror: &Path,
    target: Option<usize>,
    collect_statistics: bool,
    rows: i64,
) -> Result<Value, Box<dyn Error>> {
    let mut config = SessionConfig::new().with_collect_statistics(collect_statistics);
    config.options_mut().execution.parquet.binary_as_string = true;
    if let Some(target) = target {
        config = config.with_target_partitions(target);
    }
    let options = config.options();
    let settings = json!({
        "target_partitions": config.target_partitions(),
        "batch_size": config.batch_size(),
        "collect_statistics": collect_statistics,
        "binary_as_string": true,
        "metadata_size_hint": options.execution.parquet.metadata_size_hint,
    });
    let ctx = SessionContext::new_with_config(config);
    let path = mirror.to_str().ok_or("mirror path must be UTF-8")?;
    ctx.register_parquet("hits_raw", path, ParquetReadOptions::default())
        .await?;
    ctx.sql(VIEW).await?; // Registers the view; no workload execution.
    let plan = ctx.sql(SQL).await?.create_physical_plan().await?;
    let has_scan = contains(plan.as_ref(), "DataSourceExec");
    let has_aggregate = contains(plan.as_ref(), "AggregateExec");
    let has_placeholder = contains(plan.as_ref(), "PlaceholderRowExec");
    let display = displayable(plan.as_ref()).indent(false).to_string();
    if collect_statistics {
        let count = plan
            .downcast_ref::<ProjectionExec>()
            .and_then(|p| match p.expr() {
                [expr] => expr.expr.downcast_ref::<Literal>(),
                _ => None,
            })
            .map(Literal::value);
        if has_scan
            || has_aggregate
            || !has_placeholder
            || count != Some(&ScalarValue::Int64(Some(rows)))
        {
            return Err(format!("expected the footer count, not a scan:\n{display}").into());
        }
    } else if !has_scan || !has_aggregate || has_placeholder {
        return Err(format!("statistics-off control did not retain its scan:\n{display}").into());
    }
    let display = display.replace(path.trim_start_matches('/'), "<footer-mirror>");
    Ok(json!({"settings": settings, "physical_plan": display}))
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [footer, trailer, mirror] = args.as_slice() else {
        return Err("usage: q0-parquet-plan FOOTER TRAILER NEW_SPARSE_PARQUET_PATH".into());
    };
    let footer = fs::read(footer)?;
    let trailer = fs::read(trailer)?;
    if footer.len() != FOOTER_BYTES as usize
        || trailer.get(..4) != Some(&FOOTER_BYTES.to_le_bytes())
        || trailer.get(4..) != Some(b"PAR1")
    {
        return Err("unexpected ClickBench footer length or trailer".into());
    }
    let metadata = ParquetMetaDataReader::decode_metadata(&footer)?;
    let rows = metadata.file_metadata().num_rows();
    let group_rows: Vec<_> = metadata.row_groups().iter().map(|g| g.num_rows()).collect();
    if group_rows.iter().any(|&n| n <= 0)
        || group_rows.iter().map(|&n| i128::from(n)).sum::<i128>() != i128::from(rows)
        || rows <= 0
    {
        return Err("row-group counts do not match the positive footer row count".into());
    }
    if metadata
        .row_groups()
        .iter()
        .flat_map(|g| g.columns())
        .any(|c| c.column_index_offset().is_some() || c.offset_index_offset().is_some())
    {
        return Err("footer references page indexes outside the metadata-only mirror".into());
    }

    // Preserve the real file length and offsets; never put row pages in the mirror.
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(mirror)?;
    file.seek(SeekFrom::Start(FILE_BYTES - u64::from(FOOTER_BYTES) - 8))?;
    file.write_all(&footer)?;
    file.write_all(&trailer)?;
    drop(file);
    let mirror = fs::canonicalize(mirror)?;

    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let plans = runtime.block_on(async {
        Ok::<_, Box<dyn Error>>([
            plan(&mirror, Some(1), true, rows).await?,
            plan(&mirror, None, true, rows).await?,
            plan(&mirror, Some(1), false, rows).await?,
        ])
    })?;
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({
            "sql": SQL,
            "file_bytes": FILE_BYTES,
            "footer_bytes": FOOTER_BYTES,
            "file_rows": rows,
            "row_groups": group_rows.len(),
            "min_row_group_rows": group_rows.iter().min(),
            "max_row_group_rows": group_rows.iter().max(),
            "columns": metadata.file_metadata().schema_descr().num_columns(),
            "page_indexes": false,
            "decoded_metadata_memory_size_estimate": metadata.memory_size(),
            "plans": plans,
        }))?
    );
    Ok(())
}
