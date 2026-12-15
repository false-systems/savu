//! Two paid requests against one finite host. Each owns one execution thread.
#[path = "sustained.rs"]
pub(crate) mod sustained;

use super::{Attempt, Job, Plan, Result, Steps, execute_with, observer::Window};
use datafusion::execution::memory_pool::{GreedyMemoryPool, MemoryLimit, MemoryPool};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Setup {
    concurrent: bool,
}

#[derive(Serialize)]
pub(super) struct Timing {
    #[serde(skip)]
    epoch: Instant,
    collect_start_ns: u128,
    collect_end_ns: u128,
    cpu_ns: u64,
}

fn thread_cpu_ns() -> Result<u64> {
    Ok(std::fs::read_to_string("/proc/thread-self/schedstat")?
        .split_whitespace()
        .next()
        .ok_or("missing scheduler runtime")?
        .parse()?)
}

impl Timing {
    pub(super) fn begin(&mut self) -> Result<()> {
        self.collect_start_ns = self.epoch.elapsed().as_nanos();
        self.cpu_ns = thread_cpu_ns()?;
        Ok(())
    }

    pub(super) fn end(&mut self) -> Result<()> {
        self.cpu_ns = thread_cpu_ns()?
            .checked_sub(self.cpu_ns)
            .ok_or("CPU clock reversed")?;
        self.collect_end_ns = self.epoch.elapsed().as_nanos();
        Ok(())
    }
}

struct Peer {
    other_grant: usize,
    send: mpsc::Sender<()>,
    receive: mpsc::Receiver<()>,
}

impl Peer {
    fn pair([first_grant, second_grant]: [usize; 2]) -> [Self; 2] {
        let (a, first) = mpsc::channel();
        let (b, second) = mpsc::channel();
        [
            Self {
                other_grant: second_grant,
                send: a,
                receive: second,
            },
            Self {
                other_grant: first_grant,
                send: b,
                receive: first,
            },
        ]
    }

    // A disconnected or failed peer cannot strand a live grant.
    fn admitted(self) -> Result<()> {
        self.send.send(())?;
        self.receive.recv_timeout(Duration::from_secs(10))?;
        Ok(())
    }
}

#[derive(Serialize)]
struct Request {
    #[serde(serialize_with = "serialize_thread")]
    thread: thread::ThreadId,
    start_ns: u128,
    ready_ns: u128,
    #[serde(flatten)]
    attempt: Attempt,
}

fn serialize_thread<S: serde::Serializer>(
    id: &thread::ThreadId,
    s: S,
) -> std::result::Result<S::Ok, S::Error> {
    s.serialize_str(&format!("{id:?}"))
}

#[derive(Clone, Copy)]
struct Pair<'a> {
    phases: Option<&'a Arc<crate::phases::Trace>>,
    job: &'a Job,
    plan: &'a Plan,
    host: &'a Arc<dyn MemoryPool>,
    window: &'a Window,
    epoch: Instant,
}

fn join(
    handle: thread::ScopedJoinHandle<'_, std::result::Result<Request, String>>,
) -> Result<Request> {
    Ok(handle.join().map_err(|_| "worker panicked")??)
}

impl Pair<'_> {
    fn request(&self, peer: Option<Peer>) -> Result<Request> {
        let start_ns = self.epoch.elapsed().as_nanos();
        let steps = Steps {
            phases: self.phases.cloned(),
            timing: Some(Timing {
                epoch: self.epoch,
                collect_start_ns: 0,
                collect_end_ns: 0,
                cpu_ns: 0,
            }),
            ..Steps::default()
        };
        let held = if let Some(other) = &peer {
            other.other_grant
        } else {
            self.host.reserved()
        };
        let attempt = execute_with(
            self.job,
            self.host,
            self.plan,
            held,
            self.window,
            steps,
            || peer.map_or(Ok(()), Peer::admitted),
        )?;
        let ready_ns = self.epoch.elapsed().as_nanos();
        if attempt.reply.is_none() {
            return Err("unexpected pair refusal".into());
        }
        Ok(Request {
            thread: thread::current().id(),
            start_ns,
            ready_ns,
            attempt,
        })
    }

    fn dispatch(&self, concurrent: bool) -> Result<[Request; 2]> {
        thread::scope(|scope| {
            let spawn = |peer| scope.spawn(move || self.request(peer).map_err(|e| e.to_string()));
            if concurrent {
                let [a, b] = Peer::pair([self.plan.total(); 2]);
                let first = spawn(Some(a));
                let second = spawn(Some(b));
                Ok([join(first)?, join(second)?])
            } else {
                let first = join(spawn(None))?;
                let second = join(spawn(None))?;
                Ok([first, second])
            }
        })
    }
}

pub(super) fn run(job: &Job, setup: &Setup) -> Result<Value> {
    let plan = Plan::estimate(&job.input).map_err(|_| "unsupported parallel query")?;
    if 2 * plan.total() != job.budget as usize {
        return Err("pair needs exactly two full grants".into());
    }
    let host: Arc<dyn MemoryPool> = Arc::new(GreedyMemoryPool::new(job.budget as usize));
    let MemoryLimit::Finite(host_limit) = host.memory_limit() else {
        return Err("unlimited host".into());
    };
    let pair = Pair {
        phases: None,
        job,
        plan: &plan,
        host: &host,
        window: &Window::start(),
        epoch: Instant::now(),
    };
    let mut requests = pair.dispatch(setup.concurrent)?;
    let elapsed_ns = pair.epoch.elapsed().as_nanos();
    let both = pair.host.reserved();
    drop(requests[0].attempt.reply.take());
    let remaining = pair.host.reserved();
    drop(requests[1].attempt.reply.take());
    let final_reserved = pair.host.reserved();
    let total_peak = pair.window.peak();
    Ok(json!({
        "host_limit":host_limit, "plan":pair.plan, "concurrent":setup.concurrent,
        "requests":requests, "elapsed_ns":elapsed_ns, "total_peak":total_peak,
        "both":both, "remaining":remaining, "final_reserved":final_reserved,
        "optimized":!cfg!(debug_assertions),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn peers_expect_the_other_workers_grant() {
        let [a, b] = Peer::pair([11, 23]);
        assert_eq!((a.other_grant, b.other_grant), (23, 11));
    }

    #[test]
    fn peers_hold_both_grants_before_work() {
        let host: Arc<dyn MemoryPool> = Arc::new(GreedyMemoryPool::new(20));
        let [a, b] = Peer::pair([10; 2]);
        let admit = |peer: Peer| {
            savu::admit_with_completion(&host, "pair", 8, 2, || {
                peer.admitted().unwrap();
                Ok::<_, std::convert::Infallible>(host.reserved())
            })
            .unwrap()
        };
        let (first, second) = thread::scope(|scope| {
            let other = scope.spawn(|| admit(b));
            (admit(a), other.join().unwrap())
        });
        assert_eq!((*first.0.get(), *second.0.get()), (20, 20));
        drop(first.0);
        assert_eq!(host.reserved(), 12);
        drop((first.1, second));
        assert_eq!(host.reserved(), 0);
    }

    #[test]
    fn peer_failure_disconnects_the_waiter() {
        let [a, b] = Peer::pair([10; 2]);
        drop(a);
        assert!(b.admitted().is_err());
    }
}
