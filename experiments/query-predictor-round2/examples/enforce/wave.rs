//! Two waves on the same workers. Gate the last large batch on the peers'
//! output lifetime. Only the mixed wave uses the batch instrumentation.
use super::{
    Attempt, Job, Order, Plan, Result, Steps, execute_with, observer::Window, phases::Trace,
};
use datafusion::execution::memory_pool::{GreedyMemoryPool, MemoryPool};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::sync::{Arc, Condvar, Mutex, OnceLock, mpsc};
use std::time::{Duration, Instant};
use std::{fmt, fs, io, thread};

const TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Setup {
    workers: usize,
    hold: bool,
    large: crate::predictor::Input,
}

#[derive(Default)]
struct Latch {
    count: Mutex<usize>,
    changed: Condvar,
}

impl Latch {
    fn arrive(&self) -> io::Result<()> {
        *self.count.lock().map_err(|_| io::ErrorKind::Other)? += 1;
        self.changed.notify_all();
        Ok(())
    }

    fn wait(&self, n: usize, timeout: Duration) -> io::Result<()> {
        let count = self.count.lock().map_err(|_| io::ErrorKind::Other)?;
        let (count, _) = self
            .changed
            .wait_timeout_while(count, timeout, |v| *v < n)
            .map_err(|_| io::ErrorKind::Other)?;
        if *count < n {
            return Err(io::ErrorKind::TimedOut.into());
        }
        Ok(())
    }

    fn meet(&self, n: usize) -> io::Result<()> {
        self.arrive()?;
        self.wait(n, TIMEOUT)
    }
}

struct Gate {
    workers: usize,
    batches: usize,
    hold: bool,
    scans: Latch,
    ready: Latch,
    finished: Latch,
    host: Arc<dyn MemoryPool>,
    window: Window,
    before: OnceLock<(usize, i64)>,
    after: OnceLock<(usize, i64)>,
}

pub(super) struct Boundary {
    large: bool,
    gate: Arc<Gate>,
}

impl fmt::Debug for Boundary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Boundary")
            .field("large", &self.large)
            .finish()
    }
}

impl Boundary {
    pub fn stage(&self, name: &str) -> io::Result<()> {
        let g = &self.gate;
        if !self.large {
            if g.hold && name == "encoded" {
                g.ready.arrive()?;
                g.finished.wait(1, TIMEOUT)?;
            } else if !g.hold && name == "work_dropped" {
                g.ready.arrive()?;
            }
        }
        Ok(())
    }

    // Sample only the first and last two boundaries. The large worker
    // sees a fixed set of paid peers throughout its final input batch.
    pub fn before_sample(&self, k: usize) -> io::Result<bool> {
        let g = &self.gate;
        if k == 0 {
            g.scans.meet(g.workers)?;
        } else if k == g.batches - 1 {
            if self.large {
                g.ready.wait(g.workers - 1, TIMEOUT)?;
                g.before
                    .set((g.host.reserved(), g.window.live()))
                    .map_err(|_| io::ErrorKind::InvalidData)?;
            }
        } else if k != g.batches {
            return Ok(false);
        } else if self.large {
            g.after
                .set((g.host.reserved(), g.window.live()))
                .map_err(|_| io::ErrorKind::InvalidData)?;
        }
        Ok(true)
    }

    pub fn after_sample(&self, k: usize) -> io::Result<()> {
        if self.large && k == self.gate.batches {
            self.gate.finished.arrive()?;
        }
        Ok(())
    }
}

#[derive(Serialize)]
struct Sample {
    current: u64,
    peak: u64,
    live: i64,
    rust_peak: u64,
    reserved: usize,
}

impl Gate {
    fn sample(&self) -> Result<Sample> {
        let view = savu::cgroup::read().map_err(|e| format!("{e:?}"))?;
        let peak = fs::read_to_string(view.cgroup.join("memory.peak"))?
            .trim()
            .parse()?;
        Ok(Sample {
            current: view.current,
            peak,
            live: self.window.live(),
            rust_peak: self.window.peak(),
            reserved: self.host.reserved(),
        })
    }
}

#[derive(Serialize)]
struct Round {
    requests: Vec<Attempt>,
    held: Sample,
    released: Sample,
}

