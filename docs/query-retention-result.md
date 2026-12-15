# Where memory stayed after the last response

The [handoff study](query-handoff-result.md) saw a Linux peak more than
40 MB above the logical budget. It ran the first query on the main thread
and moved later queries to workers. We tested the effect of that switch
separately from the cost of creating a fresh worker for every request.

**Moving from the main thread to workers raised the cgroup peak by
20.5–40.2 MB** compared with using fresh workers throughout. In all four
matched comparisons, fresh workers peaked slightly below one reused
worker. The hypothesis that thread creation alone adds at least 4 MiB
failed all four comparisons. The main-to-worker switch cleared that
threshold in all four.

All 48 queries completed with correct results. All 16 processes released
every reservation, stayed within the Rust allocation forecast and recorded
zero OOM kills. **Every cgroup peak exceeded its logical host budget.**

## Peaks by placement

The table gives absolute cgroup peaks in bytes. Pass two reversed the
placement order within each size. The smaller host budget was 43,447,312
bytes and the larger one was 84,669,456.

| Groups | Pass | Main only | Reused worker | Fresh workers | Main then workers |
|---:|---:|---:|---:|---:|---:|
| 229,376 | 1 | 45,400,064 | 45,907,968 | 45,871,104 | 66,404,352 |
| 229,376 | 2 | 45,412,352 | 45,903,872 | 45,481,984 | 66,605,056 |
| 458,752 | 1 | 87,240,704 | 87,334,912 | 85,667,840 | 125,853,696 |
| 458,752 | 2 | 87,216,128 | 87,396,352 | 85,659,648 | 125,784,064 |

In the first large pass the mixed run and the fresh-worker run differed
by **40 bytes** in peak live Rust growth and **40,185,856 bytes** in
peak cgroup charges. The two runs had identical reservation histories.

## After the last release

Process anonymous bytes were unchanged between worker join and the end
of the 500 ms idle window in all 16 runs. After the trim probe, anonymous
memory fell by 18,530,304 to 70,119,424 bytes. Measured live Rust growth
was unchanged across that intervention in every run.

The first large mixed run shows where the charges accumulated. All
columns are bytes. The last column is a subset of the preceding one.

| Checkpoint | Reserved | Live Rust growth | Current cgroup charge | Process anonymous | In `[heap]` |
|---|---:|---:|---:|---:|---:|
| Before A | 0 | 0 | 6,205,440 | 5,971,968 | 61,440 |
| A held | 7,340,032 | 7,401,025 | 47,759,360 | 47,054,848 | 40,763,392 |
| A and B held | 14,680,064 | 14,741,212 | 100,904,960 | 100,175,872 | 40,763,392 |
| B and C held | 14,680,064 | 14,741,228 | 107,663,360 | 106,565,632 | 40,763,392 |
| All dropped | 0 | 60,886 | 107,663,360 | 106,565,632 | 40,763,392 |
| Joined and idle | 0 | 60,846 | 107,499,520 | 106,565,632 | 40,763,392 |
| 250 ms after trim | 0 | 60,846 | 37,330,944 | 36,446,208 | 221,184 |

The main heap stayed resident as worker allocations accumulated elsewhere.
The response to trim gives direct evidence that the allocator retained
free pages. It also left **30,474,240 anonymous bytes above baseline**
in this run. These counters cannot identify the owners of those pages.
Even the large reused-worker runs varied, ending 32,874,496 and 16,424,960
bytes above baseline after trim.

The next test should constrain the allocator to one arena in a matched
set of isolated processes and repeat the same placements. This would test
whether separate arenas explain the switch penalty. Two passes on one
build cannot establish a safe margin or justify trimming after each query.

The [one-arena experiment](query-arenas-result.md) ran that comparison.
The peak fell by about 38 MB in both large mixed runs. Idle memory
increased in the large reused-worker runs before the trim probe.

## What we held fixed

Each isolated process ran three queries in sequence. A, B and C each
created their own runtime and finite engine pool. The main thread kept A's
response through B, dropped A, kept B through C, then dropped C and B.
The host budget covered one full request plus one earlier response.
Each query counted eight consecutive copies of each key in a single
partition with spill disabled.

We compared all three queries on the main thread, one reused worker,
three fresh workers, and a mixed run with A on the main thread and B
and C on fresh workers. We checked the recorded thread IDs in every run.
This isolates the successful executions from the earlier race. There were
no competing requests or retries.

## How to read the measurements

The Rust observer tracks growth in live allocations from before A.
Linux reports the peak for the whole cgroup and the current charge at
each checkpoint. The process measurement sums anonymous resident bytes
across mappings in `/proc/self/smaps`. We also tracked the subset in
`[heap]`. These measurements have different baselines and are read in
sequence. Subtracting the Rust figure from the cgroup charge cannot
identify a leak.

After all replies dropped and the workers joined, we took two readings
250 ms apart following the initial post-join sample. Only then did the
test process call [glibc malloc_trim(0)](https://man7.org/linux/man-pages/man3/malloc_trim.3.html)
to ask the allocator to release free pages. We sampled immediately and
again after 250 ms. The byte differences come from those measurements.
The function returns only a status.

The [worker](../experiments/query-predictor-round2/examples/enforce/retention.rs)
ran on native x86-64 Linux with glibc 2.44 because the linux-dev VM was
unavailable. Each service had zero swap and 64 MiB above the rounded
logical grant. The experiment leaves production admission and allocator
behavior unchanged.

[Plan](evidence/query-retention/plan.md) ·
[Predictions](evidence/query-retention/predictions.json) ·
[Raw observations](evidence/query-retention/observations.jsonl) ·
[Checked results](evidence/query-retention/report.json) ·
[Comparisons](evidence/query-retention/comparisons.json) ·
[Replay instructions](../experiments/query-predictor-round2/README.md#thread-placement-and-retained-pages)
