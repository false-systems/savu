//! Three paid queries with the same response lifetimes in every thread mode.
use super::{Attempt, Job, Plan, Result, execute, observer};
use datafusion::execution::memory_pool::{GreedyMemoryPool, MemoryLimit, MemoryPool};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::io::{BufRead, BufReader};
use std::sync::{Arc, mpsc::sync_channel};
use std::time::{Duration, Instant};
use std::{fs, thread};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Setup {
    retention: Mode,
}

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum Mode {
    Main,
    Reuse,
    Fresh,
    Mixed,
}

#[derive(Serialize)]
struct Sample {
    phase: &'static str,
    us: u128,
    reserved: usize,
    live: i64,
    peak: u64,
    current: u64,
    anon: u64,
    file: u64,
    kernel: u64,
    process_anon: u64,
    heap_anon: u64,
}

// Read one line at a time to avoid buffering an entire process map on
// the measured heap. The [heap] mapping is only part of anonymous memory.
fn anonymous(mut reader: impl BufRead) -> Result<(u64, u64)> {
    let mut line = String::new();
    let (mut total, mut heap) = (0_u64, 0_u64);
    let mut in_heap = None;
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 {
            break;
        }
        let mut words = line.split_whitespace();
        let Some(field) = words.next() else { continue };
        if field.contains('-') && !field.ends_with(':') {
            if in_heap.is_some() {
                return Err("missing Anonymous field".into());
            }
            in_heap = Some(line.trim_end().ends_with(" [heap]"));
        } else if field == "Anonymous:" {
            let bytes = words
                .next()
                .ok_or("missing count")?
                .parse::<u64>()?
                .checked_mul(1024)
                .ok_or("smaps overflow")?;
            if words.next() != Some("kB") || words.next().is_some() {
                return Err("invalid smaps units".into());
            }
            total += bytes;
            if in_heap.take().ok_or("missing smaps header")? {
                heap += bytes;
            }
        }
    }
    if total == 0 || in_heap.is_some() {
        return Err("incomplete smaps".into());
    }
    Ok((total, heap))
}

// A single diagnostic intervention after the last idle sample. Never
// change the allocator's behavior during admission or SQL execution.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
#[allow(unsafe_code)]
fn trim() -> Result<i32> {
    unsafe extern "C" {
        fn malloc_trim(pad: usize) -> std::ffi::c_int;
    }
    // SAFETY: glibc's malloc_trim takes only a size_t pad, accepts zero
    // and has no pointer or ownership preconditions. All workers joined.
    Ok(unsafe { malloc_trim(0) })
}

#[cfg(not(all(target_os = "linux", target_env = "gnu")))]
fn trim() -> Result<i32> {
    Err("retention study requires Linux with glibc".into())
}

#[derive(Serialize)]
struct Run {
    thread: String,
    #[serde(flatten)]
    attempt: Attempt,
}

struct Study<'a> {
    job: &'a Job,
    plan: Plan,
    host: Arc<dyn MemoryPool>,
    window: observer::Window,
    start: Instant,
}

