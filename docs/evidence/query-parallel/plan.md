# Two admitted COUNT queries in parallel

The [one-arena experiment](../../query-arenas-result.md) showed lower
peaks when execution moved from main to worker threads. It ran one query
at a time. Here the question is what one arena costs when two workers
actually use the CPU at once.

## Matched services

Run a locked Cargo release build on native x86-64 Linux with glibc.
The linux-dev VM is unavailable. Use one fresh zero-swap service per
pair, with a 300 s timeout and 64 MiB above the rounded host budget.
A pair uses two fresh worker threads. Each runs the full admitted
single-partition Int64 COUNT path with sorted keys, eight copies per
key, no spill, a new runtime and a finite engine pool. Keep the first
response until both workers have joined. Drop replies in request order.
There is no trim, warmup or shared runtime. The process-wide Rust
allocation observer runs in all conditions.

Each block covers serial and concurrent pairs with the default allocator
and one glibc arena. Use 12 blocks at 229,376 groups and 12 at 458,752.
Rotate the four arms across positions with a balanced four-block order,
and alternate which size goes first. Keep the allocator launcher and
post-measurement arena report from the previous study. Verify the cap
from both the selected setting and the actual heap count. Compare only
within this build and schedule.

## Exact balances

T denotes the computed grant per query, R its response grant. Use a
shared host limit of 2T for both schedules. Serial workers observe T and
then T + R at factory entry, output and encoding. In parallel both
factories exchange admission acknowledgments after acquiring their
individual grants and before constructing input. Failure or disconnection
must end the wait. Both must see 2T. At output and encoding allow 2T or
T + R because the peer can finish first. Require at least one observation
of 2T after encoding and no increase from output to encoding. Require
2R, R, then zero at delivery and release. Retain the prior SQL correctness,
engine limit, engine peak, capacity, step and cumulative Rust peak checks.

## Timing and decisions

Start the pair clock immediately before dispatch. Include thread startup
and joins through both responses becoming available. Exclude release,
service startup and reporting. Throughput is two divided by pair time.
Measure service latency on each worker from before admission through
response construction, including any admission rendezvous. This omits
time waiting for serial dispatch. Time the actual physical collect
interval separately, using the same monotonic clock. Read the worker's
[Linux scheduler runtime](https://docs.kernel.org/scheduler/sched-stats.html)
from the first field of /proc/thread-self/schedstat inside that interval.
Reject invalid timelines and serial overlap. Require positive collect
overlap in concurrent pairs. Report the intersection divided by the
shorter interval and the sum of both worker CPU times divided by the
wall span from earliest collect start to latest end. Check how often
that ratio exceeds 1.1 as evidence of simultaneous CPU work.

Report medians by size, execution mode and allocator, and the maximum
cgroup peak and count above the logical budget. For each block compute
ratios of throughput and mean worker service time and the difference in
cgroup peaks. Summarize those contrasts by median and count throughput
wins. The primary comparison is one arena versus default under concurrent
load. Use the serial comparisons to check whether a timing difference
also occurs in the absence of concurrent SQL. These are descriptive
measurements on this host. Twelve blocks cannot establish tail latency
or a general allocator policy.

Check Rust forecasts against Python, verify the gate, then freeze code,
predictions, checker and executable digest locally before measurement.
Run the ordered cases once. Stop on invalid telemetry or failure of
the first control and preserve any misses. Keep the old worker and
contract files under baseline so prior evidence remains verifiable.
