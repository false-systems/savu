//! Exercise the same admission path while a client owns an earlier response.
use super::{Attempt, Job, Order, Plan, Result, execute, observer, predictor};
use datafusion::execution::memory_pool::{GreedyMemoryPool, MemoryLimit, MemoryPool};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::{Arc, Barrier};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Setup {
    first: predictor::Input,
    release_early: bool,
    contenders: usize,
}

// Keep the winning response alive through both joins. Even if the OS
// serializes both threads, the second cannot reuse the winner's slot.
fn compete(
    job: &Job,
    plan: &Plan,
    host: &Arc<dyn MemoryPool>,
    w: &observer::Window,
    n: usize,
) -> Result<Vec<Attempt>> {
    let held = host.reserved();
    let start = Barrier::new(n);
    std::thread::scope(|scope| {
        let threads: Vec<_> = (0..n)
            .map(|_| {
                scope.spawn(|| {
                    start.wait();
                    execute(job, host, plan, held, w).map_err(|e| e.to_string())
                })
            })
            .collect();
        threads
            .into_iter()
            .map(|t| Ok(t.join().map_err(|_| "contender panicked")??))
            .collect()
    })
}

pub(super) fn run(job: &Job, setup: &Setup) -> Result<Value> {
    if !(1..=2).contains(&setup.contenders) {
        return Err("expected one or two contenders".into());
    }
    let initial = Job {
        input: setup.first.clone(),
        budget: job.budget,
        order: Order::Eight,
        handoff: None,
    };
    let a = Plan::estimate(&initial.input).map_err(|_| "unsupported first query")?;
    let b = Plan::estimate(&job.input).map_err(|_| "unsupported contender")?;
    let host: Arc<dyn MemoryPool> = Arc::new(GreedyMemoryPool::new(job.budget as usize));
    let MemoryLimit::Finite(host_limit) = host.memory_limit() else {
        return Err("unlimited host".into());
    };
    let w = observer::Window::start();
    let mut first = execute(&initial, &host, &a, 0, &w)?;
    let held = host.reserved();
    let first_peak = observer::Isolation::read()?.peak;
    if setup.release_early {
        drop(first.reply.take());
    }
    let before = host.reserved();
    let mut attempts = compete(job, &b, &host, &w, setup.contenders)?;
    let after = host.reserved();
    let wave_peak = observer::Isolation::read()?.peak;
    drop(first.reply.take());
    let released = host.reserved();

    // Retry one rejected request once, retaining any competing response.
    let mut retry = if attempts.iter().any(|a| a.reply.is_none()) {
        compete(job, &b, &host, &w, 1)?.pop()
    } else {
        None
    };
    let clients = host.reserved();
    if let Some(attempt) = &mut retry {
        drop(attempt.reply.take());
    }
    let after_retry_drop = host.reserved();
    for attempt in &mut attempts {
        drop(attempt.reply.take());
    }
    let final_reserved = host.reserved();
    let total_peak = w.peak();
    Ok(json!({
        "host_limit": host_limit, "first_plan":a, "plan":b,
        "first":first, "attempts":attempts, "retry":retry,
        "held":held, "before":before, "after":after, "released":released,
        "clients":clients, "after_retry_drop":after_retry_drop, "final_reserved":final_reserved,
        "first_cgroup_peak":first_peak, "wave_cgroup_peak":wave_peak, "total_peak":total_peak,
    }))
}

#[cfg(all(test, target_os = "linux", target_arch = "x86_64"))]
mod tests {
    use super::*;
    #[test]
    fn one_slot_has_one_winner_and_keeps_its_reply() {
        let mut job = Job {
            input: predictor::Input {
                id: "race".into(),
                shape: "int64_count".into(),
                rows: 524288,
                batch_rows: 2048,
                domain: Some(65536),
                budget_pct: 100,
                strict: false,
            },
            budget: 0,
            order: Order::Eight,
            handoff: None,
        };
        let plan = Plan::estimate(&job.input).unwrap();
        job.budget = plan.total() as u64 - 1;
        let refusal = super::super::run(&job).unwrap();
        assert_eq!(refusal["outcome"], "refused");
        assert_eq!(refusal["steps"]["factory"], 0);
        let host: Arc<dyn MemoryPool> = Arc::new(GreedyMemoryPool::new(plan.total()));
        let w = observer::Window::start();
        let attempts = compete(&job, &plan, &host, &w, 2).unwrap();
        assert_eq!(attempts.iter().filter(|a| a.reply.is_some()).count(), 1);
        assert_eq!(attempts.iter().map(|a| a.steps.factory).sum::<usize>(), 1);
        assert_eq!(host.reserved(), 16 * 65536);
        drop(attempts);
        assert_eq!(host.reserved(), 0);
    }
}
