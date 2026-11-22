#![forbid(unsafe_code)]
#[path = "../../../crates/savu/examples/support/gap.rs"]
mod gap;
use savu_retained_query::{Governor, LIMIT, MARGIN, Request, SLACK, Shape};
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
    let groups = args.get(3).ok_or("missing groups")?.parse()?;
    let mut request = Request::new(shape, groups);
    match args.get(4).map(String::as_str) {
        Some("complete") => {}
        Some("cancel") => request.cancel = true,
        Some("single-batch") => request.batch_rows = savu_retained_query::ROWS,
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
    let governor = Governor::new(LIMIT, MARGIN, true)?;
    println!(
        "{}",
        json!({"kind":"experimental_configuration","shape":format!("{shape:?}"),"profile":shape.name(),"groups":groups,
        "rows":savu_retained_query::ROWS,"batch_rows":request.batch_rows,"byte_bound":shape.batch_byte_bound(),
        "limit":LIMIT,"margin":MARGIN,"slack":SLACK,"pool_limit":savu_retained_query::POOL,
        "factor":shape.factor(),"baseline":"before query registration and all input construction",
        "input_grants":"same query; included in peak","sink":"std::io::sink; caller-owned allocation excluded",
        "allocator":"CountingAllocator<System>","zero_free":"not observable","caller_identity":"not observable",
        "release_path":if request.cancel {"cancellation"}else if request.batch_rows>savu_retained_query::BATCH {"input refusal"}else{"completion"}})
    );
    let g = governor.clone();
    let sampler = gap::Sampler::start(
        move || g.status().current,
        leaf.join("memory.current"),
        || {
            savu::allocator_view()
                .map(|v| gap::Allocated {
                    bytes: v.in_use,
                    error_bound: Some(v.unsettled_bound()),
                })
                .ok_or_else(|| "allocator unavailable".into())
        },
    )?;
    governor.mark("Baseline");
    let mut execution = Box::pin(savu_retained_query::start(&governor, request)?);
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
            let expected = request.batch_rows > savu_retained_query::BATCH
                && failure.to_string().contains("backing bytes");
            drop(failure);
            governor.mark("FailureDropped");
            (
                if expected {
                    "input_refusal"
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
    if governor.status().live || governor.status().retirements != 1 || governor.telemetry_failed() {
        return Err("retirement or telemetry incomplete".into());
    }
    println!(
        "{}",
        json!({"kind":"experimental_result","outcome":outcome,"retirements":governor.status().retirements,"code":code})
    );
    Ok(code)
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
