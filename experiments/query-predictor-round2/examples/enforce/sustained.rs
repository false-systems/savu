//! Reuse a host and two query threads through repeated pairs. No heap trim.
use super::{Job, Pair, Peer, Plan, Request, Result, Window};
use crate::predictor::Input;
use datafusion::execution::memory_pool::{GreedyMemoryPool, MemoryLimit, MemoryPool};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};
use std::{fs, thread};

const PAIRS: usize = 128;
const RETURN_INDEX: usize = 96; // pair 97, zero-based

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum Pattern {
    Steady,
    Alternating,
    Burst,
    Shifted {
        small_before: u8,
    },
    Length {
        large_pairs: u8,
    },
    Probe {
        large: [bool; 2],
        #[serde(default, skip_serializing_if = "Option::is_none")]
        drop_b_first: Option<bool>,
    },
}

impl Pattern {
    fn validate(self) -> Result<()> {
        if let Self::Shifted { small_before } = self
            && usize::from(small_before) > PAIRS / 2
        {
            return Err("large burst would exceed the schedule".into());
        }
        if let Self::Length { large_pairs } = self
            && usize::from(large_pairs) > RETURN_INDEX
        {
            return Err("large burst would start before pair 1".into());
        }
        Ok(())
    }

    fn drop_b_first(self, round: usize) -> bool {
        round == RETURN_INDEX - 1
            && matches!(
                self,
                Self::Probe {
                    drop_b_first: Some(true),
                    ..
                }
            )
    }

