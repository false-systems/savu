//! Only in the isolated local host build. No request or record contents.
use crate::{metrics::MetricsRegistry, QueryEngine};
use std::io::Write;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub fn start(engine: &Arc<QueryEngine>, metrics: &Arc<MetricsRegistry>) -> std::io::Result<()> {
    let Some(path) = std::env::var_os("SAVU_TRACE") else {
        return Ok(());
    };
    let path = std::path::PathBuf::from(path);
    let enabled = path.with_extension("enabled");
    let mut file = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(&path)?;
    let engine = Arc::downgrade(engine);
    let metrics = Arc::downgrade(metrics);
    std::thread::Builder::new()
        .name("savu-sample".into())
        .spawn(move || {
            let ts = || SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
            loop {
                // Leave an idle server running without continuously growing a log.
                if !enabled.exists() {
                    if engine.strong_count() == 0 { break; }
                    std::thread::sleep(Duration::from_millis(100));
                    continue;
                }
                std::thread::sleep(Duration::from_millis(5));
                let (Some(engine), Some(metrics)) = (engine.upgrade(), metrics.upgrade()) else { break };
                let begin = ts();
                let (pool, slots, collecting) = engine.savu_probe();
                let appends = metrics.append_inflight_requests.get();
                let s = savu::snapshot(pool, Some(&savu::JemallocStats));
                let (Ok(kernel), Some(a), Some(j), Some(debt)) =
                    (&s.kernel, s.allocator, s.held, s.debt()) else { break };
                let (Some(allocated), Some(resident), Some(held)) = (j.allocated, j.resident, j.held())
                    else { continue };
                let Some(peak) = std::fs::read_to_string(kernel.cgroup.join("memory.peak"))
                    .ok().and_then(|v| v.trim().parse::<u64>().ok()) else { break };
                let savu::PoolLimit::Finite(limit) = s.pool.limit else { break };
                let row = format!(
                    "{begin},{},{slots},{collecting},{appends},{},{limit},{},{},{allocated},{resident},{held},{},{peak},{},{}\n",
                    ts(), s.pool.reserved, a.in_use, a.threshold * a.threads, kernel.current,
                    debt.charge, debt.debt,
                );
                if file.write_all(row.as_bytes()).is_err() { break; }
            }
        })?;
    Ok(())
}
