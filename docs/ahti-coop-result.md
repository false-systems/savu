# Sharing a Savu guard with a second worker

**Both sides finished in all six cooperative bursts without a sampled
crossing of the 512 MiB growth budget.** The independent worker crossed
the budget in all three controls. Sharing the guard delayed the worker
by 4.0–12.7 seconds. Giving it priority still left seconds of waiting
after the last SQL permit returned.

We repeated the [sudden-pressure test](ahti-pressure-result.md) with
the same Ahti build, fixed SQL guard and mapping worker. In all nine
bursts, a query was running when the worker became due at one second.
We kept the five-second checkpoint and extended admission to 45 seconds
to find out whether *both* sides could finish.

![All nine timelines showing Linux memory growth above baseline, SQL activity and worker mapping](evidence/ahti-coop/timeline.svg)

## Progress at five seconds and at completion

Each policy ran three times with 16 queries and one 384 MiB allocation
per burst. The worker stayed mapped until the later of five seconds
from burst start or one second after touching every page. Delayed
allocations therefore had a shorter hold than the controls.

| Worker policy | Correct SQL by 5 s | Worker fully mapped by 5 s | Correct SQL at end | Worker finished | Over budget | Highest rise |
|---|---:|---:|---:|---:|---:|---:|
| Independent | 9/48 | 3/3 | 48/48 | 3/3 | 3/3 | 641.4 MiB |
| Shared guard | 38/48 | 0/3 | 48/48 | 3/3 | 0/3 | 500.2 MiB |
| Shared guard with priority | 9/48 | 0/3 | 48/48 | 3/3 | 0/3 | 511.4 MiB |

All 144 SQL calls returned the expected distinct count of 131,072.
Every worker touched and released its pages. The final store had one
million rows and passed readiness. There were no SQL errors, kernel
memory-limit hits or OOM events.

## Why priority still left the worker waiting

Both cooperative policies used **one guard**. A SQL query requested
224 MiB and the worker requested 384 MiB. Together they would need
608 MiB. The host retained the worker's permit until unmapping and
the SQL permit through each HTTP reply. These policies tested taking
turns under a budget. They did not demonstrate concurrent execution
of the two operations within it.

With ordinary retries, all 16 queries finished before the worker got
its permit in each burst. **37 queries** started after the worker
became due across those three runs. With priority, the dispatcher
stopped offering new queries from the due time until the worker got
its permit. The in-flight query could finish.

| Policy | Run | Worker delay | Time from last SQL release to worker grant | Available on first refusal with no outstanding permit | Both done at |
|---|---:|---:|---:|---:|---:|
| Shared | 1 | 4.97 s | 2.39 s | 262.0 MiB | 7.36 s |
| Shared | 2 | 5.29 s | 2.02 s | 275.4 MiB | 7.71 s |
| Shared | 3 | 12.70 s | 2.33 s | 289.3 MiB | 15.38 s |
| Priority | 1 | 5.42 s | 5.32 s | 251.2 MiB | 13.71 s |
| Priority | 2 | 4.00 s | 3.82 s | 274.0 MiB | 9.74 s |
| Priority | 3 | 7.67 s | 7.53 s | 320.7 MiB | 19.20 s |

Worker delay runs from the scheduled request to the start of mapping.
All six first refusals with zero pending bytes reported less than the
384 MiB requested. Returning a permit removes a promise. Linux can
still charge the memory. The guard saw too little room even when
the SQL queue stopped competing. The traces do not identify which
allocator or subsystem retained those bytes.

## Limits and next experiment

The host was busy. Competing CPU activity exceeded 90% on at least
one monitored CPU set in three bursts. These timings do not establish
a speed ranking. The largest sample gap was 58.9 ms, and one peak came
within 0.6 MiB of the budget. Short crossings could go unseen. The
6 GiB kernel limit was separate from the 512 MiB experimental window.

The next test should vary the worker's peak memory requirement. For a
job that can stream, compare a single 384 MiB grant with three successive
128 MiB grants, freeing each chunk before the next request. Keep the
total bytes touched fixed and measure both workers' wait times and
completion. That would test whether smaller requests can use the space
available during the long waits seen here.

[Method and replay](../experiments/ahti-coop/README.md) ·
[Computed results](evidence/ahti-coop/report.json) ·
[Compressed trace](evidence/ahti-coop/trials.jsonl.gz)