impl Study<'_> {
    fn sample(&self, phase: &'static str) -> Result<Sample> {
        let us = self.start.elapsed().as_micros();
        let reserved = self.host.reserved();
        let live = self.window.live();
        let peak = self.window.peak();
        let view = savu::cgroup::read().map_err(|e| format!("{e:?}"))?;
        let (process_anon, heap_anon) =
            anonymous(BufReader::new(fs::File::open("/proc/self/smaps")?))?;
        Ok(Sample {
            phase,
            us,
            reserved,
            live,
            peak,
            current: view.current,
            anon: view.stat.anon.ok_or("missing cgroup anon")?,
            file: view.stat.file.ok_or("missing cgroup file")?,
            kernel: view.stat.kernel.ok_or("missing cgroup kernel")?,
            process_anon,
            heap_anon,
        })
    }

    fn query(&self) -> std::result::Result<Run, String> {
        let attempt = execute(
            self.job,
            &self.host,
            &self.plan,
            self.host.reserved(),
            &self.window,
        )
        .map_err(|e| e.to_string())?;
        if attempt.reply.is_none() {
            return Err("unexpected refusal".into());
        }
        Ok(Run {
            thread: thread_id(),
            attempt,
        })
    }

    fn series(
        &self,
        samples: &mut Vec<Sample>,
        mut next: impl FnMut(usize) -> Result<Run>,
    ) -> Result<[Run; 3]> {
        let mut a = next(0)?;
        samples.push(self.sample("a")?);
        let mut b = next(1)?;
        samples.push(self.sample("ab")?);
        drop(a.attempt.reply.take());
        samples.push(self.sample("b")?);
        let mut c = next(2)?;
        samples.push(self.sample("bc")?);
        drop(c.attempt.reply.take());
        samples.push(self.sample("b_again")?);
        drop(b.attempt.reply.take());
        samples.push(self.sample("empty")?);
        Ok([a, b, c])
    }

    // The controller always drops all replies on the main thread.
    fn dispatch(&self, mode: Mode, samples: &mut Vec<Sample>) -> Result<[Run; 3]> {
        thread::scope(|scope| {
            if matches!(mode, Mode::Reuse) {
                let (request, work) = sync_channel(0);
                let (send, receive) = sync_channel(0);
                scope.spawn(move || {
                    while work.recv().is_ok() {
                        if send.send(self.query()).is_err() {
                            break;
                        }
                    }
                });
                return self.series(samples, |_| {
                    request.send(())?;
                    Ok(receive.recv()??)
                });
            }
            self.series(samples, |i| {
                if matches!(mode, Mode::Main) || (matches!(mode, Mode::Mixed) && i == 0) {
                    return Ok(self.query()?);
                }
                Ok(scope
                    .spawn(|| self.query())
                    .join()
                    .map_err(|_| "worker panicked")??)
            })
        })
    }
}

fn thread_id() -> String {
    format!("{:?}", thread::current().id())
}

pub(super) fn run(job: &Job, setup: &Setup) -> Result<Value> {
    let plan = Plan::estimate(&job.input).map_err(|_| "unsupported query")?;
    let host: Arc<dyn MemoryPool> = Arc::new(GreedyMemoryPool::new(job.budget as usize));
    let MemoryLimit::Finite(host_limit) = host.memory_limit() else {
        return Err("unlimited host".into());
    };
    let controller = thread_id();
    let mut samples = Vec::with_capacity(12);
    let study = Study {
        job,
        plan,
        host,
        window: observer::Window::start(),
        start: Instant::now(),
    };
    samples.push(study.sample("baseline")?);
    let runs = study.dispatch(setup.retention, &mut samples)?;
    samples.push(study.sample("joined")?);
    for phase in ["idle", "pre_trim"] {
        thread::sleep(Duration::from_millis(250));
        samples.push(study.sample(phase)?);
    }
    let trimmed = trim()?;
    samples.push(study.sample("post_trim")?);
    thread::sleep(Duration::from_millis(250));
    samples.push(study.sample("settled")?);
    Ok(json!({
        "controller":controller, "mode":setup.retention, "plan":study.plan, "host_limit":host_limit,
        "runs":runs, "samples":samples, "trimmed":trimmed,
        "final_reserved":study.host.reserved(), "total_peak":study.window.peak(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn heap_is_a_subset_of_anonymous_bytes() {
        let fixture = b"100-200 rw-p 0 00:00 0 [heap]\nRss: 16 kB\nAnonymous: 8 kB\n200-300 rw-p 0 00:00 0\nAnonymous: 4 kB\n";
        assert_eq!(anonymous(&fixture[..]).unwrap(), (12288, 8192));
        for bad in [
            "",
            "Anonymous: 1 kB",
            "a-b r--p\nAnonymous: 1 MB",
            "a-b r--p\n",
        ] {
            assert!(anonymous(bad.as_bytes()).is_err());
        }
    }
}
