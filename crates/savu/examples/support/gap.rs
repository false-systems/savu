//! Diagnostic sampling only. Shared with isolated host experiments by copying
//! this file, not by adding a runtime dependency between repositories.
use serde_json::{Value, json};
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

pub struct Allocated {
    pub bytes: i64,
    pub error_bound: Option<u64>,
}

#[derive(Debug)]
pub struct Unavailable(pub String);

impl std::fmt::Display for Unavailable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "incomplete memory evidence: {}", self.0)
    }
}

impl std::error::Error for Unavailable {}

fn sample(
    reserved: &dyn Fn() -> usize,
    current: &Path,
    allocated: &dyn Fn() -> Result<Allocated, String>,
    phase: &str,
    started: Instant,
) -> (Value, bool) {
    let pool_bytes = reserved();
    let allocator = allocated();
    let kernel = std::fs::read_to_string(current)
        .map_err(|e| e.to_string())
        .and_then(|s| s.trim().parse::<u64>().map_err(|e| e.to_string()));
    let complete = allocator.is_ok() && kernel.is_ok();
    (
        json!({
            "kind": "memory_sample", "phase": phase,
            "elapsed_us": started.elapsed().as_micros(),
            "pool_reserved": pool_bytes,
            "allocator_bytes": allocator.as_ref().ok().map(|v| v.bytes),
            "allocator_error_bound": allocator.as_ref().ok().and_then(|v| v.error_bound),
            "memory_current": kernel.as_ref().ok(),
            "allocator_error": allocator.err(), "kernel_error": kernel.err(),
            "complete": complete,
        }),
        complete,
    )
}

pub struct Sampler {
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<Result<(), String>>>,
}

impl Sampler {
    pub fn start(
        reserved: impl Fn() -> usize + Send + 'static,
        current: PathBuf,
        allocated: impl Fn() -> Result<Allocated, String> + Send + 'static,
    ) -> Result<Self, Unavailable> {
        let started = Instant::now();
        let (baseline, complete) = sample(&reserved, &current, &allocated, "baseline", started);
        println!("{baseline}");
        if !complete {
            return Err(Unavailable(
                "required baseline telemetry unavailable".into(),
            ));
        }
        let stop = Arc::new(AtomicBool::new(false));
        let stopping = stop.clone();
        let worker = thread::spawn(move || {
            loop {
                let done = stopping.load(Ordering::Acquire);
                let (reading, complete) = sample(
                    &reserved,
                    &current,
                    &allocated,
                    if done { "end" } else { "sample" },
                    started,
                );
                println!("{reading}");
                if !complete {
                    return Err("required sampled telemetry unavailable".into());
                }
                if done {
                    return Ok(());
                }
                thread::park_timeout(Duration::from_millis(5));
            }
        });
        Ok(Self {
            stop,
            worker: Some(worker),
        })
    }

    pub fn finish(mut self) -> Result<(), Unavailable> {
        self.join().map_err(Unavailable)
    }

    fn join(&mut self) -> Result<(), String> {
        self.stop.store(true, Ordering::Release);
        if let Some(worker) = self.worker.take() {
            worker.thread().unpark();
            worker.join().map_err(|_| "memory sampler panicked")??;
        }
        Ok(())
    }
}

impl Drop for Sampler {
    fn drop(&mut self) {
        // Joining keeps diagnostic work from escaping an early query error.
        // Explicit finish propagates failures; Drop must not panic on unwind.
        let _ = self.join();
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn missing_sources_are_unknown_not_zero() {
        use super::*;
        let (reading, complete) = sample(
            &|| 0,
            Path::new("/dev/null/memory.current"),
            &|| Err("allocator not installed".into()),
            "baseline",
            Instant::now(),
        );
        assert!(!complete);
        assert!(reading["allocator_bytes"].is_null());
        assert!(reading["memory_current"].is_null());
        assert!(reading["allocator_error"].is_string());
        assert!(reading["kernel_error"].is_string());
    }
}