    fn indices(self, round: usize) -> [usize; 2] {
        let index = match self {
            Self::Probe { large, .. } if round == RETURN_INDEX - 1 => {
                return large.map(usize::from);
            }
            Self::Probe { .. } => 0,
            Self::Steady => 0,
            Self::Alternating => round % 2,
            Self::Burst => return Self::Shifted { small_before: 32 }.indices(round),
            Self::Length { large_pairs } => {
                let start = RETURN_INDEX - usize::from(large_pairs);
                usize::from((start..RETURN_INDEX).contains(&round))
            }
            Self::Shifted { small_before } => {
                let start = usize::from(small_before);
                usize::from((start..start + PAIRS / 2).contains(&round))
            }
        };
        [index; 2]
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Setup {
    sustained: Pattern,
    #[serde(default)]
    sample_held: bool,
    trace_batches: Option<bool>,
    hold_small_work: Option<bool>,
    larger: Option<Input>,
}

#[derive(Serialize)]
struct Sample {
    reserved: usize,
    live: i64,
    total_peak: u64,
    current: u64,
    kernel_peak: u64,
    cgroup_anon: u64,
    process_anon: u64,
}

fn sample(host: &Arc<dyn MemoryPool>, window: &Window) -> Result<Sample> {
    let reserved = host.reserved();
    let live = window.live();
    let total_peak = window.peak();
    let view = savu::cgroup::read().map_err(|e| format!("{e:?}"))?;
    let kernel_peak = fs::read_to_string(view.cgroup.join("memory.peak"))?
        .trim()
        .parse()?;
    let maps = fs::read_to_string("/proc/self/smaps_rollup")?;
    let anon = maps
        .lines()
        .find_map(|line| line.strip_prefix("Anonymous:"))
        .and_then(|v| v.trim().strip_suffix(" kB"))
        .ok_or("missing process anonymous memory")?;
    Ok(Sample {
        reserved,
        live,
        total_peak,
        current: view.current,
        kernel_peak,
        cgroup_anon: view.stat.anon.ok_or("missing cgroup anonymous memory")?,
        process_anon: anon
            .parse::<u64>()?
            .checked_mul(1024)
            .ok_or("anonymous bytes overflow")?,
    })
}

#[derive(Serialize)]
struct Round {
    indices: [usize; 2],
    requests: [Request; 2],
    elapsed_ns: u128,
    both: usize,
    remaining: usize,
    drop_b_first: bool,
    released: Sample,
}

type Command<'a> = (Pair<'a>, Peer);
type Response = std::result::Result<Request, String>;

fn worker(commands: mpsc::Receiver<Command<'_>>, results: mpsc::SyncSender<Response>) {
    while let Ok((pair, peer)) = commands.recv() {
        let response = pair.request(Some(peer)).map_err(|e| e.to_string());
        if results.send(response).is_err() {
            break;
        }
    }
}

pub(crate) fn run(job: &Job, setup: &Setup) -> Result<Value> {
    setup.sustained.validate()?;
    let other = setup.larger.clone().map(|input| Job {
        input,
        order: job.order,
        budget: job.budget,
        handoff: None,
    });
    if matches!(setup.sustained, Pattern::Steady) == other.is_some() {
        return Err("only varying schedules require two inputs".into());
    }
    let jobs: Vec<_> = std::iter::once(job).chain(other.as_ref()).collect();
    let plans = jobs
        .iter()
        .map(|j| Plan::estimate(&j.input))
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(|_| "unsupported query")?;
    let host: Arc<dyn MemoryPool> = Arc::new(GreedyMemoryPool::new(job.budget as usize));
    let MemoryLimit::Finite(host_limit) = host.memory_limit() else {
        return Err("unlimited host".into());
    };
    if plans.iter().map(|p| 2 * p.total()).max() != Some(host_limit) {
        return Err("budget must cover exactly the largest pair".into());
    }

    // Reserve fixed-size trace storage up front. Keep no reply or growing
    // JSON tree across rounds. All samples share a single allocator baseline.
    // Give quiet controls identical file descriptors and storage.
    if setup.hold_small_work.is_some()
        && (setup.trace_batches != Some(true)
            || !setup.sample_held
            || !matches!(setup.sustained, Pattern::Probe { .. })
            || jobs[1].input.rows / jobs[1].input.batch_rows.max(1) < 224)
    {
        return Err("work release requires a traced mixed probe spanning batch 224".into());
    }
    let traces = if setup.trace_batches.is_some() {
        Some(crate::phases::Trace::pair(
            setup.sustained.indices(RETURN_INDEX - 1),
            setup.hold_small_work,
        )?)
    } else {
        None
    };
    let mut rounds = Vec::with_capacity(PAIRS);
    let window = Window::start();
    let baseline = sample(&host, &window)?;
    let mut held = None;
    let (elapsed_ns, idle) = thread::scope(|scope| -> Result<_> {
        let (send_a, receive_a) = mpsc::sync_channel(0);
        let (send_b, receive_b) = mpsc::sync_channel(0);
        let (return_a, result_a) = mpsc::sync_channel(0);
        let (return_b, result_b) = mpsc::sync_channel(0);
        scope.spawn(move || worker(receive_a, return_a));
        scope.spawn(move || worker(receive_b, return_b));
        let start = Instant::now();
        for n in 0..PAIRS {
            let indices = setup.sustained.indices(n);
            let epoch = Instant::now();
            let trace = if n == RETURN_INDEX - 1 && setup.trace_batches == Some(true) {
                for t in traces.iter().flatten() {
                    t.start(epoch)?;
                }
                traces.as_ref()
            } else {
                None
            };
            let [first, second] = [0, 1].map(|worker| {
                let index = indices[worker];
                Pair {
                    phases: trace.map(|t| &t[worker]),
                    job: jobs[index],
                    plan: &plans[index],
                    host: &host,
                    window: &window,
                    epoch,
                }
            });
            let [a, b] = Peer::pair([first.plan.total(), second.plan.total()]);
            send_a
                .send((first, a))
                .map_err(|_| "worker A disconnected")?;
            send_b
                .send((second, b))
                .map_err(|_| "worker B disconnected")?;
            let mut requests = [result_a.recv()??, result_b.recv()??];
            let elapsed_ns = epoch.elapsed().as_nanos();
            let both = host.reserved();
            // One optional observation after both encodes, before either drop.
            if setup.sample_held && n == RETURN_INDEX - 1 {
                held = Some(sample(&host, &window)?);
            }
            // Preserve dispatch, collection and trace order. Only reply release varies.
            let drop_b_first = setup.sustained.drop_b_first(n);
            let first_drop = usize::from(drop_b_first);
            drop(requests[first_drop].attempt.reply.take());
            let remaining = host.reserved();
            drop(requests[1 - first_drop].attempt.reply.take());
            let released = sample(&host, &window)?;
            rounds.push(Round {
                indices,
                requests,
                elapsed_ns,
                both,
                remaining,
                drop_b_first,
                released,
            });
        }
        let elapsed_ns = start.elapsed().as_nanos();
        thread::sleep(Duration::from_millis(250));
        Ok((elapsed_ns, sample(&host, &window)?))
    })?;
    let joined = sample(&host, &window)?;
    let phases = traces.as_ref().map(|t| t.each_ref().map(Arc::as_ref));
    Ok(json!({
        "hold_small_work":setup.hold_small_work,
        "phases":phases, "host_limit":host_limit, "pattern":setup.sustained, "plans":plans, "rounds":rounds,
        "baseline":baseline, "held":held, "idle":idle, "joined":joined, "elapsed_ns":elapsed_ns,
        "optimized":!cfg!(debug_assertions),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_probe_replies_can_drop_in_reverse_order() {
        for drop_b_first in [None, Some(false), Some(true)] {
            let pattern = Pattern::Probe {
                large: [true, false],
                drop_b_first,
            };
            for i in 0..PAIRS {
                assert_eq!(
                    pattern.drop_b_first(i),
                    i == 95 && drop_b_first == Some(true)
                );
                assert_eq!(pattern.indices(i), [usize::from(i == 95), 0]);
            }
        }
    }

    #[test]
    fn probe_changes_only_the_selected_workers_on_pair_96() {
        for large in [[false, false], [true, false], [false, true], [true, true]] {
            let pattern = Pattern::Probe {
                large,
                drop_b_first: None,
            };
            for i in 0..PAIRS {
                let expected = if i == 95 {
                    large.map(usize::from)
                } else {
                    [0, 0]
                };
                assert_eq!(pattern.indices(i), expected);
            }
        }
    }

    #[test]
    fn length_ends_at_pair_96_and_allows_a_small_only_control() {
        for large_pairs in 0..=96 {
            let pattern = Pattern::Length { large_pairs };
            pattern.validate().unwrap();
            let large: Vec<_> = (0..PAIRS)
                .filter(|&i| pattern.indices(i) == [1, 1])
                .collect();
            assert_eq!(
                large,
                (96 - usize::from(large_pairs)..96).collect::<Vec<_>>()
            );
        }
        assert!(Pattern::Length { large_pairs: 97 }.validate().is_err());
    }

    #[test]
    fn shifted_burst_keeps_all_large_pairs_and_can_end_at_the_last_pair() {
        for small_before in 0..=64 {
            let pattern = Pattern::Shifted { small_before };
            pattern.validate().unwrap();
            let large: Vec<_> = (0..PAIRS)
                .filter(|&i| pattern.indices(i) == [1, 1])
                .collect();
            let first = usize::from(small_before);
            assert_eq!(large, (first..first + 64).collect::<Vec<_>>());
        }
        assert!(Pattern::Shifted { small_before: 65 }.validate().is_err());
    }

    #[test]
    fn varying_schedules_have_equal_demand_in_different_orders() {
        let indices = |pattern: Pattern| {
            (0..PAIRS)
                .map(|i| pattern.indices(i)[0])
                .collect::<Vec<_>>()
        };
        let burst = indices(Pattern::Burst);
        assert_eq!(&burst[31..33], &[0, 1]);
        assert_eq!(&burst[95..97], &[1, 0]);
        for pattern in [Pattern::Burst, Pattern::Alternating] {
            assert_eq!(indices(pattern).iter().sum::<usize>(), PAIRS / 2);
        }
        assert_eq!(indices(Pattern::Steady), vec![0; PAIRS]);
    }
}
