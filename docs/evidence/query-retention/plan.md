# Thread placement and memory after the last response

The [handoff experiment](../../query-handoff-result.md) saw a 40,770,544-byte
gap between the largest Linux peak and host limit. Test whether creating
fresh execution threads is enough to explain high peaks. Separately test
whether anonymous pages remain resident after every response is released
and whether an explicit allocator intervention changes that.

## Controlled comparison

Run the [frozen schedule](predictions.json) once in order. At 229,376 and
458,752 groups compare four placements, then repeat with the order of the
placements reversed. Each service starts a fresh process. Three successful
requests A, B and C run serially against one finite host. Each builds a new
runtime and engine pool, runs the same guarded single-partition Int64 COUNT
over sorted keys with eight rows per key and no spill, then encodes a reply.
Keep the controller, data, batch size, grant and response order fixed.

| Placement | A | B | C |
|---|---|---|---|
| main | controller | controller | controller |
| reuse | worker 1 | worker 1 | worker 1 |
| fresh | worker 1 | worker 2 | worker 3 |
| mixed | controller | worker 1 | worker 2 |

Fresh workers exit and join after each query. The reused worker exits
after all responses drop. Verify the Rust thread IDs relative to the
controller. Mixed follows the thread placement of the successful requests
in the prior race. There are no competing or refused requests here.

Use a budget equal to one full query grant plus one response. Always drop
responses on the controller. Check the sequence A, AB, B, BC, B, empty.
Require full grants at factory entry, output and encoding, correct SQL
results, predicted engine peaks and Arrow capacities, zero final host and
engine reservations, and cumulative live Rust growth within the budget.
These checks are independent of the physical comparisons below.

## Measurements and interpretation

Take 12 samples per process. Start before A. Measure each of the six
response states, after all workers join, after 250 and 500 ms of idle time,
immediately after a single glibc
[malloc_trim(0)](https://man7.org/linux/man-pages/man3/malloc_trim.3.html),
and after another 250 ms. Only the isolated process performs the trim.
Record the return code separately. There is no trim during execution.
Record host reservations and Rust live growth before reading the current
cgroup charge and memory.stat anon, file and kernel counters. Independently
sum Anonymous from /proc/self/smaps and track the [heap] subset. Reads are
sequential. The samples include measurement overhead. Compare absolute
cgroup peaks separately from the point measurements.

Score the following hypotheses independently. Keep negative outcomes.
The thresholds are experimental choices for this comparison.

* Fresh workers increase the cgroup peak by at least 4 MiB over reuse.
* Switching from controller to workers increases the cgroup peak by at
  least 4 MiB over fresh workers throughout.
* Process anonymous memory changes by less than 1 MiB in absolute value
  from joined to the second idle sample.
* Process anonymous memory drops by at least 4 MiB from the second idle
  sample to the settled sample after trim.

Use the same zero-swap service settings as the prior study, with 64 MiB
above the rounded logical budget and a 300 s timeout per service. The
linux-dev VM is absent. Use the native x86-64 Linux glibc build. Verify
the gate and archive the previous worker and contract before the run.
Freeze inputs, checker, predictions and executable digest locally. Stop
on invalid telemetry or failed first control. Preserve the observed data
without retries. Two repetitions cannot estimate production tail risk.
