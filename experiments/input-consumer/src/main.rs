#![forbid(unsafe_code)]
use savu_input_consumer::{
    Governor, INPUT_SLACK, LIMIT, MARGIN, Mode, POOL, ROWS, Request, SLACK, Shape,
};
use serde_json::json;
use std::{error::Error, future::Future, process::ExitCode, task::Poll};

#[global_allocator]
static ALLOCATOR: savu::CountingAllocator = savu::CountingAllocator::new(std::alloc::System);

fn run() -> Result<u8, Box<dyn Error>> {
    let args: Vec<_> = std::env::args().collect();
    if args.get(1).map(String::as_str) != Some("--experimental") {
        return Err(
            "explicit --experimental required; existing Savu/guard entry points are unchanged"
                .into(),
        );
    }
    let shape = Shape::parse(args.get(2).ok_or("missing shape")?).ok_or("unsupported shape")?;
    let mode = match args.get(5).map(String::as_str) {
        Some("unified") => Mode::Unified,
        Some("split") => Mode::Split,
        _ => return Err("mode must be unified or split".into()),
    };
    let ledger_limit = args
        .get(6)
        .ok_or("missing ledger limit")?
        .parse::<usize>()?;
    if args.len() != 7 || ![LIMIT, 3 << 30].contains(&ledger_limit) {
        return Err("unfrozen configuration".into());
    }
    let groups = args.get(3).ok_or("missing groups")?.parse()?;
    let mut request = Request::new(shape, groups);
    match args.get(4).map(String::as_str) {
        Some("complete") => {}
        Some("cancel") => request.cancel = true,
        _ => return Err("expected complete, cancel or single-batch".into()),
    }
    let leaf = savu::cgroup::read()?.cgroup;
    if std::fs::read_to_string(leaf.join("memory.max"))?
        .trim()
        .parse::<usize>()?
        != LIMIT
        || std::fs::read_to_string(leaf.join("memory.swap.max"))?.trim() != "0"
        || std::fs::read_to_string(leaf.join("cgroup.procs"))?.trim()
            != std::process::id().to_string()
    {
        return Err("dedicated 4 GiB zero-swap cgroup required".into());
    }
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let governor = Governor::with_mode(mode, ledger_limit, MARGIN, true)?;
    println!(
        "{}",
        json!({"kind":"experimental_configuration","shape":format!("{shape:?}"),"profile":shape.name(),"groups":groups,
        "rows":ROWS,"batch_rows":request.batch_rows,"byte_bound":shape.batch_byte_bound(),
        "limit":ledger_limit,"cgroup_limit":LIMIT,"margin":MARGIN,"slack":SLACK,"input_slack":INPUT_SLACK,"pool_limit":POOL,"variant":format!("{mode:?}"),
        "factor":shape.factor(),"baseline":"before query registration and all input construction",
        "input_grants":if mode==Mode::Split {"input consumer; retained construction peak"}else{"same query; included in peak"},"sink":"std::io::sink; caller-owned allocation excluded",
        "allocator":"CountingAllocator<System>","zero_free":"not observable","caller_identity":"not observable",
        "release_path":if request.cancel {"cancellation"}else{"completion or error on refusal"}})
    );
    let sampler = Sampler::start(governor.clone())?;
    governor.mark("Baseline");
    let mut execution = Box::pin(savu_input_consumer::start(&governor, request)?);
    let outcome = rt.block_on(std::future::poll_fn(|cx| {
        let polled = execution.as_mut().poll(cx);
        if request.cancel && polled.is_pending() && execution.cancellation_ready() {
            Poll::Ready(None)
        } else {
            polled.map(Some)
        }
    }));
    let (outcome, code) = match outcome {
        Some(Ok(result)) => {
            drop(execution);
            result.validate().map_err(std::io::Error::other)?;
            result.write_to(&mut std::io::sink())?;
            governor.mark("ResultHeld");
            let clone = result.clone();
            drop(result);
            governor.mark("OriginalHandleDroppedCloneHeld");
            if !governor.status().live {
                return Err("premature retirement".into());
            }
            drop(clone);
            governor.mark("LastResultHandleDropped");
            ("correct", 0)
        }
        Some(Err(failure)) => {
            drop(execution);
            eprintln!("{failure}");
            governor.mark("FailureHeld");
            let expected = failure.to_string().contains("experimental ledger refusal");
            drop(failure);
            governor.mark("FailureDropped");
            (
                if expected {
                    "cooperative_refusal"
                } else {
                    "execution_error"
                },
                if expected { 2 } else { 1 },
            )
        }
        None => {
            let cancelled = (*std::pin::Pin::into_inner(execution)).cancel();
            let clone = cancelled.clone();
            drop(cancelled);
            governor.mark("CancelledCloneHeld");
            if !governor.status().live {
                return Err("premature cancellation retirement".into());
            }
            drop(clone);
            governor.mark("LastCancelledHandleDropped");
            ("cancelled_at_target", 0)
        }
    };
    sampler.finish()?;
    let expected_retirements = if mode == Mode::Split { 2 } else { 1 };
    if governor.status().live
        || governor.status().retirements != expected_retirements
        || governor.telemetry_failed()
    {
        return Err("retirement or telemetry incomplete".into());
    }
    println!(
        "{}",
        json!({"kind":"experimental_result","outcome":outcome,"retirements":governor.status().retirements,"code":code})
    );
    Ok(code)
}
struct Sampler {
    stop: std::sync::mpsc::Sender<()>,
    thread: std::thread::JoinHandle<()>,
}
impl Sampler {
    fn start(g: std::sync::Arc<Governor>) -> Result<Self, Box<dyn Error>> {
        let (stop, rx) = std::sync::mpsc::channel();
        let (ready, wait) = std::sync::mpsc::sync_channel(0);
        let thread = std::thread::Builder::new()
            .name("input-sampler".into())
            .spawn(move || {
                ready.send(()).expect("sampler ready receiver");
                while let Err(std::sync::mpsc::RecvTimeoutError::Timeout) =
                    rx.recv_timeout(std::time::Duration::from_millis(5))
                {
                    g.sample();
                }
            })?;
        wait.recv()?;
        Ok(Self { stop, thread })
    }
    fn finish(self) -> Result<(), Box<dyn Error>> {
        self.stop.send(())?;
        self.thread.join().map_err(|_| "sampler panicked")?;
        Ok(())
    }
}
fn main() -> ExitCode {
    match run() {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            eprintln!("experiment failed: {e}");
            ExitCode::from(4)
        }
    }
}