pub(super) fn run(job: &Job, setup: &Setup) -> Result<Value> {
    let n = setup.workers;
    let large = Job {
        input: setup.large.clone(),
        budget: job.budget,
        order: job.order,
        handoff: None,
    };
    let jobs = [job, &large];
    let batches = job.input.rows / 4096;
    if !matches!(n, 2 | 4)
        || !(128..=1024).contains(&batches)
        || !matches!(job.order, Order::Eight)
        || jobs.iter().zip([4096, 8192]).any(|(j, b)| {
            j.input.batch_rows != b
                || j.input.rows != batches * b
                || j.input.domain != Some(batches * b / 8)
        })
    {
        return Err("unsupported wave dimensions".into());
    }
    let [small, big] = jobs.map(|j| Plan::estimate(&j.input).map_err(|_| "unsupported query"));
    let plans = [small?, big?];
    let full = [
        (n * plans[0].total()),
        (n - 1) * plans[0].total() + plans[1].total(),
    ];
    if full[1] != job.budget as usize || full[0] > full[1] {
        return Err("wrong wave budget".into());
    }
    let gate = Arc::new(Gate {
        workers: n,
        batches: batches as usize,
        hold: setup.hold,
        scans: Latch::default(),
        ready: Latch::default(),
        finished: Latch::default(),
        host: Arc::new(GreedyMemoryPool::new(full[1])),
        window: Window::start(),
        before: OnceLock::new(),
        after: OnceLock::new(),
    });
    let traces = (0..n)
        .map(|i| {
            Trace::wave(Boundary {
                large: i == 0,
                gate: gate.clone(),
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let baseline = gate.sample()?;
    let admitted = [Latch::default(), Latch::default()];
    let rounds = thread::scope(|scope| -> Result<_> {
        let mut channels = Vec::new();
        for (i, trace) in traces.iter().enumerate() {
            let (start, go) = mpsc::channel::<()>();
            let (done, receive) = mpsc::channel();
            let (plans, gate, admitted) = (&plans, &gate, &admitted);
            scope.spawn(move || {
                for round in 0..2 {
                    if go.recv_timeout(TIMEOUT).is_err() {
                        break;
                    }
                    let role = usize::from(round == 1 && i == 0);
                    let plan = &plans[role];
                    let steps = Steps {
                        phases: (round == 1).then(|| trace.clone()),
                        ..Steps::default()
                    };
                    let result = execute_with(
                        jobs[role],
                        &gate.host,
                        plan,
                        full[round] - plan.total(),
                        &gate.window,
                        steps,
                        || Ok(admitted[round].meet(n)?),
                    )
                    .map_err(|e| e.to_string());
                    if done.send(result).is_err() {
                        break;
                    }
                }
            });
            channels.push((start, receive));
        }
        let mut rounds = Vec::new();
        for round in 0..2 {
            if round == 1 {
                let epoch = Instant::now();
                for trace in &traces {
                    trace.start(epoch)?;
                }
            }
            for (start, _) in &channels {
                start.send(())?;
            }
            let mut requests = Vec::new();
            for (_, receive) in &channels {
                requests.push(receive.recv_timeout(4 * TIMEOUT)??);
            }
            let held = gate.sample()?;
            for r in &mut requests {
                drop(r.reply.take().ok_or("missing wave reply")?);
            }
            rounds.push(Round {
                requests,
                held,
                released: gate.sample()?,
            });
        }
        Ok(rounds)
    })?;
    let marks = traces.iter().map(Arc::as_ref).collect::<Vec<_>>();
    Ok(
        json!({"optimized": !cfg!(debug_assertions), "plans": plans, "baseline":baseline,
              "workers":n, "hold":setup.hold, "rounds":rounds, "phases":marks,
              "before":gate.before.get(), "after":gate.after.get()}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn release_requires_every_peer_and_wait_is_bounded() {
        let ready = Latch::default();
        for _ in 0..2 {
            ready.arrive().unwrap();
        }
        assert_eq!(
            ready.wait(3, Duration::ZERO).unwrap_err().kind(),
            io::ErrorKind::TimedOut
        );
        ready.arrive().unwrap();
        ready.wait(3, Duration::ZERO).unwrap();
    }
}
